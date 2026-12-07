use super::*;

/// 收件循环的共享上下文：TCP 与 iroh 两条接受线程复用同一处理体。
pub(super) struct ReceiveLoopCtx {
    pub config: Arc<Mutex<nekodrop_core::AppConfig>>,
    pub transfer_status: Arc<Mutex<Option<TransferStatusState>>>,
    pub receive_transfer_status: Arc<Mutex<Option<TransferStatusState>>>,
    /// 串行化 TCP 与 iroh 入站连接，避免双路并发互相覆盖取消信号与待确认槽位。
    pub receive_connection_guard: Arc<Mutex<()>>,
    pub receive_status: Arc<Mutex<Option<String>>>,
    pub pending_receive_offer: Arc<Mutex<Option<PendingReceiveOffer>>>,
    pub pending_pairing_request: Arc<Mutex<Option<PendingPairingRequest>>>,
    pub trusted_devices: Arc<Mutex<Vec<TrustedDeviceRecord>>>,
    pub transfer_history: Arc<Mutex<Vec<TransferHistoryRecord>>>,
    pub active_receive_cancel: Arc<Mutex<Option<Arc<AtomicBool>>>>,
    pub last_receive_report: Arc<Mutex<Option<TransferReceiveReport>>>,
    pub local_bridge_runtime: Arc<LocalBridgeRuntimeState>,
    pub local_identity: DeviceIdentity,
    pub local_device_identity: crate::device_identity::LocalDeviceIdentity,
    pub receive_dir_for_thread: PathBuf,
    pub bundle_staging_root_for_thread: PathBuf,
    pub cancel: Arc<AtomicBool>,
}

