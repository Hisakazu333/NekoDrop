//! Desktop receive listener lifecycle and receive IPC (800-line tier). Connection handling,
//! user decisions, and filesystem work live in their own modules.

use super::*;

#[path = "receive_connection.rs"]
mod connection;
#[path = "receive_decision.rs"]
mod decision;
#[path = "receive_storage.rs"]
mod storage;

use connection::{handle_receive_connection, ReceiveLoopCtx};
pub(crate) use decision::*;
use storage::organize_received_files_by_sender;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ReceiveTrustContext {
    Untrusted,
    AuthenticatedTrusted,
}

pub(crate) fn clear_active_receive_cancel(
    active_receive_cancel: &Arc<Mutex<Option<Arc<AtomicBool>>>>,
    cancel: &Arc<AtomicBool>,
) {
    {
        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
        let mut active = active_receive_cancel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if active
            .as_ref()
            .is_some_and(|current| Arc::ptr_eq(current, cancel))
        {
            *active = None;
        }
    }
}

#[tauri::command(async)]
pub fn start_receive_once(
    state: State<'_, AppState>,
    bind_host: Option<String>,
    port: Option<u16>,
    receive_dir: Option<String>,
) -> Result<ReceiveSessionDto, String> {
    let bind_host = bind_host
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "0.0.0.0".to_string());
    let port = match port {
        Some(port) => port,
        None => state
            .config
            .lock()
            .map(|config| config.receive_port)
            .unwrap_or(45821),
    };
    if port == 0 {
        return Err("端口不能为 0".into());
    }

    if let Some(session) = state
        .receive_session
        .lock()
        .map_err(|error| error.to_string())?
        .clone()
    {
        return Ok(receive_session_to_dto(&session));
    }

    let receive_dir = receive_dir
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            state
                .config
                .lock()
                .map(|config| expand_home_dir(&config.receive_dir).display().to_string())
                .unwrap_or_else(|_| default_receive_dir().display().to_string())
        });
    let receive_dir_path = expand_home_dir(&receive_dir);
    fs::create_dir_all(&receive_dir_path)
        .map_err(|error| format!("无法创建接收目录 {}: {error}", receive_dir_path.display()))?;
    persist_receive_dir_path(&state, &receive_dir_path)?;

    let listener = bind_available_listener(&bind_host, port)?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("无法设置收件监听状态: {error}"))?;
    let bundle_staging_root = bundle_staging_root()?;
    fs::create_dir_all(&bundle_staging_root).map_err(|error| {
        format!(
            "无法创建 bundle 暂存目录 {}: {error}",
            bundle_staging_root.display()
        )
    })?;
    let local_addr = listener
        .local_addr()
        .map_err(|error| format!("无法读取监听地址: {error}"))?;
    let code_host = if local_addr.ip().is_unspecified() {
        primary_lan_ip()
            .map(|ip| ip.to_string())
            .ok_or_else(|| {
                "无法找到可用于其他设备连接的局域网地址，请确认已连接到同一局域网，或关闭代理/虚拟网卡后重试。".to_string()
            })?
    } else {
        local_addr.ip().to_string()
    };
    let identity = state.device_identity.public_identity();
    let connection_code = ConnectionTicket::new(Endpoint::tcp(code_host, local_addr.port()))
        .map(|ticket| ticket.with_device_identity(&identity))
        .and_then(|ticket| ticket.to_code())
        .map_err(|error| error.to_string())?;
    let bind_addr = local_addr.to_string();
    let cancel = Arc::new(AtomicBool::new(false));

    // 跨网收件（iroh）：按设置起服务并生成第二张连接码；失败只降级不阻断 TCP 收件
    let iroh_mode = state
        .config
        .lock()
        .map(|config| config.iroh_receive_mode)
        .unwrap_or(nekodrop_core::IrohReceiveMode::Off);
    let iroh_session = match iroh_mode {
        nekodrop_core::IrohReceiveMode::Off => None,
        mode => {
            let server = match mode {
                nekodrop_core::IrohReceiveMode::Relay => {
                    nekodrop_network::iroh_transport::IrohServer::bind_with_public_relays()
                }
                _ => nekodrop_network::iroh_transport::IrohServer::bind_direct_only(),
            };
            match server {
                Ok(server) => {
                    let endpoint = nekodrop_network::Endpoint {
                        host: server.node_id_hex(),
                        port: 0,
                        transport: nekodrop_network::TransportKind::Iroh,
                        relay_url: server.relay_url(),
                        direct_addrs: server.direct_addrs(),
                    };
                    match ConnectionTicket::new(endpoint)
                        .map(|ticket| ticket.with_device_identity(&identity))
                        .and_then(|ticket| ticket.to_code())
                    {
                        Ok(code) => Some((code, server)),
                        Err(error) => {
                            eprintln!("nekodrop: iroh connection code failed: {error}");
                            None
                        }
                    }
                }
                Err(error) => {
                    eprintln!("nekodrop: iroh receive bind failed: {error}");
                    None
                }
            }
        }
    };
    let session = ActiveReceiveSession {
        bind_addr: bind_addr.clone(),
        receive_dir: receive_dir_path.display().to_string(),
        connection_code,
        iroh_connection_code: iroh_session.as_ref().map(|(code, _)| code.clone()),
        cancel: cancel.clone(),
    };

    {
        let mut receive_status = state
            .receive_status
            .lock()
            .map_err(|error| error.to_string())?;
        *receive_status = Some("等待接收中".to_string());
    }
    {
        let mut last_receive_report = state
            .last_receive_report
            .lock()
            .map_err(|error| error.to_string())?;
        *last_receive_report = None;
    }
    {
        let mut receive_session = state
            .receive_session
            .lock()
            .map_err(|error| error.to_string())?;
        if let Some(existing) = receive_session.as_ref() {
            // Another start_receive_once call won the race while we were
            // binding; drop our listener so its port is released immediately.
            drop(listener);
            return Ok(receive_session_to_dto(existing));
        }
        *receive_session = Some(session.clone());
    }
    let listening_status = TransferStatusState {
        direction: "receive".to_string(),
        phase: "listening".to_string(),
        root_name: None,
        file_count: 0,
        file_index: 0,
        current_file: None,
        bytes_transferred: 0,
        total_bytes: 0,
        message: "收件已打开，等待连接".to_string(),
        updated_at_ms: now_ms(),
    };
    publish_receive_status(
        &state.transfer_status,
        &state.receive_transfer_status,
        listening_status,
    );

    let receive_status = state.receive_status.clone();
    let pending_receive_offer = state.pending_receive_offer.clone();
    let pending_pairing_request = state.pending_pairing_request.clone();
    let config = state.config.clone();
    let transfer_status = state.transfer_status.clone();
    let receive_transfer_status = state.receive_transfer_status.clone();
    let last_receive_report = state.last_receive_report.clone();
    let trusted_devices = state.trusted_devices.clone();
    let transfer_history = state.transfer_history.clone();
    let active_receive_cancel = state.active_receive_cancel.clone();
    let local_bridge_runtime = state.local_bridge_runtime.clone();
    let local_device_identity = state.device_identity.clone();
    let local_identity = state.device_identity.public_identity();
    let receive_dir_for_thread = receive_dir_path.clone();
    let bundle_staging_root_for_thread = bundle_staging_root.clone();
    let loop_ctx = Arc::new(ReceiveLoopCtx {
        config,
        transfer_status: transfer_status.clone(),
        receive_transfer_status,
        receive_connection_guard: Arc::new(Mutex::new(())),
        receive_status,
        pending_receive_offer,
        pending_pairing_request,
        trusted_devices,
        transfer_history,
        active_receive_cancel,
        last_receive_report,
        local_bridge_runtime,
        local_identity,
        local_device_identity,
        receive_dir_for_thread,
        bundle_staging_root_for_thread,
        cancel: cancel.clone(),
    });
    let tcp_ctx = loop_ctx.clone();

    thread::spawn(move || {
        let ctx = &*tcp_ctx;
        loop {
            if ctx.cancel.load(Ordering::SeqCst) {
                return;
            }

            match listener.accept() {
                Ok((mut stream, peer_addr)) => {
                    if let Err(error) = stream.set_nonblocking(false) {
                        publish_receive_status(
                            &ctx.transfer_status,
                            &ctx.receive_transfer_status,
                            TransferStatusState {
                                direction: "receive".to_string(),
                                phase: "failed".to_string(),
                                root_name: None,
                                file_count: 0,
                                file_index: 0,
                                current_file: None,
                                bytes_transferred: 0,
                                total_bytes: 0,
                                message: format!("接收连接准备失败：{error}"),
                                updated_at_ms: now_ms(),
                            },
                        );
                        continue;
                    }
                    if let Err(error) = stream.set_io_timeout(TCP_IO_STALL_TIMEOUT) {
                        eprintln!("nekodrop: failed to set receive socket timeout: {error}");
                    }
                    let peer_host = peer_addr.ip().to_string();
                    handle_receive_connection(&mut stream, &peer_host, &tcp_ctx);
                }
                Err(error) if error.kind() == ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(120));
                }
                Err(error) => {
                    {
                        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
                        let mut status = ctx
                            .receive_status
                            .lock()
                            .unwrap_or_else(|poisoned| poisoned.into_inner());
                        *status = Some(format!("接收监听异常：{error}"));
                    }
                    publish_receive_status(
                        &ctx.transfer_status,
                        &ctx.receive_transfer_status,
                        TransferStatusState {
                            direction: "receive".to_string(),
                            phase: "failed".to_string(),
                            root_name: None,
                            file_count: 0,
                            file_index: 0,
                            current_file: None,
                            bytes_transferred: 0,
                            total_bytes: 0,
                            message: format!("接收监听异常：{error}"),
                            updated_at_ms: now_ms(),
                        },
                    );
                    thread::sleep(Duration::from_millis(500));
                }
            }
        }
    });

    if let Some((_, iroh_server)) = iroh_session {
        let iroh_ctx = loop_ctx.clone();
        thread::spawn(move || {
            let ctx = &*iroh_ctx;
            loop {
                if ctx.cancel.load(Ordering::SeqCst) {
                    return;
                }
                match iroh_server.accept_transfer_stream_with_deadline(Duration::from_millis(500)) {
                    Ok(Some(mut stream)) => {
                        if let Err(error) = stream.set_io_timeout(TCP_IO_STALL_TIMEOUT) {
                            eprintln!("nekodrop: iroh receive timeout setup failed: {error}");
                        }
                        handle_receive_connection(&mut stream, "iroh 跨网", ctx);
                    }
                    Ok(None) => continue,
                    Err(error) => {
                        eprintln!("nekodrop: iroh accept loop ended: {error}");
                        return;
                    }
                }
            }
        });
    }

    Ok(receive_session_to_dto(&session))
}

