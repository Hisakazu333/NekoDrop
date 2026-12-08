//! Local Bridge action result polling and client/permission scoping tests.

use super::fixtures::*;
use super::*;

#[test]
fn authorized_local_bridge_client_can_poll_action_results() {
    let dir = unique_bundle_temp_dir("local-bridge-action-results-poll");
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
            request_id: "bridge-import-1".to_string(),
            action_kind: "bundle.import".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Agent App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "completed".to_string(),
            lifecycle_status: Some("succeeded".to_string()),
            reason: None,
            message: "local bridge staged bundle was imported".to_string(),
            bundle_id: Some("bundle_1234567890".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: None,
            target_device_id: None,
            require_trusted_device: None,
            conflict_strategy: None,
            skipped_file_count: 0,
            import_receipt_path: Some("/tmp/private/receipt.json".to_string()),
            rollback_file_count: 2,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_500,
            claimed_at_ms: 2_000,
        });
    let request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-1",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &request,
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
    assert_eq!(response.security_state, "authorized");
    assert_eq!(response.events.len(), 0);
    assert!(response.staged_bundles.is_empty());
    assert!(response.transfer_status.is_none());
    assert_eq!(response.action_results.len(), 1);
    assert_eq!(response.action_results[0].request_id, "bridge-import-1");
    assert_eq!(response.action_results[0].action_kind, "bundle.import");
    assert_eq!(response.action_results[0].status, "completed");
    assert_eq!(
        response.action_results[0].bundle_id.as_deref(),
        Some("bundle_1234567890")
    );
    assert!(response.action_results[0].bundle_root.is_none());
    assert!(response.action_results[0].import_receipt_path.is_none());
    assert!(response.action_results[0].has_import_receipt);
    assert_eq!(response.action_results[0].rollback_file_count, 2);
    assert!(response.action_results[0].can_request_rollback);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_action_results_are_scoped_to_client_and_permission() {
    let dir = unique_bundle_temp_dir("local-bridge-action-results-scope");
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
    runtime.pending_action_results.lock().unwrap().extend([
        LocalBridgePendingActionResult {
            request_id: "bridge-import-1".to_string(),
            action_kind: "bundle.import".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Agent App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "completed".to_string(),
            lifecycle_status: Some("succeeded".to_string()),
            reason: None,
            message: "imported".to_string(),
            bundle_id: Some("bundle_1234567890".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: None,
            target_device_id: None,
            require_trusted_device: None,
            conflict_strategy: None,
            skipped_file_count: 0,
            import_receipt_path: None,
            rollback_file_count: 0,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_500,
            claimed_at_ms: 2_000,
        },
        LocalBridgePendingActionResult {
            request_id: "bridge-send-1".to_string(),
            action_kind: "bundle.send".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Agent App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "ready".to_string(),
            lifecycle_status: None,
            reason: None,
            message: "send ready".to_string(),
            bundle_id: Some("bundle_send".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: Some("/tmp/private/bundle".to_string()),
            target_device_id: Some("device-a".to_string()),
            require_trusted_device: Some(true),
            conflict_strategy: None,
            skipped_file_count: 0,
            import_receipt_path: None,
            rollback_file_count: 0,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_600,
            claimed_at_ms: 2_100,
        },
        LocalBridgePendingActionResult {
            request_id: "bridge-import-automation".to_string(),
            action_kind: "bundle.import".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Automation App".to_string(),
            client_app_kind: Some("automation".to_string()),
            status: "completed".to_string(),
            lifecycle_status: Some("succeeded".to_string()),
            reason: None,
            message: "automation imported".to_string(),
            bundle_id: Some("bundle_automation".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: None,
            target_device_id: None,
            require_trusted_device: None,
            conflict_strategy: None,
            skipped_file_count: 0,
            import_receipt_path: None,
            rollback_file_count: 0,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_650,
            claimed_at_ms: 2_150,
        },
        LocalBridgePendingActionResult {
            request_id: "bridge-import-other".to_string(),
            action_kind: "bundle.import".to_string(),
            client_id: "other-app".to_string(),
            client_display_name: "Other App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "completed".to_string(),
            lifecycle_status: Some("succeeded".to_string()),
            reason: None,
            message: "other imported".to_string(),
            bundle_id: Some("bundle_other".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: None,
            target_device_id: None,
            require_trusted_device: None,
            conflict_strategy: None,
            skipped_file_count: 0,
            import_receipt_path: None,
            rollback_file_count: 0,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_700,
            claimed_at_ms: 2_200,
        },
        LocalBridgePendingActionResult {
            request_id: "bridge-rollback-1".to_string(),
            action_kind: "bundle.rollback".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Agent App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "completed".to_string(),
            lifecycle_status: Some("succeeded".to_string()),
            reason: None,
            message: "rollback completed".to_string(),
            bundle_id: Some("bundle_1234567890".to_string()),
            bundle_type: None,
            bundle_root: None,
            target_device_id: None,
            require_trusted_device: None,
            conflict_strategy: None,
            skipped_file_count: 0,
            import_receipt_path: None,
            rollback_file_count: 0,
            rollback_blocking_reason: None,
            rolled_back_file_count: 2,
            requested_at_ms: 1_800,
            claimed_at_ms: 2_300,
        },
    ]);
    let request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-scope",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_claimed_at_ms": 1_999,
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &request,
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
    assert_eq!(response.action_results.len(), 2);
    assert_eq!(response.action_results[0].request_id, "bridge-import-1");
    assert!(response.action_results[0].bundle_root.is_none());
    assert_eq!(response.action_results[1].request_id, "bridge-rollback-1");
    assert_eq!(response.action_results[1].action_kind, "bundle.rollback");
    assert_eq!(response.action_results[1].rolled_back_file_count, 2);

    let exact_request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-exact",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-rollback-1",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();
    let exact_response = handle_local_bridge_request_with_runtime_at(
        &exact_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_500,
    )
    .unwrap();

    assert_eq!(exact_response.status, "ok");
    assert_eq!(exact_response.action_results.len(), 1);
    assert_eq!(
        exact_response.action_results[0].request_id,
        "bridge-rollback-1"
    );
    assert_eq!(
        exact_response.action_results[0].action_kind,
        "bundle.rollback"
    );
    assert_eq!(exact_response.action_results[0].rolled_back_file_count, 2);

    let automation_exact_request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-automation",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-import-automation",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();
    let automation_exact_response = handle_local_bridge_request_with_runtime_at(
        &automation_exact_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_500,
    )
    .unwrap();

    assert_eq!(automation_exact_response.status, "ok");
    assert!(automation_exact_response.action_results.is_empty());

    let send_without_scope_request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-send-without-scope",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-send-1",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();
    let send_without_scope_response = handle_local_bridge_request_with_runtime_at(
        &send_without_scope_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_500,
    )
    .unwrap();

    assert_eq!(send_without_scope_response.status, "ok");
    assert!(send_without_scope_response.action_results.is_empty());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_action_results_updates_only_scope_used_by_returned_results() {
    let dir = unique_bundle_temp_dir("local-bridge-action-results-last-used-scope");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime.authorizations.lock().unwrap().extend([
        local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            5_000,
        ),
        local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_100,
            5_000,
        ),
    ]);
    runtime
        .pending_action_results
        .lock()
        .unwrap()
        .push(LocalBridgePendingActionResult {
            request_id: "bridge-send-completed".to_string(),
            action_kind: "bundle.send".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Agent App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "completed".to_string(),
            lifecycle_status: Some("succeeded".to_string()),
            reason: None,
            message: "send completed".to_string(),
            bundle_id: Some("bundle_1234567890".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: Some("/tmp/private/bundle".to_string()),
            target_device_id: Some("device-a".to_string()),
            require_trusted_device: Some(true),
            conflict_strategy: None,
            skipped_file_count: 0,
            import_receipt_path: None,
            rollback_file_count: 0,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_500,
            claimed_at_ms: 1_900,
        });
    let request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-send",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-send-completed",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_000,
    )
    .unwrap();

    assert_eq!(response.status, "ok");
    assert_eq!(response.action_results.len(), 1);
    let authorizations = runtime.authorizations.lock().unwrap();
    let last_used_for_scope = |scope| {
        authorizations
            .iter()
            .find(|record| record.scopes == vec![scope])
            .map(|record| record.last_used_at_ms)
            .unwrap()
    };
    assert_eq!(
        last_used_for_scope(LocalBridgePermissionScope::BundleSend),
        2_000
    );
    assert_eq!(
        last_used_for_scope(LocalBridgePermissionScope::BundleImportRequest),
        1_100
    );
    drop(authorizations);

    fs::remove_dir_all(dir).unwrap();
}
