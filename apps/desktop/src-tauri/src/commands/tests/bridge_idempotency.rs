//! Local Bridge request-id deduplication, retry identity and payload conflict tests.

use super::fixtures::*;
use super::*;

#[test]
fn authorized_local_bridge_mutation_reuses_duplicate_pending_action() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-dedupe-pending-action");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_000,
            5_000,
        ));
    let import_request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-request-import",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "staged_bundle_id": "bundle_1234567890",
            "expected_bundle_type": "skill",
            "conflict_strategy": "rename"
        }
    })
    .to_string();

    let first_response = handle_local_bridge_request_with_runtime_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_500,
    )
    .unwrap();
    let second_response = handle_local_bridge_request_with_runtime_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_700,
    )
    .unwrap();

    assert_eq!(first_response.status, "pending_runtime");
    assert_eq!(second_response.status, "pending_runtime");
    let actions = runtime.pending_actions.lock().unwrap();
    assert_eq!(actions.len(), 1);
    match &actions[0] {
        crate::app_state::LocalBridgePendingAction::ImportBundle(action) => {
            assert_eq!(action.request_id, "bridge-request-import");
            assert_eq!(action.staged_bundle_id, "bundle_1234567890");
            assert_eq!(action.conflict_strategy, "rename");
            assert_eq!(action.requested_at_ms, 1_500);
        }
        other => panic!("expected import bundle action, got {other:?}"),
    }
    drop(actions);
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-request-import");
    assert_eq!(results[0].status, "queued");
    assert_eq!(results[0].bundle_id.as_deref(), Some("bundle_1234567890"));
    assert_eq!(results[0].claimed_at_ms, 1_500);
    assert_eq!(
        runtime.authorizations.lock().unwrap()[0].last_used_at_ms,
        1_700
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn authorized_local_bridge_mutation_retry_matches_identity_not_display_name() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-dedupe-client-display-name");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_000,
            5_000,
        ));
    let import_request = |display_name: &str, staged_bundle_id: &str| {
        serde_json::json!({
            "kind": "bundle.import",
            "payload": {
                "request_id": "bridge-request-import",
                "client": {
                    "client_id": "local-agent-app",
                    "display_name": display_name,
                    "app_kind": "agent"
                },
                "staged_bundle_id": staged_bundle_id,
                "expected_bundle_type": "skill",
                "conflict_strategy": "rename"
            }
        })
        .to_string()
    };

    handle_local_bridge_request_with_runtime_at(
        &import_request("Local Agent App", "bundle_first"),
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_500,
    )
    .unwrap();
    let second_response = handle_local_bridge_request_with_runtime_at(
        &import_request("Renamed Agent App", "bundle_second"),
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_700,
    )
    .unwrap();

    assert_eq!(second_response.status, "conflict");
    assert_eq!(
        second_response.message,
        "local bridge request_id already belongs to a different payload"
    );

    let actions = runtime.pending_actions.lock().unwrap();
    assert_eq!(actions.len(), 1);
    match &actions[0] {
        crate::app_state::LocalBridgePendingAction::ImportBundle(action) => {
            assert_eq!(action.request_id, "bridge-request-import");
            assert_eq!(action.client.display_name, "Local Agent App");
            assert_eq!(action.staged_bundle_id, "bundle_first");
            assert_eq!(action.requested_at_ms, 1_500);
        }
        other => panic!("expected import bundle action, got {other:?}"),
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn authorized_local_bridge_mutations_do_not_dedupe_different_action_kinds() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-dedupe-action-kind");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[
                LocalBridgePermissionScope::BundleSend,
                LocalBridgePermissionScope::BundleImportRequest,
            ],
            1_000,
            5_000,
        ));
    let send_request = serde_json::json!({
        "kind": "bundle.send",
        "payload": {
            "request_id": "bridge-shared-request",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "target_device_id": "device-a",
            "bundle_root": "bundle",
            "bundle_type": "skill",
            "require_trusted_device": true
        }
    })
    .to_string();
    let import_request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-shared-request",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "staged_bundle_id": "bundle_1234567890",
            "expected_bundle_type": "skill",
            "conflict_strategy": "reject"
        }
    })
    .to_string();

    handle_local_bridge_request_with_runtime_at(
        &send_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_500,
    )
    .unwrap();
    handle_local_bridge_request_with_runtime_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_700,
    )
    .unwrap();

    let actions = runtime.pending_actions.lock().unwrap();
    assert_eq!(actions.len(), 2);
    assert!(matches!(
        actions[0],
        crate::app_state::LocalBridgePendingAction::SendBundle(_)
    ));
    assert!(matches!(
        actions[1],
        crate::app_state::LocalBridgePendingAction::ImportBundle(_)
    ));
    drop(actions);
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();
    assert_eq!(results.len(), 2);
    assert!(results
        .iter()
        .any(|result| result.action_kind == "bundle.send"));
    assert!(results
        .iter()
        .any(|result| result.action_kind == "bundle.import"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn authorized_local_bridge_mutation_retry_returns_existing_terminal_result() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-terminal-retry");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_000,
            5_000,
        ));
    runtime
        .pending_action_results
        .lock()
        .unwrap()
        .push(LocalBridgePendingActionResult {
            request_id: "bridge-request-import".to_string(),
            action_kind: "bundle.import".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Agent App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "completed".to_string(),
            lifecycle_status: Some("succeeded".to_string()),
            reason: None,
            message: "local bridge bundle was imported by the desktop runtime".to_string(),
            bundle_id: Some("bundle_1234567890".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: None,
            target_device_id: None,
            require_trusted_device: None,
            conflict_strategy: Some("rename".to_string()),
            skipped_file_count: 0,
            import_receipt_path: Some(
                "/private/local/nekodrop/imports/bundle_1234567890/receipt.json".to_string(),
            ),
            rollback_file_count: 2,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_500,
            claimed_at_ms: 2_000,
        });
    let import_request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-request-import",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Renamed Agent App",
                "app_kind": "agent"
            },
            "staged_bundle_id": "bundle_1234567890",
            "expected_bundle_type": "skill",
            "conflict_strategy": "rename"
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_500,
    )
    .unwrap();

    assert_eq!(response.status, "ok");
    assert_eq!(response.message, "local bridge action result snapshot");
    assert!(runtime.pending_actions.lock().unwrap().is_empty());
    assert_eq!(response.action_results.len(), 1);
    assert_eq!(
        response.action_results[0].request_id,
        "bridge-request-import"
    );
    assert_eq!(response.action_results[0].action_kind, "bundle.import");
    assert_eq!(response.action_results[0].status, "completed");
    assert_eq!(
        response.action_results[0].lifecycle_status.as_deref(),
        Some("succeeded")
    );
    assert_eq!(
        response.action_results[0].bundle_id.as_deref(),
        Some("bundle_1234567890")
    );
    assert!(response.action_results[0].import_receipt_path.is_none());
    assert!(response.action_results[0].has_import_receipt);
    assert!(response.action_results[0].can_request_rollback);
    assert_eq!(
        runtime.authorizations.lock().unwrap()[0].last_used_at_ms,
        2_500
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn authorized_local_bridge_mutation_rejects_payload_change_for_same_request_id() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-payload-change-reject");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_000,
            5_000,
        ));
    let first_request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-request-import",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "staged_bundle_id": "bundle_1234567890",
            "expected_bundle_type": "skill",
            "conflict_strategy": "rename"
        }
    })
    .to_string();
    let second_request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-request-import",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "staged_bundle_id": "bundle_other",
            "expected_bundle_type": "workspace",
            "conflict_strategy": "reject"
        }
    })
    .to_string();

    let first_response = handle_local_bridge_request_with_runtime_at(
        &first_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_500,
    )
    .unwrap();
    let second_response = handle_local_bridge_request_with_runtime_at(
        &second_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_700,
    )
    .unwrap();

    assert_eq!(first_response.status, "pending_runtime");
    assert_eq!(second_response.status, "conflict");
    assert_eq!(
        second_response.message,
        "local bridge request_id already belongs to a different payload"
    );
    assert_eq!(second_response.action_results.len(), 1);
    assert_eq!(
        second_response.action_results[0].request_id,
        "bridge-request-import"
    );
    assert_eq!(
        second_response.action_results[0].action_kind,
        "bundle.import"
    );
    assert_eq!(
        second_response.action_results[0].bundle_id.as_deref(),
        Some("bundle_1234567890")
    );
    assert_eq!(
        runtime.pending_actions.lock().unwrap().len(),
        1,
        "the original pending action should stay queued"
    );

    fs::remove_dir_all(dir).unwrap();
}