#[tauri::command(async)]
pub fn stop_receive_once(state: State<'_, AppState>) -> Result<(), String> {
    let receive_was_active = is_receive_transfer_active(&state.receive_transfer_status);
    if let Some(cancel) = state
        .active_receive_cancel
        .lock()
        .map_err(|error| error.to_string())?
        .clone()
    {
        cancel.store(true, Ordering::SeqCst);
    }

    let session = state
        .receive_session
        .lock()
        .map_err(|error| error.to_string())?
        .take();
    if let Some(session) = session {
        session.cancel.store(true, Ordering::SeqCst);
    }

    let pending = state
        .pending_receive_offer
        .lock()
        .map_err(|error| error.to_string())?
        .take();
    if let Some(offer) = pending {
        let (decision_lock, decision_cvar) = &*offer.decision;
        {
            // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
            let mut decision = decision_lock
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *decision = Some(ReceiveDecision::Decline);
            decision_cvar.notify_all();
        }
    }
    let pending_pairing = state
        .pending_pairing_request
        .lock()
        .map_err(|error| error.to_string())?
        .take();
    if let Some(request) = pending_pairing {
        let (decision_lock, decision_cvar) = &*request.decision;
        {
            // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
            let mut decision = decision_lock
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            *decision = Some(ReceiveDecision::Decline);
            decision_cvar.notify_all();
        }
    }

    {
        let mut receive_status = state
            .receive_status
            .lock()
            .map_err(|error| error.to_string())?;
        *receive_status = Some(if receive_was_active {
            "正在取消接收".to_string()
        } else {
            "收件已关闭".to_string()
        });
    }
    let (file_index, current_file, bytes_transferred, total_bytes) =
        current_transfer_progress(&state.receive_transfer_status);
    publish_receive_status(
        &state.transfer_status,
        &state.receive_transfer_status,
        TransferStatusState {
            direction: "receive".to_string(),
            phase: if receive_was_active {
                "cancelled"
            } else {
                "closed"
            }
            .to_string(),
            root_name: None,
            file_count: 0,
            file_index,
            current_file,
            bytes_transferred,
            total_bytes,
            message: if receive_was_active {
                "正在取消接收"
            } else {
                "收件已关闭"
            }
            .to_string(),
            updated_at_ms: now_ms(),
        },
    );
    Ok(())
}

