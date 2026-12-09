//! Transfer planning: source plans, connection codes, outgoing frames, offers,
//! resume plans and transfer ids.

use super::*;

pub fn create_transfer_plan(paths: &[PathBuf]) -> NekoDropResult<TransferSourcePlan> {
    create_source_plan_from_paths(paths)
}

pub fn create_transfer_plan_with_scan_progress<F>(
    paths: &[PathBuf],
    on_progress: F,
) -> NekoDropResult<TransferSourcePlan>
where
    F: FnMut(TransferPlanScanProgress),
{
    create_source_plan_from_paths_with_progress(paths, on_progress)
}

pub fn connection_code_for_endpoint(
    endpoint: Endpoint,
    device_name: Option<&str>,
) -> NekoDropResult<String> {
    let mut ticket = ConnectionTicket::new(endpoint)?;
    if let Some(device_name) = device_name {
        ticket = ticket.with_device_name(device_name);
    }
    ticket.to_code()
}

pub fn endpoint_from_connection_code(code: &str) -> NekoDropResult<Endpoint> {
    Ok(ConnectionTicket::parse(code)?.endpoint)
}

pub fn outgoing_frames_from_plan(plan: &TransferSourcePlan) -> Vec<OutgoingFileFrame> {
    plan.files
        .iter()
        .map(|file| {
            OutgoingFileFrame::new(
                file.manifest_path.clone(),
                file.source_path.clone(),
                file.sha256.clone(),
            )
        })
        .collect()
}

pub fn offer_from_plan(plan: &TransferSourcePlan) -> TransferOffer {
    offer_from_plan_with_sender_identity(plan, None)
}

pub fn offer_from_plan_with_sender_identity(
    plan: &TransferSourcePlan,
    sender_identity: Option<&DeviceIdentity>,
) -> TransferOffer {
    let offer = TransferOffer::new(
        next_transfer_id(),
        plan.manifest.root_name.clone(),
        plan.files
            .iter()
            .map(|file| TransferOfferFile {
                manifest_path: file.manifest_path.clone(),
                size: file.size,
                sha256: file.sha256.clone(),
            })
            .collect(),
    );

    if let Some(identity) = sender_identity {
        return offer.with_sender_identity(identity);
    }

    offer
}

pub(super) fn resume_plan_from_offer(
    receive_dir: &Path,
    offer: &TransferOffer,
) -> NekoDropResult<ResumePlan> {
    let expected_files = offer
        .files
        .iter()
        .map(|file| {
            ResumeExpectedFile::new(
                file.manifest_path.clone(),
                file.size,
                Some(file.sha256.clone()),
            )
        })
        .collect::<NekoDropResult<Vec<_>>>()?;
    build_resume_plan_for_files(receive_dir, &offer.transfer_id, &expected_files)
}

pub(super) fn resume_files_from_plan(plan: &ResumePlan) -> NekoDropResult<Vec<TransferResumeFile>> {
    plan.files
        .iter()
        .map(|file| {
            TransferResumeFile::new(file.path.clone(), file.received_bytes).map_err(|error| {
                NekoDropError::Network(format!("{:?}: {}", error.code, error.message))
            })
        })
        .collect()
}

pub(super) fn resume_offsets_by_path(
    resume_files: &[TransferResumeFile],
) -> NekoDropResult<HashMap<&str, u64>> {
    let mut offsets = HashMap::new();
    for file in resume_files {
        if offsets
            .insert(file.manifest_path.as_str(), file.received_bytes)
            .is_some()
        {
            return Err(NekoDropError::Network(format!(
                "duplicate resume path: {}",
                file.manifest_path
            )));
        }
    }
    Ok(offsets)
}

/// 同一毫秒内发起的多个传输会拿到相同时间戳；追加单调序号保证 ID 唯一。
fn next_transfer_id() -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static SEQ: AtomicU64 = AtomicU64::new(0);
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis())
        .unwrap_or_default();
    let seq = SEQ.fetch_add(1, Ordering::Relaxed);
    format!("transfer-{millis}-{seq}")
}
