//! Execution of queued Local Bridge bundle send, import and rollback actions.

use super::*;

pub(crate) fn execute_next_local_bridge_bundle_import_at(
    runtime: &LocalBridgeRuntimeState,
    staging_root: &std::path::Path,
    import_root: &std::path::Path,
    now_ms: u128,
) -> Result<Option<LocalBridgePendingActionResultDto>, String> {
    let action = match take_next_local_bridge_pending_action_raw(runtime)? {
        Some(LocalBridgePendingAction::ImportBundle(action)) => action,
        Some(LocalBridgePendingAction::SendBundle(action)) => {
            push_front_local_bridge_pending_action(
                runtime,
                LocalBridgePendingAction::SendBundle(action),
            )?;
            return Ok(None);
        }
        Some(LocalBridgePendingAction::RollbackBundleImport(action)) => {
            push_front_local_bridge_pending_action(
                runtime,
                LocalBridgePendingAction::RollbackBundleImport(action),
            )?;
            return Ok(None);
        }
        None => return Ok(None),
    };

    push_local_bridge_action_lifecycle_result(
        runtime,
        local_bridge_action_lifecycle_result(
            &LocalBridgePendingAction::ImportBundle(action.clone()),
            LocalBridgeActionLifecycleStatus::Running,
            None,
            "local bridge bundle import is running",
            None,
            action.expected_bundle_type,
            None,
            now_ms,
        ),
    )?;
    let result =
        execute_local_bridge_bundle_import_action(action, staging_root, import_root, now_ms)?;
    push_local_bridge_action_lifecycle_result(runtime, result.clone())?;
    Ok(Some(local_bridge_pending_action_result_to_dto(
        &result, false,
    )))
}

pub(crate) fn execute_next_local_bridge_bundle_send_at(
    state: &AppState,
    trusted_devices: &[TrustedDeviceRecord],
    now_ms: u128,
) -> Result<Option<LocalBridgePendingActionResultDto>, String> {
    execute_next_local_bridge_bundle_send_with(
        &state.local_bridge_runtime,
        trusted_devices,
        now_ms,
        |action| {
            let target_device_id = action
                .target_device_id
                .as_deref()
                .ok_or_else(|| "local bridge bundle send requires target_device_id".to_string())?;
            let (endpoint, peer) = endpoint_and_peer_for_device_id(state, target_device_id)?;
            send_paths_to_endpoint(state, endpoint, action.bundle_root.clone(), peer).map(|_| ())
        },
    )
}

pub(crate) fn execute_local_bridge_bundle_send_action_at(
    state: &AppState,
    action: LocalBridgePendingSendBundleAction,
    now_ms: u128,
) -> Result<LocalBridgePendingActionResultDto, String> {
    let trusted_devices = state
        .trusted_devices
        .lock()
        .map_err(|error| error.to_string())?
        .clone();
    execute_local_bridge_bundle_send_action_with(
        &state.local_bridge_runtime,
        &trusted_devices,
        action,
        now_ms,
        |action| {
            let target_device_id = action
                .target_device_id
                .as_deref()
                .ok_or_else(|| "local bridge bundle send requires target_device_id".to_string())?;
            let (endpoint, peer) = endpoint_and_peer_for_device_id(state, target_device_id)?;
            send_paths_to_endpoint(state, endpoint, action.bundle_root.clone(), peer).map(|_| ())
        },
    )
}