#[tauri::command(async)]
pub fn cancel_current_transfer(state: State<'_, AppState>) -> Result<(), String> {
    let cancel = state
        .active_send_cancel
        .lock()
        .map_err(|error| error.to_string())?
        .clone()
        .ok_or_else(|| "当前没有可取消的发送任务".to_string())?;
    cancel.store(true, Ordering::SeqCst);

    for slot in [&state.send_transfer_status, &state.transfer_status] {
        let mut transfer_status = slot.lock().map_err(|error| error.to_string())?;
        if let Some(status) = transfer_status.as_mut() {
            if status.direction == "send"
                && !matches!(status.phase.as_str(), "completed" | "failed" | "cancelled")
            {
                status.phase = "cancelled".to_string();
                status.message = "正在取消发送".to_string();
                status.updated_at_ms = now_ms();
            }
        }
    }

    Ok(())
}

#[tauri::command(async)]
pub fn get_receive_status(state: State<'_, AppState>) -> Result<Option<String>, String> {
    let status = state
        .receive_status
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(status.clone())
}

#[tauri::command(async)]
pub fn get_receive_session(
    state: State<'_, AppState>,
) -> Result<Option<ReceiveSessionDto>, String> {
    let session = state
        .receive_session
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(session.as_ref().map(receive_session_to_dto))
}

