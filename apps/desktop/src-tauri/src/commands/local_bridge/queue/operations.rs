//! Pending action queue operations: listing, taking, removal and action construction.

use super::*;

pub(crate) fn local_bridge_pending_action_kind(action: &LocalBridgePendingAction) -> &'static str {
    match action {
        LocalBridgePendingAction::SendBundle(_) => "bundle.send",
        LocalBridgePendingAction::ImportBundle(_) => "bundle.import",
        LocalBridgePendingAction::RollbackBundleImport(_) => "bundle.rollback",
    }
}

pub(crate) fn local_bridge_pending_action_client(
    action: &LocalBridgePendingAction,
) -> &LocalBridgeClientIdentity {
    match action {
        LocalBridgePendingAction::SendBundle(action) => &action.client,
        LocalBridgePendingAction::ImportBundle(action) => &action.client,
        LocalBridgePendingAction::RollbackBundleImport(action) => &action.client,
    }
}

pub(crate) fn list_local_bridge_pending_actions_at(
    runtime: &LocalBridgeRuntimeState,
) -> Result<Vec<LocalBridgePendingActionDto>, String> {
    let actions = runtime
        .pending_actions
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(actions
        .iter()
        .map(|action| local_bridge_pending_action_to_dto(action, false))
        .collect())
}

pub(crate) fn take_next_local_bridge_pending_action_at(
    runtime: &LocalBridgeRuntimeState,
) -> Result<Option<LocalBridgePendingActionDto>, String> {
    Ok(take_next_local_bridge_pending_action_raw(runtime)?
        .map(|action| local_bridge_pending_action_to_dto(&action, true)))
}

pub(crate) fn take_next_local_bridge_pending_action_raw(
    runtime: &LocalBridgeRuntimeState,
) -> Result<Option<LocalBridgePendingAction>, String> {
    let mut actions = runtime
        .pending_actions
        .lock()
        .map_err(|error| error.to_string())?;
    if actions.is_empty() {
        return Ok(None);
    }
    Ok(Some(actions.remove(0)))
}

pub(crate) fn push_front_local_bridge_pending_action(
    runtime: &LocalBridgeRuntimeState,
    action: LocalBridgePendingAction,
) -> Result<(), String> {
    let mut actions = runtime
        .pending_actions
        .lock()
        .map_err(|error| error.to_string())?;
    actions.insert(0, action);
    runtime.pending_actions_signal.notify_one();
    Ok(())
}

pub(crate) fn list_local_bridge_pending_action_results_at(
    runtime: &LocalBridgeRuntimeState,
) -> Result<Vec<LocalBridgePendingActionResultDto>, String> {
    let results = runtime
        .pending_action_results
        .lock()
        .map_err(|error| error.to_string())?;
    Ok(results
        .iter()
        .map(|result| local_bridge_pending_action_result_to_dto(result, false))
        .collect())
}

pub(crate) fn take_local_bridge_pending_action_by_request_id(
    runtime: &LocalBridgeRuntimeState,
    request_id: &str,
) -> Result<Option<LocalBridgePendingAction>, String> {
    if request_id.trim().is_empty() {
        return Err("request_id 不能为空".to_string());
    }
    let mut actions = runtime
        .pending_actions
        .lock()
        .map_err(|error| error.to_string())?;
    let Some(position) = actions
        .iter()
        .position(|action| local_bridge_pending_action_request_id(action) == request_id)
    else {
        return Ok(None);
    };
    Ok(Some(actions.remove(position)))
}

pub(crate) fn remove_local_bridge_pending_action_at(
    runtime: &LocalBridgeRuntimeState,
    request_id: &str,
) -> Result<bool, String> {
    let Some(action) = take_local_bridge_pending_action_by_request_id(runtime, request_id)? else {
        return Ok(false);
    };
    push_local_bridge_action_lifecycle_result(
        runtime,
        local_bridge_action_lifecycle_result(
            &action,
            LocalBridgeActionLifecycleStatus::Cancelled,
            None,
            "local bridge action was cancelled before execution",
            None,
            match &action {
                LocalBridgePendingAction::SendBundle(action) => Some(action.bundle_type),
                LocalBridgePendingAction::ImportBundle(action) => action.expected_bundle_type,
                LocalBridgePendingAction::RollbackBundleImport(_) => None,
            },
            match &action {
                LocalBridgePendingAction::SendBundle(action) => action.target_device_id.as_deref(),
                LocalBridgePendingAction::ImportBundle(_) => None,
                LocalBridgePendingAction::RollbackBundleImport(_) => None,
            },
            now_ms(),
        ),
    )?;
    Ok(true)
}

pub(crate) fn local_bridge_pending_action_request_id(action: &LocalBridgePendingAction) -> &str {
    match action {
        LocalBridgePendingAction::SendBundle(action) => &action.request_id,
        LocalBridgePendingAction::ImportBundle(action) => &action.request_id,
        LocalBridgePendingAction::RollbackBundleImport(action) => &action.request_id,
    }
}

pub(crate) fn local_bridge_pending_send_action_from_request(
    request: &nekolink_protocol::LocalBridgeSendBundleRequest,
    now_ms: u128,
) -> Result<LocalBridgePendingSendBundleAction, String> {
    let client = request
        .client
        .clone()
        .ok_or_else(|| "authorized local bridge send requires a client identity".to_string())?;
    Ok(LocalBridgePendingSendBundleAction {
        request_id: request.request_id.clone(),
        client,
        target_device_id: request.target_device_id.clone(),
        bundle_root: request.bundle_root.clone(),
        bundle_type: request.bundle_type,
        require_trusted_device: request.require_trusted_device,
        requested_at_ms: now_ms,
    })
}

pub(crate) fn local_bridge_pending_import_action_from_request(
    request: &nekolink_protocol::LocalBridgeImportBundleRequest,
    now_ms: u128,
) -> Result<LocalBridgePendingImportBundleAction, String> {
    let client = request
        .client
        .clone()
        .ok_or_else(|| "authorized local bridge import requires a client identity".to_string())?;
    Ok(LocalBridgePendingImportBundleAction {
        request_id: request.request_id.clone(),
        client,
        staged_bundle_id: request.staged_bundle_id.clone(),
        expected_bundle_type: request.expected_bundle_type,
        conflict_strategy: request
            .conflict_strategy
            .clone()
            .unwrap_or_else(|| "reject".to_string()),
        requested_at_ms: now_ms,
    })
}

pub(crate) fn local_bridge_pending_rollback_action_from_request(
    request: &nekolink_protocol::LocalBridgeRollbackBundleImportRequest,
    now_ms: u128,
) -> Result<LocalBridgePendingRollbackBundleImportAction, String> {
    let client = request
        .client
        .clone()
        .ok_or_else(|| "authorized local bridge rollback requires a client identity".to_string())?;
    Ok(LocalBridgePendingRollbackBundleImportAction {
        request_id: request.request_id.clone(),
        client,
        bundle_id: request.bundle_id.clone(),
        requested_at_ms: now_ms,
    })
}
