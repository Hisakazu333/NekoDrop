//! Outgoing transfers over plain, encrypted-control and authenticated sessions, and pairing requests.

use super::*;

pub fn send_paths(endpoint: &Endpoint, paths: &[PathBuf]) -> NekoDropResult<TransferSendReport> {
    send_paths_with_progress(endpoint, paths, |_| {})
}

pub fn send_paths_with_progress<F>(
    endpoint: &Endpoint,
    paths: &[PathBuf],
    on_progress: F,
) -> NekoDropResult<TransferSendReport>
where
    F: FnMut(TransferProgressEvent),
{
    let plan = create_source_plan_from_paths(paths)?;
    send_plan_with_progress(endpoint, plan, on_progress)
}

pub fn send_plan_with_progress<F>(
    endpoint: &Endpoint,
    plan: TransferSourcePlan,
    on_progress: F,
) -> NekoDropResult<TransferSendReport>
where
    F: FnMut(TransferProgressEvent),
{
    send_plan_with_progress_and_cancel(endpoint, plan, on_progress, || false)
}

pub fn send_plan_with_progress_and_cancel<F, C>(
    endpoint: &Endpoint,
    plan: TransferSourcePlan,
    on_progress: F,
    should_cancel: C,
) -> NekoDropResult<TransferSendReport>
where
    F: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    send_plan_with_sender_identity_and_cancel(endpoint, plan, None, on_progress, should_cancel)
}

pub fn send_plan_with_sender_identity_and_cancel<F, C>(
    endpoint: &Endpoint,
    plan: TransferSourcePlan,
    sender_identity: Option<&DeviceIdentity>,
    on_progress: F,
    mut should_cancel: C,
) -> NekoDropResult<TransferSendReport>
where
    F: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    let outgoing = outgoing_frames_from_plan(&plan);
    let offer = offer_from_plan_with_sender_identity(&plan, sender_identity);
    let mut stream = connect_endpoint(endpoint)?;
    write_transfer_offer(&mut stream, &offer)?;
    let mut on_progress = on_progress;
    on_progress(TransferProgressEvent::AwaitingApproval {
        root_name: plan.manifest.root_name.clone(),
        file_count: plan.file_count(),
        total_bytes: plan.total_bytes(),
    });
    stream.set_io_timeout(TCP_IO_DECISION_TIMEOUT)?;
    let decision = read_transfer_decision(&mut stream)?;
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    if should_cancel() {
        return Err(NekoDropError::TransferCancelled);
    }
    if !decision.accepted {
        return Err(NekoDropError::Network(format!(
            "receiver declined transfer: {}",
            decision
                .reason
                .unwrap_or_else(|| "no reason provided".to_string())
        )));
    }

    let sent_files = send_file_frames_with_resume_and_cancel(
        &mut stream,
        &outgoing,
        plan.total_bytes(),
        &decision.resume_files,
        |progress| on_progress(TransferProgressEvent::Sending(progress)),
        should_cancel,
    )?;

    Ok(TransferSendReport { plan, sent_files })
}

pub fn send_plan_with_encrypted_control_and_cancel<F, C>(
    endpoint: &Endpoint,
    plan: TransferSourcePlan,
    sender_identity: &DeviceIdentity,
    on_progress: F,
    mut should_cancel: C,
) -> NekoDropResult<TransferSendReport>
where
    F: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    let outgoing = outgoing_frames_from_plan(&plan);
    let offer = offer_from_plan_with_sender_identity(&plan, Some(sender_identity));
    let mut stream = connect_endpoint(endpoint)?;
    let mut session = start_initiator_session(&mut stream, sender_identity, &offer.transfer_id)?;
    let offer_message_id = session.next_message_id("offer");
    let offer_header = session.next_send_control_header()?;
    write_session_transfer_offer(
        &mut stream,
        session.session_id.clone(),
        offer_message_id,
        &session.keys,
        offer_header,
        &offer,
    )?;
    let mut on_progress = on_progress;
    on_progress(TransferProgressEvent::AwaitingApproval {
        root_name: plan.manifest.root_name.clone(),
        file_count: plan.file_count(),
        total_bytes: plan.total_bytes(),
    });
    stream.set_io_timeout(TCP_IO_DECISION_TIMEOUT)?;
    let decision = session.read_transfer_decision(&mut stream)?;
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    if should_cancel() {
        return Err(NekoDropError::TransferCancelled);
    }
    if !decision.accepted {
        return Err(NekoDropError::Network(format!(
            "receiver declined transfer: {}",
            decision
                .reason
                .unwrap_or_else(|| "no reason provided".to_string())
        )));
    }

    let sent_files = send_encrypted_file_frames_with_resume_and_cancel(
        &mut stream,
        &offer.transfer_id,
        &outgoing,
        plan.total_bytes(),
        &decision.resume_files,
        &session.keys,
        &mut session.counters,
        &session.cipher,
        |progress| on_progress(TransferProgressEvent::Sending(progress)),
        &mut should_cancel,
    )?;
    if should_cancel() {
        return Err(NekoDropError::TransferCancelled);
    }
    on_progress(TransferProgressEvent::Verifying {
        manifest_path: plan.manifest.root_name.clone(),
        bytes_transferred: plan.total_bytes(),
        total_bytes: plan.total_bytes(),
    });
    verify_receiver_transfer_complete(&mut stream, &mut session, &offer.transfer_id)?;

    Ok(TransferSendReport { plan, sent_files })
}

