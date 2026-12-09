//! Local Bridge pending action queue: Tauri command entry points and shared limits.
//! Queue operations, retry handling, preflight, execution, result recording and the
//! runtime worker live in submodules and are re-exported unchanged.

use super::super::*;
use super::*;

mod execution;
mod operations;
mod preflight;
mod results;
mod retry;
mod worker;

pub(crate) use execution::*;
pub(crate) use operations::*;
pub(crate) use preflight::*;
pub(crate) use results::*;
pub(crate) use retry::*;
pub(crate) use worker::*;

pub(crate) const LOCAL_BRIDGE_PENDING_ACTION_QUEUE_LIMIT: usize = 128;

pub(crate) const LOCAL_BRIDGE_PENDING_ACTION_RESULT_LIMIT: usize = 128;

#[tauri::command(async)]
pub fn list_local_bridge_pending_actions(
    state: State<'_, AppState>,
) -> Result<LocalBridgePendingActionListDto, String> {
    Ok(LocalBridgePendingActionListDto {
        actions: list_local_bridge_pending_actions_at(&state.local_bridge_runtime)?,
    })
}

#[tauri::command(async)]
pub fn remove_local_bridge_pending_action(
    state: State<'_, AppState>,
    request_id: String,
) -> Result<LocalBridgePendingActionRemoveDto, String> {
    let removed = remove_local_bridge_pending_action_at(&state.local_bridge_runtime, &request_id)?;
    Ok(LocalBridgePendingActionRemoveDto {
        removed,
        actions: list_local_bridge_pending_actions_at(&state.local_bridge_runtime)?,
    })
}

#[tauri::command(async)]
pub fn respond_local_bridge_pending_action(
    state: State<'_, AppState>,
    request_id: String,
    accept: bool,
) -> Result<LocalBridgePendingActionRespondDto, String> {
    let runtime = &state.local_bridge_runtime;

    if !accept {
        let action = take_local_bridge_pending_action_by_request_id(runtime, &request_id)?;
        let declined = action.is_some();
        if let Some(action) = action {
            // The protocol has no dedicated "declined" lifecycle status; the
            // message distinguishes a user rejection from a plain removal.
            push_local_bridge_action_lifecycle_result(
                runtime,
                local_bridge_action_lifecycle_result(
                    &action,
                    LocalBridgeActionLifecycleStatus::Cancelled,
                    None,
                    "local bridge action was declined by the desktop user",
                    None,
                    match &action {
                        LocalBridgePendingAction::SendBundle(action) => Some(action.bundle_type),
                        LocalBridgePendingAction::ImportBundle(action) => {
                            action.expected_bundle_type
                        }
                        LocalBridgePendingAction::RollbackBundleImport(_) => None,
                    },
                    match &action {
                        LocalBridgePendingAction::SendBundle(action) => {
                            action.target_device_id.as_deref()
                        }
                        LocalBridgePendingAction::ImportBundle(_) => None,
                        LocalBridgePendingAction::RollbackBundleImport(_) => None,
                    },
                    now_ms(),
                ),
            )?;
        }
        return Ok(LocalBridgePendingActionRespondDto {
            handled: declined,
            accepted: false,
            result: None,
            actions: list_local_bridge_pending_actions_at(runtime)?,
        });
    }

    let action = take_local_bridge_pending_action_by_request_id(runtime, &request_id)?;
    let Some(action) = action else {
        return Ok(LocalBridgePendingActionRespondDto {
            handled: false,
            accepted: true,
            result: None,
            actions: list_local_bridge_pending_actions_at(runtime)?,
        });
    };

    // On failure the action is already gone from the queue, so record a
    // failed lifecycle result here; otherwise the client would wait forever
    // on a "running" action that will never finish.
    let pending_action = action.clone();
    let result = match action {
        LocalBridgePendingAction::SendBundle(action) => {
            execute_local_bridge_bundle_send_action_at(&state, action, now_ms()).map(Some)
        }
        LocalBridgePendingAction::ImportBundle(action) => {
            let staging_root = bundle_staging_root()?;
            let import_root = bundle_import_root()?;
            let result = execute_local_bridge_bundle_import_action(
                action,
                &staging_root,
                &import_root,
                now_ms(),
            );
            match result {
                Ok(result) => {
                    push_local_bridge_pending_action_result_record(runtime, result.clone())?;
                    Ok(Some(local_bridge_pending_action_result_to_dto(
                        &result, false,
                    )))
                }
                Err(error) => {
                    push_failed_local_bridge_action_result(runtime, &pending_action, &error)?;
                    Err(error)
                }
            }
        }
        LocalBridgePendingAction::RollbackBundleImport(action) => {
            let import_root = bundle_import_root()?;
            let result =
                execute_local_bridge_bundle_rollback_action(action, &import_root, now_ms());
            match result {
                Ok(result) => {
                    push_local_bridge_action_lifecycle_result(runtime, result.clone())?;
                    Ok(Some(local_bridge_pending_action_result_to_dto(
                        &result, false,
                    )))
                }
                Err(error) => {
                    push_failed_local_bridge_action_result(runtime, &pending_action, &error)?;
                    Err(error)
                }
            }
        }
    }?;

    Ok(LocalBridgePendingActionRespondDto {
        handled: true,
        accepted: true,
        result,
        actions: list_local_bridge_pending_actions_at(runtime)?,
    })
}

