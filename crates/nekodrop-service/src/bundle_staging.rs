//! Received bundle staging policy and reports.

use super::*;

pub(super) fn maybe_stage_received_bundle(
    receive_dir: &Path,
    root_name: &str,
    bundle_staging_root: Option<&Path>,
    security_mode: TransferSecurityMode,
) -> NekoDropResult<Option<ReceivedBundleReport>> {
    let Some(bundle_staging_root) = bundle_staging_root else {
        return Ok(None);
    };
    let received_root = safe_join_receive_path(receive_dir, root_name)?;
    if !received_root.join("bundle.json").exists() {
        return Ok(None);
    }
    let detected = match nekodrop_storage::detect_bundle_directory(&received_root)? {
        Some(detected) => detected,
        None => return Ok(None),
    };
    if !can_stage_received_bundle_for_import(detected.manifest.bundle_type, security_mode) {
        return Ok(None);
    }
    stage_bundle_directory(&received_root, bundle_staging_root)
        .map(staged_bundle_to_report)
        .map(Some)
}

pub(super) fn can_stage_received_bundle_for_import(
    bundle_type: BundleType,
    security_mode: TransferSecurityMode,
) -> bool {
    received_bundle_staging_block_reason(bundle_type, security_mode).is_none()
}

pub fn received_bundle_staging_block_reason(
    bundle_type: BundleType,
    security_mode: TransferSecurityMode,
) -> Option<ReceivedBundleStagingBlockReason> {
    if security_mode == TransferSecurityMode::LegacyPlain {
        return Some(ReceivedBundleStagingBlockReason::LegacyPlain);
    }
    if bundle_type.requires_authenticated_encrypted_session()
        && security_mode != TransferSecurityMode::AuthenticatedEncryptedSession
    {
        return Some(ReceivedBundleStagingBlockReason::SensitiveBundleRequiresAuthenticatedSession);
    }
    None
}

fn staged_bundle_to_report(staged: StagedBundle) -> ReceivedBundleReport {
    let manifest = staged.detected.manifest;
    ReceivedBundleReport {
        bundle_id: manifest.bundle_id,
        bundle_type: manifest.bundle_type,
        display_name: manifest.display_name,
        source_app: manifest.source_app,
        file_count: manifest.summary.file_count,
        total_bytes: manifest.summary.total_bytes,
        staging_path: staged.staging_path,
        import_allowed: staged.detected.import_policy == BundleImportPolicy::ImportAllowed,
    }
}
