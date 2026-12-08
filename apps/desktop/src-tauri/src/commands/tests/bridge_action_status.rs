//! Local Bridge exact-lookup queue and lifecycle status tests.

use super::fixtures::*;
use super::*;

#[test]
fn local_bridge_action_results_returns_pending_queue_status_for_exact_lookup() {
    let dir = unique_bundle_temp_dir("local-bridge-action-results-pending-lookup");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime.authorizations.lock().unwrap().extend([
        local_bridge_authorization(
            "local-agent-app",
            &[
                LocalBridgePermissionScope::BundleSend,
                LocalBridgePermissionScope::BundleImportRequest,
            ],
            1_000,
            5_000,
        ),
        local_bridge_authorization(
            "other-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            5_000,
        ),
        local_bridge_authorization(
            "import-only-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_000,
            5_000,
        ),
    ]);
    runtime.pending_actions.lock().unwrap().extend([
        LocalBridgePendingAction::SendBundle(LocalBridgePendingSendBundleAction {
            request_id: "bridge-send-pending".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            target_device_id: Some("device-a".to_string()),
            bundle_root: "/tmp/private/bundle".to_string(),
            bundle_type: BundleType::Skill,
            require_trusted_device: true,
            requested_at_ms: 1_500,
        }),
        LocalBridgePendingAction::SendBundle(LocalBridgePendingSendBundleAction {
            request_id: "bridge-send-import-only".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "import-only-app".to_string(),
                display_name: "Import Only App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            target_device_id: Some("device-b".to_string()),
            bundle_root: "/tmp/private/import-only-bundle".to_string(),
            bundle_type: BundleType::Workspace,
            require_trusted_device: true,
            requested_at_ms: 1_600,
        }),
        LocalBridgePendingAction::ImportBundle(LocalBridgePendingImportBundleAction {
            request_id: "bridge-import-pending".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            staged_bundle_id: "bundle_pending_import".to_string(),
            expected_bundle_type: Some(BundleType::Workspace),
            conflict_strategy: "rename".to_string(),
            requested_at_ms: 1_700,
        }),
        LocalBridgePendingAction::RollbackBundleImport(
            LocalBridgePendingRollbackBundleImportAction {
                request_id: "bridge-rollback-pending".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                bundle_id: "bundle_pending_rollback".to_string(),
                requested_at_ms: 1_800,
            },
        ),
    ]);
    let request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-pending",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-send-pending",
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
    assert_eq!(response.action_results.len(), 1);
    assert_eq!(response.action_results[0].request_id, "bridge-send-pending");
    assert_eq!(response.action_results[0].action_kind, "bundle.send");
    assert_eq!(response.action_results[0].status, "queued");
    assert_eq!(
        response.action_results[0].lifecycle_status.as_deref(),
        Some("queued")
    );
    assert_eq!(
        response.action_results[0].bundle_type.as_deref(),
        Some("skill")
    );
    assert_eq!(
        response.action_results[0].target_device_id.as_deref(),
        Some("device-a")
    );
    assert!(response.action_results[0].bundle_root.is_none());

    let import_request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-import-pending",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-import-pending",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();
    let import_response = handle_local_bridge_request_with_runtime_at(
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
    assert_eq!(import_response.status, "ok");
    assert_eq!(import_response.action_results.len(), 1);
    assert_eq!(
        import_response.action_results[0].request_id,
        "bridge-import-pending"
    );
    assert_eq!(
        import_response.action_results[0].action_kind,
        "bundle.import"
    );
    assert_eq!(import_response.action_results[0].status, "queued");
    assert_eq!(
        import_response.action_results[0].bundle_id.as_deref(),
        Some("bundle_pending_import")
    );
    assert_eq!(
        import_response.action_results[0].bundle_type.as_deref(),
        Some("workspace")
    );
    assert_eq!(
        import_response.action_results[0]
            .conflict_strategy
            .as_deref(),
        Some("rename")
    );
    assert!(import_response.action_results[0]
        .import_receipt_path
        .is_none());

    let rollback_request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-rollback-pending",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-rollback-pending",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();
    let rollback_response = handle_local_bridge_request_with_runtime_at(
        &rollback_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_500,
    )
    .unwrap();
    assert_eq!(rollback_response.status, "ok");
    assert_eq!(rollback_response.action_results.len(), 1);
    assert_eq!(
        rollback_response.action_results[0].request_id,
        "bridge-rollback-pending"
    );
    assert_eq!(
        rollback_response.action_results[0].action_kind,
        "bundle.rollback"
    );
    assert_eq!(rollback_response.action_results[0].status, "queued");
    assert_eq!(
        rollback_response.action_results[0].bundle_id.as_deref(),
        Some("bundle_pending_rollback")
    );

    let other_client_request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-other-client",
            "client": {
                "client_id": "other-app",
                "display_name": "Other App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-send-pending",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();
    let other_client_response = handle_local_bridge_request_with_runtime_at(
        &other_client_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_500,
    )
    .unwrap();
    assert_eq!(other_client_response.status, "ok");
    assert!(other_client_response.action_results.is_empty());

    let wrong_scope_request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-wrong-scope",
            "client": {
                "client_id": "import-only-app",
                "display_name": "Import Only App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-send-import-only",
            "after_claimed_at_ms": null,
            "limit": 10
        }
    })
    .to_string();
    let wrong_scope_response = handle_local_bridge_request_with_runtime_at(
        &wrong_scope_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        2_500,
    )
    .unwrap();
    assert_eq!(wrong_scope_response.status, "ok");
    assert!(wrong_scope_response.action_results.is_empty());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_action_results_returns_running_lifecycle_status_for_exact_lookup() {
    let dir = unique_bundle_temp_dir("local-bridge-action-results-running-lookup");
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
            request_id: "bridge-import-running".to_string(),
            action_kind: "bundle.import".to_string(),
            client_id: "local-agent-app".to_string(),
            client_display_name: "Local Agent App".to_string(),
            client_app_kind: Some("agent".to_string()),
            status: "running".to_string(),
            lifecycle_status: Some("running".to_string()),
            reason: None,
            message: "local bridge bundle import is running".to_string(),
            bundle_id: Some("bundle_1234567890".to_string()),
            bundle_type: Some("skill".to_string()),
            bundle_root: None,
            target_device_id: None,
            require_trusted_device: None,
            conflict_strategy: Some("reject".to_string()),
            skipped_file_count: 0,
            import_receipt_path: None,
            rollback_file_count: 0,
            rollback_blocking_reason: None,
            rolled_back_file_count: 0,
            requested_at_ms: 1_500,
            claimed_at_ms: 2_000,
        });
    let request = serde_json::json!({
        "kind": "actions.results",
        "payload": {
            "request_id": "bridge-results-running",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "action_request_id": "bridge-import-running",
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
    assert_eq!(response.action_results.len(), 1);
    assert_eq!(
        response.action_results[0].request_id,
        "bridge-import-running"
    );
    assert_eq!(response.action_results[0].status, "running");
    assert_eq!(
        response.action_results[0].lifecycle_status.as_deref(),
        Some("running")
    );
    assert!(response.action_results[0].import_receipt_path.is_none());
    assert!(!response.action_results[0].has_import_receipt);

    fs::remove_dir_all(dir).unwrap();
}