/// 单个入站连接的完整处理：决策/配对/传输/历史/桥事件（TCP 与 iroh 共用）。
#[allow(clippy::too_many_lines)]
pub(super) fn handle_receive_connection(
    stream: &mut std::net::TcpStream,
    peer_host: &str,
    ctx: &ReceiveLoopCtx,
) {
    let _connection_guard = ctx
        .receive_connection_guard
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if ctx.cancel.load(Ordering::SeqCst) {
        return;
    }
    let ReceiveLoopCtx {
        config,
        transfer_status,
        receive_transfer_status,
        receive_connection_guard: _,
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
        cancel,
    } = ctx;
    #[allow(clippy::needless_borrow)]
    let receive_policy = config
        .lock()
        .map(|config| config.receive_policy)
        .unwrap_or(ReceivePolicy::AlwaysAsk);
    let pending_for_decision = pending_receive_offer.clone();
    let trusted_for_decision = trusted_devices.clone();
    let trusted_for_session = trusted_devices.clone();
    let receive_trust_context = Arc::new(Mutex::new(ReceiveTrustContext::Untrusted));
    let receive_trust_for_session = receive_trust_context.clone();
    let receive_trust_for_decision = receive_trust_context.clone();
    let pending_for_pairing = pending_pairing_request.clone();
    let status_for_decision = receive_transfer_status.clone();
    let status_for_progress = transfer_status.clone();
    let receive_status_for_progress = receive_transfer_status.clone();
    let runtime_for_progress = local_bridge_runtime.clone();
    let receive_dir_for_decision = receive_dir_for_thread.clone();
    let trusted_for_pairing = trusted_devices.clone();
    let local_for_pairing = local_identity.clone();
    let local_for_signing = local_device_identity.clone();
    let peer_host_for_pairing = peer_host;
    let current_receive_cancel = Arc::new(AtomicBool::new(false));
    {
        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
        let mut active_cancel = active_receive_cancel
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *active_cancel = Some(current_receive_cancel.clone());
    }
    let result =
        accept_incoming_stream_with_authenticated_control_bundle_staging_peer_verifier_and_cancel(
            stream,
            receive_dir_for_thread,
            bundle_staging_root_for_thread,
            local_identity,
            move |binding| {
                local_for_signing
                    .sign_session_identity_binding(binding)
                    .map_err(NekoDropError::Network)
            },
            move |identity, signed_binding| {
                let trusted_devices = trusted_for_session
                    .lock()
                    .map_err(|error| NekoDropError::Network(error.to_string()))?;
                let trust_context = verify_incoming_peer_against_trusted_devices(
                    &trusted_devices,
                    identity,
                    signed_binding,
                )
                .map_err(NekoDropError::Network)?;
                {
                    // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
                    let mut slot = receive_trust_for_session
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    *slot = trust_context;
                }
                Ok(())
            },
            move |offer| {
                let resume_summary =
                    pending_resume_summary_from_offer(&receive_dir_for_decision, offer);
                let trust_context = receive_trust_for_decision
                    .lock()
                    .map(|context| *context)
                    .unwrap_or(ReceiveTrustContext::Untrusted);
                wait_for_receive_decision(
                    offer,
                    &pending_for_decision,
                    &status_for_decision,
                    receive_policy,
                    &trusted_for_decision,
                    trust_context,
                    resume_summary,
                )
            },
            move |request| {
                wait_for_pairing_decision(
                    request,
                    peer_host_for_pairing,
                    &pending_for_pairing,
                    &trusted_for_pairing,
                    &local_for_pairing,
                )
            },
            move |event| {
                if let Some(status) = status_from_progress_event("receive", None, event) {
                    let transfer_id_for_event =
                        status.root_name.as_deref().unwrap_or("receive").to_string();
                    set_transfer_status(&receive_status_for_progress, status.clone());
                    set_transfer_status_and_push_bridge_event(
                        &status_for_progress,
                        &runtime_for_progress,
                        &transfer_id_for_event,
                        status,
                    );
                }
            },
            || cancel.load(Ordering::SeqCst) || current_receive_cancel.load(Ordering::SeqCst),
        );
    clear_active_receive_cancel(active_receive_cancel, &current_receive_cancel);
    {
        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
        let mut status = receive_status
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *status = Some(match &result {
            Ok(IncomingSessionReport::Transfer(report)) => {
                format!("接收完成：{} 个文件", report.files.len())
            }
            Ok(IncomingSessionReport::Pairing(decision)) if decision.accepted => {
                "配对完成".to_string()
            }
            Ok(IncomingSessionReport::Pairing(_)) => "已拒绝配对".to_string(),
            Err(_) if is_receive_terminal_offer_status(receive_transfer_status, "declined") => {
                "已拒绝这次传输".to_string()
            }
            Err(_) if is_receive_terminal_offer_status(receive_transfer_status, "expired") => {
                "等待确认超时，已自动拒绝".to_string()
            }
            Err(_) if is_receive_terminal_offer_status(receive_transfer_status, "closed") => {
                "收件已关闭".to_string()
            }
            Err(_) if is_receive_terminal_offer_status(receive_transfer_status, "blocked") => {
                "已阻止这次传输".to_string()
            }
            Err(_) if is_receive_terminal_offer_status(receive_transfer_status, "cancelled") => {
                "接收已取消".to_string()
            }
            Err(error) => {
                format!("接收失败：{}", friendly_transfer_error(&error.to_string()))
            }
        });
    }
    {
        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
        let mut pending = pending_receive_offer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *pending = None;
    }
    {
        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
        let mut pending = pending_pairing_request
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *pending = None;
    }
    if let Ok(mut result) = result {
        match result {
            IncomingSessionReport::Transfer(ref mut report) => {
                // 按发送方归档：文件移入 receive_dir/<设备名>/，历史路径同步改写
                let organize_enabled = config
                    .lock()
                    .map(|c| c.organize_receive_by_device)
                    .unwrap_or(false);
                let organized_dir = if organize_enabled {
                    organize_received_files_by_sender(
                        &mut report.files,
                        report.sender_device_name.as_deref().unwrap_or(""),
                        receive_dir_for_thread,
                    )
                } else {
                    None
                };
                let total_bytes = report.files.iter().map(|file| file.bytes_written).sum();
                {
                    let mut last_report = last_receive_report
                        .lock()
                        .unwrap_or_else(|poisoned| poisoned.into_inner());
                    *last_report = Some(report.clone());
                }
                let completed = TransferStatusState {
                    direction: "receive".to_string(),
                    phase: "completed".to_string(),
                    root_name: Some(report.root_name.clone()),
                    file_count: report.files.len(),
                    file_index: report.files.len(),
                    current_file: None,
                    bytes_transferred: total_bytes,
                    total_bytes,
                    message: "接收完成，继续等待下一次连接".to_string(),
                    updated_at_ms: now_ms(),
                };
                set_transfer_status(receive_transfer_status, completed.clone());
                set_transfer_status_and_push_bridge_event(
                    transfer_status,
                    local_bridge_runtime,
                    &report.transfer_id,
                    completed,
                );
                let mut record = new_transfer_history_record(
                    format!("receive-{}", now_ms()),
                    "receive",
                    "completed",
                    received_root_name(report),
                    report.files.len(),
                    total_bytes,
                    total_bytes,
                    now_ms(),
                );
                record.peer_device_id = report.sender_device_id.clone();
                record.peer_name = report.sender_device_name.clone();
                record.target_host = Some(peer_host.to_string());
                record.receive_dir = Some(
                    organized_dir
                        .unwrap_or_else(|| receive_dir_for_thread.clone())
                        .display()
                        .to_string(),
                );
                record.security_mode =
                    Some(transfer_security_mode_label(report.security_mode).to_string());
                record.received_paths = report
                    .files
                    .iter()
                    .map(|file| file.path.display().to_string())
                    .collect();
                refresh_trusted_device_contact_from_receive_report(trusted_devices, report);
                if let Err(error) = push_transfer_history_record(transfer_history, record) {
                    eprintln!("nekodrop: failed to persist transfer history: {error}");
                }
                if let Some(bundle) = report.bundle.as_ref() {
                    let _ = push_local_bridge_bundle_received_event(
                        local_bridge_runtime,
                        &report.transfer_id,
                        bundle,
                    );
                }
            }
            IncomingSessionReport::Pairing(decision) => {
                publish_receive_status(
                    transfer_status,
                    receive_transfer_status,
                    TransferStatusState {
                        direction: "receive".to_string(),
                        phase: if decision.accepted {
                            "completed"
                        } else {
                            "declined"
                        }
                        .to_string(),
                        root_name: None,
                        file_count: 0,
                        file_index: 0,
                        current_file: None,
                        bytes_transferred: 0,
                        total_bytes: 0,
                        message: if decision.accepted {
                            "配对完成，继续等待下一次连接"
                        } else {
                            "已拒绝配对"
                        }
                        .to_string(),
                        updated_at_ms: now_ms(),
                    },
                );
            }
        }
    } else if !is_receive_terminal_offer_status(receive_transfer_status, "declined")
        && !is_receive_terminal_offer_status(receive_transfer_status, "expired")
        && !is_receive_terminal_offer_status(receive_transfer_status, "closed")
        && !is_receive_terminal_offer_status(receive_transfer_status, "blocked")
        && !is_receive_terminal_offer_status(receive_transfer_status, "cancelled")
    {
        {
            // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
            let status = receive_status
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            let failure_message = status
                .clone()
                .unwrap_or_else(|| "接收失败，继续等待下一次连接".to_string());
            let (file_index, current_file, bytes_transferred, total_bytes) =
                current_transfer_progress(receive_transfer_status);
            publish_receive_status(
                transfer_status,
                receive_transfer_status,
                TransferStatusState {
                    direction: "receive".to_string(),
                    phase: "failed".to_string(),
                    root_name: None,
                    file_count: 0,
                    file_index,
                    current_file,
                    bytes_transferred,
                    total_bytes,
                    message: failure_message.clone(),
                    updated_at_ms: now_ms(),
                },
            );
            push_receive_failure_history(
                transfer_history,
                receive_transfer_status,
                peer_host,
                receive_dir_for_thread,
                failure_message,
            );
        }
    }
}