#[tauri::command(async)]
pub fn get_receive_port_diagnostics(
    state: State<'_, AppState>,
) -> Result<ReceivePortDiagnosticsDto, String> {
    let session = state
        .receive_session
        .lock()
        .map_err(|error| error.to_string())?
        .clone();
    if session.is_none() {
        return Ok(receive_port_diagnostics_from_session(None, Vec::new()));
    }
    Ok(receive_port_diagnostics_from_session(
        session.as_ref(),
        local_lan_ips(),
    ))
}

#[tauri::command(async)]
pub fn get_last_receive_report(
    state: State<'_, AppState>,
) -> Result<Option<ReceiveReportDto>, String> {
    let report = state
        .last_receive_report
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(report.as_ref().map(receive_report_to_dto))
}

#[tauri::command(async)]
pub fn get_pending_receive_offer(
    state: State<'_, AppState>,
) -> Result<Option<PendingReceiveOfferDto>, String> {
    let offer = state
        .pending_receive_offer
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(offer.as_ref().map(pending_offer_to_dto))
}

#[tauri::command(async)]
pub fn respond_receive_offer(
    state: State<'_, AppState>,
    accept: bool,
    transfer_id: Option<String>,
) -> Result<(), String> {
    let offer = state
        .pending_receive_offer
        .lock()
        .map_err(|error| error.to_string())?
        .clone()
        .ok_or_else(|| "当前没有等待确认的接收请求".to_string())?;
    if let Some(expected_id) = transfer_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        if offer.transfer_id != expected_id {
            return Err("该传输请求已变更或过期，请重新确认".to_string());
        }
    }
    let (decision_lock, decision_cvar) = &*offer.decision;
    let mut decision = decision_lock.lock().map_err(|error| error.to_string())?;
    *decision = Some(if accept {
        ReceiveDecision::Accept
    } else {
        ReceiveDecision::Decline
    });
    decision_cvar.notify_all();
    {
        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
        let mut pending = state
            .pending_receive_offer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *pending = None;
    }
    let next_status = if accept {
        TransferStatusState {
            direction: "receive".to_string(),
            phase: "accepted".to_string(),
            root_name: Some(offer.root_name),
            file_count: offer.file_count,
            file_index: 0,
            current_file: None,
            bytes_transferred: 0,
            total_bytes: offer.total_bytes,
            message: "已接受，等待对方开始发送".to_string(),
            updated_at_ms: now_ms(),
        }
    } else {
        TransferStatusState {
            direction: "receive".to_string(),
            phase: "declined".to_string(),
            root_name: Some(offer.root_name),
            file_count: offer.file_count,
            file_index: 0,
            current_file: None,
            bytes_transferred: 0,
            total_bytes: offer.total_bytes,
            message: "已拒绝这次传输".to_string(),
            updated_at_ms: now_ms(),
        }
    };
    publish_receive_status(
        &state.transfer_status,
        &state.receive_transfer_status,
        next_status,
    );
    Ok(())
}

