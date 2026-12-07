use super::*;

pub(crate) fn wait_for_receive_decision(
    offer: &TransferOffer,
    pending_receive_offer: &Arc<Mutex<Option<PendingReceiveOffer>>>,
    transfer_status: &Arc<Mutex<Option<TransferStatusState>>>,
    receive_policy: ReceivePolicy,
    trusted_devices: &Arc<Mutex<Vec<TrustedDeviceRecord>>>,
    trust_context: ReceiveTrustContext,
    resume_summary: Option<PendingReceiveResumeSummary>,
) -> bool {
    if receive_policy == ReceivePolicy::BlockAll {
        set_transfer_status(
            transfer_status,
            TransferStatusState {
                direction: "receive".to_string(),
                phase: "blocked".to_string(),
                root_name: Some(offer.root_name.clone()),
                file_count: offer.file_count,
                file_index: 0,
                current_file: None,
                bytes_transferred: 0,
                total_bytes: offer.total_bytes,
                message: "当前接收策略已阻止传输请求".to_string(),
                updated_at_ms: now_ms(),
            },
        );
        return false;
    }

    if trust_context == ReceiveTrustContext::Untrusted
        && legacy_plain_offer_matches_trusted_device(offer, trusted_devices)
    {
        set_transfer_status(
            transfer_status,
            TransferStatusState {
                direction: "receive".to_string(),
                phase: "blocked".to_string(),
                root_name: Some(offer.root_name.clone()),
                file_count: offer.file_count,
                file_index: 0,
                current_file: None,
                bytes_transferred: 0,
                total_bytes: offer.total_bytes,
                message: "可信设备必须使用已认证加密传输，已拒绝兼容明文请求".to_string(),
                updated_at_ms: now_ms(),
            },
        );
        return false;
    }

    if should_auto_accept_receive_offer(offer, receive_policy, trusted_devices, trust_context) {
        set_transfer_status(
            transfer_status,
            TransferStatusState {
                direction: "receive".to_string(),
                phase: "auto_accepted".to_string(),
                root_name: Some(offer.root_name.clone()),
                file_count: offer.file_count,
                file_index: 0,
                current_file: None,
                bytes_transferred: 0,
                total_bytes: offer.total_bytes,
                message: "可信设备已自动接受".to_string(),
                updated_at_ms: now_ms(),
            },
        );
        return true;
    }

    let decision = Arc::new((Mutex::new(None), Condvar::new()));
    let pending = PendingReceiveOffer {
        transfer_id: offer.transfer_id.clone(),
        root_name: offer.root_name.clone(),
        file_count: offer.file_count,
        total_bytes: offer.total_bytes,
        sender_device_id: offer.sender_device_id.clone(),
        sender_device_name: offer.sender_device_name.clone(),
        sender_public_key_fingerprint: offer.sender_public_key_fingerprint.clone(),
        files: offer
            .files
            .iter()
            .map(|file| PendingReceiveFile {
                manifest_path: file.manifest_path.clone(),
                size: file.size,
                sha256: file.sha256.clone(),
            })
            .collect(),
        resume_summary,
        decision: decision.clone(),
    };

    {
        // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
        let mut offer_slot = pending_receive_offer
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        *offer_slot = Some(pending);
    }
    set_transfer_status(
        transfer_status,
        TransferStatusState {
            direction: "receive".to_string(),
            phase: "awaiting_approval".to_string(),
            root_name: Some(offer.root_name.clone()),
            file_count: offer.file_count,
            file_index: 0,
            current_file: None,
            bytes_transferred: 0,
            total_bytes: offer.total_bytes,
            message: "收到传输请求，等待确认".to_string(),
            updated_at_ms: now_ms(),
        },
    );

    let (decision_lock, decision_cvar) = &*decision;
    let mut guard = match decision_lock.lock() {
        Ok(guard) => guard,
        Err(_) => return false,
    };
    while guard.is_none() {
        let next = decision_cvar.wait_timeout(guard, Duration::from_secs(300));
        let Ok((next_guard, timeout)) = next else {
            return false;
        };
        guard = next_guard;
        if timeout.timed_out() {
            set_transfer_status(
                transfer_status,
                TransferStatusState {
                    direction: "receive".to_string(),
                    phase: "expired".to_string(),
                    root_name: Some(offer.root_name.clone()),
                    file_count: offer.file_count,
                    file_index: 0,
                    current_file: None,
                    bytes_transferred: 0,
                    total_bytes: offer.total_bytes,
                    message: "等待确认超时，已自动拒绝".to_string(),
                    updated_at_ms: now_ms(),
                },
            );
            return false;
        }
    }

    matches!(*guard, Some(ReceiveDecision::Accept))
}

pub(crate) fn legacy_plain_offer_matches_trusted_device(
    offer: &TransferOffer,
    trusted_devices: &Arc<Mutex<Vec<TrustedDeviceRecord>>>,
) -> bool {
    let Some(sender_device_id) = offer.sender_device_id.as_deref() else {
        return false;
    };
    let Ok(trusted_devices) = trusted_devices.lock() else {
        return false;
    };
    trusted_devices
        .iter()
        .any(|record| record.device_id == sender_device_id)
}

pub(crate) fn should_auto_accept_receive_offer(
    offer: &TransferOffer,
    receive_policy: ReceivePolicy,
    trusted_devices: &Arc<Mutex<Vec<TrustedDeviceRecord>>>,
    trust_context: ReceiveTrustContext,
) -> bool {
    if receive_policy != ReceivePolicy::AutoAcceptTrusted
        || trust_context != ReceiveTrustContext::AuthenticatedTrusted
    {
        return false;
    }

    let Some(sender_device_id) = offer.sender_device_id.as_deref() else {
        return false;
    };
    let Some(sender_fingerprint) = offer.sender_public_key_fingerprint.as_deref() else {
        return false;
    };
    let Ok(trusted_devices) = trusted_devices.lock() else {
        return false;
    };
    trusted_devices.iter().any(|record| {
        record.device_id == sender_device_id && record.public_key_fingerprint == sender_fingerprint
    })
}
