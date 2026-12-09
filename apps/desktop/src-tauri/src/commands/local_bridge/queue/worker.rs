//! Background runtime worker that drains the Local Bridge pending action queue.

use super::*;

pub(crate) fn start_local_bridge_runtime_worker(app: AppHandle) {
    thread::spawn(move || loop {
        let state = app.state::<AppState>();
        {
            // 锁中毒时恢复数据继续执行，而非静默跳过（跳过会让状态永久卡住）
            let mut actions = state
                .local_bridge_runtime
                .pending_actions
                .lock()
                .unwrap_or_else(|poisoned| poisoned.into_inner());
            while actions.is_empty() {
                match state
                    .local_bridge_runtime
                    .pending_actions_signal
                    .wait_timeout(actions, Duration::from_secs(30))
                {
                    Ok((next_actions, wait_result)) => {
                        actions = next_actions;
                        if !actions.is_empty() || !wait_result.timed_out() {
                            break;
                        }
                    }
                    Err(error) => {
                        eprintln!("local bridge worker wait failed: {error}");
                        break;
                    }
                }
            }
        }
        if let Err(error) = run_local_bridge_runtime_worker_once_at(&state, now_ms()) {
            eprintln!("local bridge worker failed: {error}");
            thread::sleep(Duration::from_millis(500));
        }
    });
}

pub(crate) fn run_local_bridge_runtime_worker_once_at(
    state: &AppState,
    now_ms: u128,
) -> Result<Option<LocalBridgePendingActionResultDto>, String> {
    let action = take_next_local_bridge_pending_action_raw(&state.local_bridge_runtime)?;
    match action {
        Some(LocalBridgePendingAction::SendBundle(action)) => {
            execute_local_bridge_bundle_send_action_at(state, action, now_ms).map(Some)
        }
        Some(LocalBridgePendingAction::ImportBundle(action)) => {
            let staging_root = bundle_staging_root()?;
            let import_root = bundle_import_root()?;
            let result = execute_local_bridge_bundle_import_action(
                action,
                &staging_root,
                &import_root,
                now_ms,
            )?;
            push_local_bridge_pending_action_result_record(
                &state.local_bridge_runtime,
                result.clone(),
            )?;
            Ok(Some(local_bridge_pending_action_result_to_dto(
                &result, false,
            )))
        }
        Some(LocalBridgePendingAction::RollbackBundleImport(action)) => {
            let import_root = bundle_import_root()?;
            let result = execute_local_bridge_bundle_rollback_action(action, &import_root, now_ms)?;
            push_local_bridge_action_lifecycle_result(&state.local_bridge_runtime, result.clone())?;
            Ok(Some(local_bridge_pending_action_result_to_dto(
                &result, false,
            )))
        }
        None => Ok(None),
    }
}