#[tauri::command(async)]
pub fn get_transfer_status(
    state: State<'_, AppState>,
) -> Result<Option<TransferStatusDto>, String> {
    let status = state
        .transfer_status
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(status.as_ref().map(transfer_status_to_dto))
}

pub(crate) fn push_receive_failure_history(
    transfer_history: &Arc<Mutex<Vec<TransferHistoryRecord>>>,
    transfer_status: &Arc<Mutex<Option<TransferStatusState>>>,
    peer_host: &str,
    receive_dir: &Path,
    error_message: String,
) {
    let status = transfer_status
        .lock()
        .ok()
        .and_then(|status| status.clone());
    let now = now_ms();
    let mut record = new_transfer_history_record(
        format!("receive-{now}"),
        "receive",
        "failed",
        status
            .as_ref()
            .and_then(|status| status.root_name.clone())
            .unwrap_or_else(|| "接收失败".to_string()),
        status.as_ref().map(|status| status.file_count).unwrap_or(0),
        status
            .as_ref()
            .map(|status| status.total_bytes)
            .unwrap_or(0),
        status
            .as_ref()
            .map(|status| status.bytes_transferred)
            .unwrap_or(0),
        now,
    );
    record.target_host = Some(peer_host.to_string());
    record.receive_dir = Some(receive_dir.display().to_string());
    record.error_message = Some(error_message);
    if let Err(error) = push_transfer_history_record(transfer_history, record) {
        eprintln!("nekodrop: failed to persist transfer history: {error}");
    }
}

pub(crate) fn current_receive_session_port(state: &AppState) -> Result<Option<u16>, String> {
    let session = state
        .receive_session
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(session
        .as_ref()
        .and_then(|session| session.bind_addr.rsplit_once(':'))
        .and_then(|(_, port)| port.parse::<u16>().ok()))
}

fn publish_receive_status(
    latest: &Arc<Mutex<Option<TransferStatusState>>>,
    receive: &Arc<Mutex<Option<TransferStatusState>>>,
    status: TransferStatusState,
) {
    set_transfer_status(receive, status.clone());
    set_transfer_status(latest, status);
}

pub(crate) fn is_receive_terminal_offer_status(
    transfer_status: &Arc<Mutex<Option<TransferStatusState>>>,
    phase: &str,
) -> bool {
    transfer_status
        .lock()
        .ok()
        .and_then(|status| status.as_ref().map(|status| status.phase.clone()))
        .is_some_and(|current_phase| current_phase == phase)
}

pub(crate) fn is_receive_transfer_active(
    transfer_status: &Arc<Mutex<Option<TransferStatusState>>>,
) -> bool {
    transfer_status
        .lock()
        .ok()
        .and_then(|status| {
            status
                .as_ref()
                .map(|status| (status.direction.clone(), status.phase.clone()))
        })
        .is_some_and(|(direction, phase)| {
            direction == "receive"
                && matches!(phase.as_str(), "accepted" | "transferring" | "verifying")
        })
}
