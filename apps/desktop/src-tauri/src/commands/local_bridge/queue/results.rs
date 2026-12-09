//! Recording of Local Bridge action results and lifecycle updates.

use super::*;

pub(crate) fn push_failed_local_bridge_action_result(
    runtime: &LocalBridgeRuntimeState,
    action: &LocalBridgePendingAction,
    error: &str,
) -> Result<(), String> {
    push_local_bridge_action_lifecycle_result(
        runtime,
        local_bridge_action_lifecycle_result(
            action,
            LocalBridgeActionLifecycleStatus::Failed,
            None,
            error,
            None,
            match action {
                LocalBridgePendingAction::SendBundle(action) => Some(action.bundle_type),
                LocalBridgePendingAction::ImportBundle(action) => action.expected_bundle_type,
                LocalBridgePendingAction::RollbackBundleImport(_) => None,
            },
            match action {
                LocalBridgePendingAction::SendBundle(action) => action.target_device_id.as_deref(),
                LocalBridgePendingAction::ImportBundle(_) => None,
                LocalBridgePendingAction::RollbackBundleImport(_) => None,
            },
            now_ms(),
        ),
    )
}

pub(crate) fn push_local_bridge_pending_action_queued(
    runtime: &LocalBridgeRuntimeState,
    action: LocalBridgePendingAction,
    now_ms: u128,
) -> Result<(), String> {
    let result = local_bridge_action_lifecycle_result(
        &action,
        LocalBridgeActionLifecycleStatus::Queued,
        None,
        "local bridge action is queued for the desktop runtime",
        local_bridge_pending_action_bundle_id(&action),
        local_bridge_pending_action_bundle_type(&action),
        local_bridge_pending_action_target_device_id(&action),
        now_ms,
    );
    let mut actions = runtime
        .pending_actions
        .lock()
        .map_err(|error| error.to_string())?;
    actions.retain(|existing| !local_bridge_pending_actions_are_same_request(existing, &action));
    actions.push(action);
    if actions.len() > LOCAL_BRIDGE_PENDING_ACTION_QUEUE_LIMIT {
        let excess = actions.len() - LOCAL_BRIDGE_PENDING_ACTION_QUEUE_LIMIT;
        actions.drain(0..excess);
    }
    runtime.pending_actions_signal.notify_one();
    push_local_bridge_action_lifecycle_result(runtime, result)?;
    Ok(())
}

pub(crate) fn push_local_bridge_pending_action_result(
    runtime: &LocalBridgeRuntimeState,
    result: &LocalBridgeBundleSendPreflightDto,
) -> Result<(), String> {
    let Some(request_id) = result.request_id.clone() else {
        return Ok(());
    };
    let Some(client_id) = result.client_id.clone() else {
        return Ok(());
    };
    let Some(client_display_name) = result.client_display_name.clone() else {
        return Ok(());
    };
    let client_app_kind = result.client_app_kind.clone();
    let Some(requested_at_ms) = result.requested_at_ms else {
        return Ok(());
    };
    let Some(claimed_at_ms) = result.claimed_at_ms else {
        return Ok(());
    };
    let event_id = format!("bridge-action-{request_id}-{claimed_at_ms}");

    let result = LocalBridgePendingActionResult {
        request_id: request_id.clone(),
        action_kind: "bundle.send".to_string(),
        client_id: client_id.clone(),
        client_display_name,
        client_app_kind,
        status: result.status.clone(),
        lifecycle_status: None,
        reason: result.reason.clone(),
        message: result.message.clone(),
        bundle_id: result.bundle_id.clone(),
        bundle_type: result.bundle_type.clone(),
        bundle_root: result.bundle_root.clone(),
        target_device_id: result.target_device_id.clone(),
        require_trusted_device: result.require_trusted_device,
        conflict_strategy: None,
        skipped_file_count: 0,
        import_receipt_path: None,
        rollback_file_count: 0,
        rollback_blocking_reason: None,
        rolled_back_file_count: 0,
        requested_at_ms,
        claimed_at_ms,
    };
    push_local_bridge_pending_action_result_record(runtime, result.clone())?;

    let status = match result.status.as_str() {
        "ready" => LocalBridgeBundleSendPreflightStatus::Ready,
        "failed_preflight" => LocalBridgeBundleSendPreflightStatus::FailedPreflight,
        _ => return Ok(()),
    };
    push_local_bridge_runtime_event(
        runtime,
        LocalBridgeEvent::BundleSendPreflight(LocalBridgeBundleSendPreflightEvent {
            event_id,
            request_id,
            client_id,
            client_app_kind: result.client_app_kind.clone(),
            status,
            reason: result.reason.clone(),
            bundle_id: result.bundle_id.clone(),
            bundle_type: result
                .bundle_type
                .as_deref()
                .and_then(bundle_type_from_label),
            target_device_id: result.target_device_id.clone(),
        }),
    )?;
    Ok(())
}

pub(crate) fn push_local_bridge_pending_action_result_record(
    runtime: &LocalBridgeRuntimeState,
    result: LocalBridgePendingActionResult,
) -> Result<(), String> {
    let mut results = runtime
        .pending_action_results
        .lock()
        .map_err(|error| error.to_string())?;
    results.retain(|existing| {
        existing.request_id != result.request_id
            || existing.action_kind != result.action_kind
            || existing.client_id != result.client_id
            || existing.client_app_kind != result.client_app_kind
    });
    results.push(result);
    if results.len() > LOCAL_BRIDGE_PENDING_ACTION_RESULT_LIMIT {
        let excess = results.len() - LOCAL_BRIDGE_PENDING_ACTION_RESULT_LIMIT;
        results.drain(0..excess);
    }
    runtime.events_signal.notify_all();
    Ok(())
}

pub(crate) fn push_local_bridge_action_lifecycle_result(
    runtime: &LocalBridgeRuntimeState,
    result: LocalBridgePendingActionResult,
) -> Result<(), String> {
    push_local_bridge_pending_action_result_record(runtime, result.clone())?;
    push_local_bridge_runtime_event(
        runtime,
        LocalBridgeEvent::ActionUpdated(LocalBridgeActionUpdatedEvent {
            event_id: format!(
                "bridge-action-{}-{}-{}",
                result.request_id,
                result
                    .lifecycle_status
                    .as_deref()
                    .unwrap_or(result.status.as_str()),
                result.claimed_at_ms
            ),
            request_id: result.request_id,
            action_kind: result.action_kind,
            client_id: result.client_id,
            client_app_kind: result.client_app_kind,
            status: local_bridge_lifecycle_status_from_label(
                result
                    .lifecycle_status
                    .as_deref()
                    .unwrap_or(result.status.as_str()),
            ),
            reason: result.reason,
            message: result.message,
            bundle_id: result.bundle_id,
            bundle_type: result
                .bundle_type
                .as_deref()
                .and_then(bundle_type_from_label),
            target_device_id: result.target_device_id,
            updated_at_ms: result.claimed_at_ms,
        }),
    )
}

pub(crate) fn local_bridge_lifecycle_status_from_label(
    label: &str,
) -> LocalBridgeActionLifecycleStatus {
    match label {
        "queued" => LocalBridgeActionLifecycleStatus::Queued,
        "running" => LocalBridgeActionLifecycleStatus::Running,
        "succeeded" => LocalBridgeActionLifecycleStatus::Succeeded,
        "conflict" => LocalBridgeActionLifecycleStatus::Conflict,
        "cancelled" => LocalBridgeActionLifecycleStatus::Cancelled,
        _ => LocalBridgeActionLifecycleStatus::Failed,
    }
}