pub(crate) fn execute_next_local_bridge_bundle_send_with<S>(
    runtime: &LocalBridgeRuntimeState,
    trusted_devices: &[TrustedDeviceRecord],
    now_ms: u128,
    mut send_bundle: S,
) -> Result<Option<LocalBridgePendingActionResultDto>, String>
where
    S: FnMut(&LocalBridgePendingSendBundleAction) -> Result<(), String>,
{
    let action = match take_next_local_bridge_pending_action_raw(runtime)? {
        Some(LocalBridgePendingAction::SendBundle(action)) => action,
        Some(LocalBridgePendingAction::ImportBundle(action)) => {
            push_front_local_bridge_pending_action(
                runtime,
                LocalBridgePendingAction::ImportBundle(action),
            )?;
            return Ok(None);
        }
        Some(LocalBridgePendingAction::RollbackBundleImport(action)) => {
            push_front_local_bridge_pending_action(
                runtime,
                LocalBridgePendingAction::RollbackBundleImport(action),
            )?;
            return Ok(None);
        }
        None => return Ok(None),
    };

    execute_local_bridge_bundle_send_action_with(
        runtime,
        trusted_devices,
        action,
        now_ms,
        &mut send_bundle,
    )
    .map(Some)
}

pub(crate) fn execute_local_bridge_bundle_send_action_with<S>(
    runtime: &LocalBridgeRuntimeState,
    trusted_devices: &[TrustedDeviceRecord],
    action: LocalBridgePendingSendBundleAction,
    now_ms: u128,
    mut send_bundle: S,
) -> Result<LocalBridgePendingActionResultDto, String>
where
    S: FnMut(&LocalBridgePendingSendBundleAction) -> Result<(), String>,
{
    push_local_bridge_action_lifecycle_result(
        runtime,
        local_bridge_action_lifecycle_result(
            &LocalBridgePendingAction::SendBundle(action.clone()),
            LocalBridgeActionLifecycleStatus::Running,
            None,
            "local bridge bundle send is running",
            None,
            Some(action.bundle_type),
            action.target_device_id.as_deref(),
            now_ms,
        ),
    )?;
    let preflight =
        preflight_local_bridge_bundle_send_action(action.clone(), trusted_devices, now_ms)?;
    let result = if preflight.status != "ready" {
        local_bridge_bundle_send_result_from_preflight("failed", &preflight, &action, now_ms)
    } else if action.target_device_id.as_deref().is_none() {
        local_bridge_bundle_send_result(
            "failed",
            &action,
            preflight.bundle_id.as_deref(),
            preflight
                .bundle_type
                .as_deref()
                .and_then(bundle_type_from_label),
            Some("target_device_required"),
            "local bridge bundle send requires target_device_id before desktop execution",
            now_ms,
        )
    } else {
        match send_bundle(&action) {
            Ok(()) => local_bridge_bundle_send_result(
                "completed",
                &action,
                preflight.bundle_id.as_deref(),
                preflight
                    .bundle_type
                    .as_deref()
                    .and_then(bundle_type_from_label),
                None,
                "local bridge bundle was sent by the desktop runtime",
                now_ms,
            ),
            Err(error) => local_bridge_bundle_send_result(
                "failed",
                &action,
                preflight.bundle_id.as_deref(),
                preflight
                    .bundle_type
                    .as_deref()
                    .and_then(bundle_type_from_label),
                Some("bundle_send_failed"),
                &format!(
                    "local bridge bundle send failed: {}",
                    friendly_transfer_error(&error)
                ),
                now_ms,
            ),
        }
    };
    push_local_bridge_action_lifecycle_result(runtime, result.clone())?;
    Ok(local_bridge_pending_action_result_to_dto(&result, false))
}

