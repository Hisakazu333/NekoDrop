//! Incoming offer workflow: decision, resume planning, space checks and file receive
//! for plain and encrypted session transfers.

use super::*;

pub(super) fn accept_transfer_offer_stream_with_decision<D, P>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    offer: TransferOffer,
    decide: D,
    on_progress: P,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
{
    accept_transfer_offer_stream_with_decision_and_cancel(
        stream,
        receive_dir,
        None,
        offer,
        decide,
        on_progress,
        || false,
    )
}

pub(super) fn accept_transfer_offer_stream_with_decision_and_cancel<D, P, C>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: Option<&Path>,
    offer: TransferOffer,
    decide: D,
    on_progress: P,
    should_cancel: C,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    accept_transfer_offer_stream_with_decision_writer_and_cancel(
        stream,
        receive_dir,
        bundle_staging_root,
        offer,
        decide,
        on_progress,
        should_cancel,
        |stream, offer, decision| {
            write_transfer_decision_for_transfer(stream, &offer.transfer_id, decision)
        },
    )
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
pub(super) fn accept_transfer_offer_stream_with_encrypted_decision_and_cancel<D, P, C>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: Option<&Path>,
    offer: TransferOffer,
    security_mode: TransferSecurityMode,
    mut session: ActiveSessionControl,
    decide: D,
    on_progress: P,
    should_cancel: C,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    validate_offer_sender_identity_matches_session(&offer, &session.peer_identity)?;
    let transfer_id = offer.transfer_id.clone();
    let keys = session.keys.clone();
    let result = accept_encrypted_transfer_offer_stream_with_decision_writer_and_cancel(
        stream,
        receive_dir,
        bundle_staging_root,
        offer,
        security_mode,
        &keys,
        decide,
        on_progress,
        should_cancel,
        |stream, _offer, decision| {
            let message_id = session.next_message_id("decision");
            let header = session.next_send_control_header()?;
            write_session_transfer_decision(
                stream,
                session.session_id.clone(),
                message_id,
                &session.keys,
                header,
                decision,
            )
        },
    );
    match result {
        Ok(report) => {
            let total_bytes = report.files.iter().map(|file| file.bytes_written).sum();
            let complete = TransferCompletePayload::verified(
                &report.transfer_id,
                report.files.len(),
                total_bytes,
            );
            session.write_transfer_complete(stream, &complete)?;
            Ok(report)
        }
        Err(error) => {
            let failed = TransferCompletePayload::failed(&transfer_id, error.to_string());
            let _ = session.write_transfer_complete(stream, &failed);
            Err(error)
        }
    }
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
fn accept_transfer_offer_stream_with_decision_writer_and_cancel<D, P, C, W>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: Option<&Path>,
    offer: TransferOffer,
    decide: D,
    on_progress: P,
    mut should_cancel: C,
    mut write_decision: W,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
    W: FnMut(&mut TcpStream, &TransferOffer, &TransferDecision) -> NekoDropResult<()>,
{
    if !decide(&offer) {
        write_decision(
            stream,
            &offer,
            &TransferDecision::decline("receiver declined this transfer"),
        )?;
        return Err(NekoDropError::Network(
            "transfer declined by receiver".into(),
        ));
    }
    let resume_plan = match resume_plan_from_offer(receive_dir, &offer) {
        Ok(plan) => plan,
        Err(error) => {
            let _ = write_decision(
                stream,
                &offer,
                &TransferDecision::decline("receiver resume state is not usable"),
            );
            return Err(error);
        }
    };
    if let Err(error) = check_receive_space(receive_dir, offer.total_bytes, &resume_plan) {
        let _ = write_decision(
            stream,
            &offer,
            &TransferDecision::decline("insufficient receive space"),
        );
        return Err(error);
    }
    let decision = TransferDecision::accept_with_resume(resume_files_from_plan(&resume_plan)?);
    write_decision(stream, &offer, &decision)?;
    let resume_offsets = resume_offsets_by_path(&decision.resume_files)?;

    let mut bytes_transferred = resume_plan.total_received_bytes();
    let mut file_index = 0_usize;
    let mut on_progress = on_progress;
    let files =
        receive_file_frames_with_expected_count(stream, offer.file_count, |header, stream| {
            if should_cancel() {
                return Err(NekoDropError::TransferCancelled);
            }
            let expected = offer.files.get(file_index).ok_or_else(|| {
                NekoDropError::Network(format!(
                    "received unexpected extra file frame: {}",
                    header.manifest_path
                ))
            })?;
            if header.manifest_path != expected.manifest_path
                || header.size != expected.size
                || !header.sha256.eq_ignore_ascii_case(&expected.sha256)
            {
                return Err(NekoDropError::Network(format!(
                    "incoming file does not match accepted offer: {}",
                    header.manifest_path
                )));
            }
            let expected_offset = resume_offsets
                .get(header.manifest_path.as_str())
                .copied()
                .unwrap_or(0);
            if header.offset != expected_offset {
                return Err(NekoDropError::Network(format!(
                    "incoming file resume offset does not match accepted decision for {}: {} != {}",
                    header.manifest_path, header.offset, expected_offset
                )));
            }
            file_index += 1;
            on_progress(TransferProgressEvent::Receiving(TransferProgress {
                manifest_path: header.manifest_path.clone(),
                file_index,
                file_count: offer.file_count,
                file_bytes_transferred: header.offset,
                file_size: header.size,
                bytes_transferred,
                total_bytes: offer.total_bytes,
            }));
            let mut last_file_bytes = header.offset;
            let received = write_received_file_with_resume_and_cancel(
                receive_dir,
                &header.manifest_path,
                header.size,
                &header.sha256,
                header.offset,
                stream,
                |file_bytes| {
                    let delta = file_bytes.saturating_sub(last_file_bytes);
                    last_file_bytes = file_bytes;
                    on_progress(TransferProgressEvent::Receiving(TransferProgress {
                        manifest_path: header.manifest_path.clone(),
                        file_index,
                        file_count: offer.file_count,
                        file_bytes_transferred: file_bytes,
                        file_size: header.size,
                        bytes_transferred: bytes_transferred.saturating_add(delta),
                        total_bytes: offer.total_bytes,
                    }));
                },
                &mut should_cancel,
            )?;
            bytes_transferred = bytes_transferred
                .saturating_add(received.bytes_written.saturating_sub(header.offset));
            on_progress(TransferProgressEvent::Verifying {
                manifest_path: received.manifest_path.clone(),
                bytes_transferred,
                total_bytes: offer.total_bytes,
            });
            Ok(received)
        })?;
    if files.len() != offer.file_count {
        return Err(NekoDropError::Network(format!(
            "received file count does not match accepted offer: {} != {}",
            files.len(),
            offer.file_count
        )));
    }
    let bundle = maybe_stage_received_bundle(
        receive_dir,
        &offer.root_name,
        bundle_staging_root,
        TransferSecurityMode::LegacyPlain,
    )?;

    Ok(TransferReceiveReport {
        transfer_id: offer.transfer_id,
        root_name: offer.root_name,
        security_mode: TransferSecurityMode::LegacyPlain,
        sender_device_id: offer.sender_device_id,
        sender_device_name: offer.sender_device_name,
        sender_public_key_fingerprint: offer.sender_public_key_fingerprint,
        files,
        bundle,
    })
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
fn accept_encrypted_transfer_offer_stream_with_decision_writer_and_cancel<D, P, C, W>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: Option<&Path>,
    offer: TransferOffer,
    security_mode: TransferSecurityMode,
    keys: &SessionKeyMaterial,
    decide: D,
    on_progress: P,
    mut should_cancel: C,
    mut write_decision: W,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
    W: FnMut(&mut TcpStream, &TransferOffer, &TransferDecision) -> NekoDropResult<()>,
{
    if !decide(&offer) {
        write_decision(
            stream,
            &offer,
            &TransferDecision::decline("receiver declined this transfer"),
        )?;
        return Err(NekoDropError::Network(
            "transfer declined by receiver".into(),
        ));
    }
    let resume_plan = match resume_plan_from_offer(receive_dir, &offer) {
        Ok(plan) => plan,
        Err(error) => {
            let _ = write_decision(
                stream,
                &offer,
                &TransferDecision::decline("receiver resume state is not usable"),
            );
            return Err(error);
        }
    };
    if let Err(error) = check_receive_space(receive_dir, offer.total_bytes, &resume_plan) {
        let _ = write_decision(
            stream,
            &offer,
            &TransferDecision::decline("insufficient receive space"),
        );
        return Err(error);
    }
    let decision = TransferDecision::accept_with_resume(resume_files_from_plan(&resume_plan)?);
    write_decision(stream, &offer, &decision)?;
    let resume_offsets = resume_offsets_by_path(&decision.resume_files)?;

    let mut bytes_transferred = resume_plan.total_received_bytes();
    let mut file_index = 0_usize;
    let mut on_progress = on_progress;
    let files = receive_encrypted_file_frames_with_expected_count(
        stream,
        offer.file_count,
        keys,
        |header, stream| {
            if should_cancel() {
                return Err(NekoDropError::TransferCancelled);
            }
            let expected = offer.files.get(file_index).ok_or_else(|| {
                NekoDropError::Network(format!(
                    "received unexpected extra file frame: {}",
                    header.manifest_path
                ))
            })?;
            if header.manifest_path != expected.manifest_path
                || header.size != expected.size
                || !header.sha256.eq_ignore_ascii_case(&expected.sha256)
            {
                return Err(NekoDropError::Network(format!(
                    "incoming file does not match accepted offer: {}",
                    header.manifest_path
                )));
            }
            let expected_offset = resume_offsets
                .get(header.manifest_path.as_str())
                .copied()
                .unwrap_or(0);
            if header.offset != expected_offset {
                return Err(NekoDropError::Network(format!(
                    "incoming file resume offset does not match accepted decision for {}: {} != {}",
                    header.manifest_path, header.offset, expected_offset
                )));
            }
            file_index += 1;
            on_progress(TransferProgressEvent::Receiving(TransferProgress {
                manifest_path: header.manifest_path.clone(),
                file_index,
                file_count: offer.file_count,
                file_bytes_transferred: header.offset,
                file_size: header.size,
                bytes_transferred,
                total_bytes: offer.total_bytes,
            }));
            let mut last_file_bytes = header.offset;
            let received = write_received_file_with_resume_and_cancel(
                receive_dir,
                &header.manifest_path,
                header.size,
                &header.sha256,
                header.offset,
                stream,
                |file_bytes| {
                    let delta = file_bytes.saturating_sub(last_file_bytes);
                    last_file_bytes = file_bytes;
                    on_progress(TransferProgressEvent::Receiving(TransferProgress {
                        manifest_path: header.manifest_path.clone(),
                        file_index,
                        file_count: offer.file_count,
                        file_bytes_transferred: file_bytes,
                        file_size: header.size,
                        bytes_transferred: bytes_transferred.saturating_add(delta),
                        total_bytes: offer.total_bytes,
                    }));
                },
                &mut should_cancel,
            )?;
            bytes_transferred = bytes_transferred
                .saturating_add(received.bytes_written.saturating_sub(header.offset));
            on_progress(TransferProgressEvent::Verifying {
                manifest_path: received.manifest_path.clone(),
                bytes_transferred,
                total_bytes: offer.total_bytes,
            });
            Ok(received)
        },
    )?;
    if files.len() != offer.file_count {
        return Err(NekoDropError::Network(format!(
            "received file count does not match accepted offer: {} != {}",
            files.len(),
            offer.file_count
        )));
    }
    let bundle = maybe_stage_received_bundle(
        receive_dir,
        &offer.root_name,
        bundle_staging_root,
        security_mode,
    )?;

    Ok(TransferReceiveReport {
        transfer_id: offer.transfer_id,
        root_name: offer.root_name,
        security_mode,
        sender_device_id: offer.sender_device_id,
        sender_device_name: offer.sender_device_name,
        sender_public_key_fingerprint: offer.sender_public_key_fingerprint,
        files,
        bundle,
    })
}