#[tauri::command(async)]
pub fn list_local_bridge_pending_action_results(
    state: State<'_, AppState>,
) -> Result<LocalBridgePendingActionResultListDto, String> {
    Ok(LocalBridgePendingActionResultListDto {
        results: list_local_bridge_pending_action_results_at(&state.local_bridge_runtime)?,
    })
}

#[tauri::command(async)]
pub fn take_next_local_bridge_pending_action(
    state: State<'_, AppState>,
) -> Result<LocalBridgePendingActionTakeDto, String> {
    let action = take_next_local_bridge_pending_action_at(&state.local_bridge_runtime)?;
    let remaining_count = state
        .local_bridge_runtime
        .pending_actions
        .lock()
        .map_err(|error| error.to_string())?
        .len();
    Ok(LocalBridgePendingActionTakeDto {
        action,
        remaining_count,
    })
}

#[tauri::command(async)]
pub fn preflight_next_local_bridge_bundle_send(
    state: State<'_, AppState>,
) -> Result<LocalBridgeBundleSendPreflightDto, String> {
    let trusted_devices = state
        .trusted_devices
        .lock()
        .map_err(|error| error.to_string())?
        .clone();
    preflight_next_local_bridge_bundle_send_at(
        &state.local_bridge_runtime,
        &trusted_devices,
        now_ms(),
    )
}

#[tauri::command(async)]
pub fn execute_next_local_bridge_bundle_import(
    state: State<'_, AppState>,
) -> Result<Option<LocalBridgePendingActionResultDto>, String> {
    let staging_root = bundle_staging_root()?;
    let import_root = bundle_import_root()?;
    execute_next_local_bridge_bundle_import_at(
        &state.local_bridge_runtime,
        &staging_root,
        &import_root,
        now_ms(),
    )
}

#[tauri::command(async)]
pub fn execute_next_local_bridge_bundle_send(
    state: State<'_, AppState>,
) -> Result<Option<LocalBridgePendingActionResultDto>, String> {
    let trusted_devices = state
        .trusted_devices
        .lock()
        .map_err(|error| error.to_string())?
        .clone();
    execute_next_local_bridge_bundle_send_at(&state, &trusted_devices, now_ms())
}

#[tauri::command(async)]
pub fn run_local_bridge_runtime_worker_once(
    state: State<'_, AppState>,
) -> Result<Option<LocalBridgePendingActionResultDto>, String> {
    run_local_bridge_runtime_worker_once_at(&state, now_ms())
}