pub(crate) fn execute_local_bridge_bundle_import_action(
    action: LocalBridgePendingImportBundleAction,
    staging_root: &std::path::Path,
    import_root: &std::path::Path,
    now_ms: u128,
) -> Result<LocalBridgePendingActionResult, String> {
    validate_safe_bundle_id(&action.staged_bundle_id)?;
    let staged_path = staging_root.join(&action.staged_bundle_id);
    let detected = match detect_bundle_directory(&staged_path) {
        Ok(Some(detected)) => detected,
        Ok(None) => {
            return Ok(local_bridge_bundle_import_result(
                "failed",
                &action,
                Some("bundle_manifest_missing"),
                "local bridge staged bundle does not contain bundle.json",
                None,
                None,
                0,
                None,
                0,
                now_ms,
            ));
        }
        Err(error) => {
            return Ok(local_bridge_bundle_import_result(
                "failed",
                &action,
                Some("bundle_invalid"),
                &format!("local bridge staged bundle validation failed: {error}"),
                None,
                None,
                0,
                None,
                0,
                now_ms,
            ));
        }
    };

    let bundle_id = detected.manifest.bundle_id.clone();
    let bundle_type = detected.manifest.bundle_type;
    if let Some(expected_bundle_type) = action.expected_bundle_type {
        if bundle_type != expected_bundle_type {
            return Ok(local_bridge_bundle_import_result(
                "failed",
                &action,
                Some("bundle_type_mismatch"),
                "local bridge expected bundle_type does not match the staged bundle manifest",
                Some(bundle_id.as_str()),
                Some(bundle_type),
                0,
                None,
                0,
                now_ms,
            ));
        }
    }

    let conflict_strategy =
        parse_import_conflict_strategy(Some(action.conflict_strategy.as_str()))?;
    match import_staged_bundle_with_strategy_at(
        staging_root,
        import_root,
        &action.staged_bundle_id,
        conflict_strategy,
    ) {
        Ok(imported) => Ok(local_bridge_bundle_import_result(
            "completed",
            &action,
            None,
            "local bridge staged bundle was imported",
            Some(imported.bundle_id.as_str()),
            bundle_type_from_label(&imported.bundle_type).or(Some(bundle_type)),
            imported.import_skipped_file_count,
            imported.import_receipt_path.as_deref(),
            imported.rollback_file_count,
            now_ms,
        )),
        Err(error) => {
            let reason = local_bridge_bundle_import_failure_reason(&error);
            Ok(local_bridge_bundle_import_result(
                "failed",
                &action,
                Some(reason),
                &format!("local bridge staged bundle import failed: {error}"),
                Some(bundle_id.as_str()),
                Some(bundle_type),
                0,
                None,
                0,
                now_ms,
            ))
        }
    }
}

pub(crate) fn execute_local_bridge_bundle_rollback_action(
    action: LocalBridgePendingRollbackBundleImportAction,
    import_root: &std::path::Path,
    now_ms: u128,
) -> Result<LocalBridgePendingActionResult, String> {
    validate_safe_bundle_id(&action.bundle_id)?;
    match rollback_imported_bundle_at(import_root, &action.bundle_id) {
        Ok(rolled_back) => Ok(local_bridge_bundle_rollback_result(
            "completed",
            &action,
            None,
            None,
            "local bridge bundle import was rolled back",
            rolled_back.rolled_back_file_count,
            now_ms,
        )),
        Err(error) => {
            let reason = local_bridge_bundle_rollback_failure_reason(&error);
            let rollback_blocking_reason = local_bridge_bundle_rollback_blocking_reason(&error);
            Ok(local_bridge_bundle_rollback_result(
                "failed",
                &action,
                Some(reason),
                rollback_blocking_reason,
                &format!("local bridge bundle rollback failed: {error}"),
                0,
                now_ms,
            ))
        }
    }
}

pub(crate) fn local_bridge_bundle_import_failure_reason(error: &str) -> &'static str {
    if error.contains("destination already exists") {
        return "bundle_import_conflict";
    }
    "bundle_import_failed"
}

pub(crate) fn local_bridge_bundle_rollback_failure_reason(error: &str) -> &'static str {
    if error.contains("没有找到资料包导入记录") {
        return "bundle_import_receipt_missing";
    }
    if error.contains("destination_missing")
        || error.contains("imported_file_missing")
        || error.contains("already_rolled_back")
    {
        return "bundle_rollback_blocked";
    }
    "bundle_rollback_failed"
}

pub(crate) fn local_bridge_bundle_rollback_blocking_reason(error: &str) -> Option<&'static str> {
    if error.contains("destination_missing") {
        return Some("destination_missing");
    }
    if error.contains("imported_file_missing") {
        return Some("imported_file_missing");
    }
    if error.contains("already_rolled_back") {
        return Some("already_rolled_back");
    }
    None
}