pub fn send_plan_with_authenticated_session_and_cancel<S, F, C>(
    endpoint: &Endpoint,
    plan: TransferSourcePlan,
    sender_identity: &DeviceIdentity,
    sign_identity_binding: S,
    on_progress: F,
    should_cancel: C,
) -> NekoDropResult<TransferSendReport>
where
    S: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
    F: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    send_plan_with_authenticated_session_peer_verifier_and_cancel(
        endpoint,
        plan,
        sender_identity,
        sign_identity_binding,
        |_, _| Ok(()),
        on_progress,
        should_cancel,
    )
}

pub fn send_plan_with_authenticated_session_peer_verifier_and_cancel<S, V, F, C>(
    endpoint: &Endpoint,
    plan: TransferSourcePlan,
    sender_identity: &DeviceIdentity,
    sign_identity_binding: S,
    verify_peer_identity: V,
    on_progress: F,
    mut should_cancel: C,
) -> NekoDropResult<TransferSendReport>
where
    S: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
    V: FnMut(&DeviceIdentity, &SignedSessionIdentityBinding) -> NekoDropResult<()>,
    F: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    let outgoing = outgoing_frames_from_plan(&plan);
    let offer = offer_from_plan_with_sender_identity(&plan, Some(sender_identity));
    let mut stream = connect_endpoint(endpoint)?;
    let mut session = start_authenticated_initiator_session_with_peer_verifier(
        &mut stream,
        sender_identity,
        &offer.transfer_id,
        sign_identity_binding,
        verify_peer_identity,
    )?;
    let offer_message_id = session.next_message_id("offer");
    let offer_header = session.next_send_control_header()?;
    write_session_transfer_offer(
        &mut stream,
        session.session_id.clone(),
        offer_message_id,
        &session.keys,
        offer_header,
        &offer,
    )?;
    let mut on_progress = on_progress;
    on_progress(TransferProgressEvent::AwaitingApproval {
        root_name: plan.manifest.root_name.clone(),
        file_count: plan.file_count(),
        total_bytes: plan.total_bytes(),
    });
    stream.set_io_timeout(TCP_IO_DECISION_TIMEOUT)?;
    let decision = session.read_transfer_decision(&mut stream)?;
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    if should_cancel() {
        return Err(NekoDropError::TransferCancelled);
    }
    if !decision.accepted {
        return Err(NekoDropError::Network(format!(
            "receiver declined transfer: {}",
            decision
                .reason
                .unwrap_or_else(|| "no reason provided".to_string())
        )));
    }

    let sent_files = send_encrypted_file_frames_with_resume_and_cancel(
        &mut stream,
        &offer.transfer_id,
        &outgoing,
        plan.total_bytes(),
        &decision.resume_files,
        &session.keys,
        &mut session.counters,
        &session.cipher,
        |progress| on_progress(TransferProgressEvent::Sending(progress)),
        &mut should_cancel,
    )?;
    if should_cancel() {
        return Err(NekoDropError::TransferCancelled);
    }
    on_progress(TransferProgressEvent::Verifying {
        manifest_path: plan.manifest.root_name.clone(),
        bytes_transferred: plan.total_bytes(),
        total_bytes: plan.total_bytes(),
    });
    verify_receiver_transfer_complete(&mut stream, &mut session, &offer.transfer_id)?;

    Ok(TransferSendReport { plan, sent_files })
}

pub fn send_pairing_request(
    endpoint: &Endpoint,
    request: PairingRequestPayload,
) -> NekoDropResult<PairingDecisionPayload> {
    let mut stream = connect_endpoint(endpoint)?;
    write_pairing_request(&mut stream, &request)?;
    stream.set_io_timeout(TCP_IO_DECISION_TIMEOUT)?;
    read_pairing_decision(&mut stream)
}
