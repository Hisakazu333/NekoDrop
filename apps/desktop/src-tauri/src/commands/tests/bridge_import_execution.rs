//! Local Bridge bundle import and rollback execution tests.

use super::fixtures::*;
use super::*;

#[test]
fn local_bridge_bundle_import_execution_imports_staged_bundle_and_records_result() {
    let dir = unique_bundle_temp_dir("local-bridge-import-execution");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    create_desktop_test_bundle(&staging_root, "bundle_1234567890", "bundle_1234567890");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::ImportBundle(
            LocalBridgePendingImportBundleAction {
                request_id: "bridge-import-1".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                staged_bundle_id: "bundle_1234567890".to_string(),
                expected_bundle_type: Some(BundleType::Skill),
                conflict_strategy: "reject".to_string(),
                requested_at_ms: 1_500,
            },
        ));

    let result =
        execute_next_local_bridge_bundle_import_at(&runtime, &staging_root, &import_root, 2_000)
            .unwrap()
            .expect("pending bundle.import action should be executed");
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert_eq!(result.request_id, "bridge-import-1");
    assert_eq!(result.action_kind, "bundle.import");
    assert_eq!(result.status, "completed");
    assert_eq!(result.lifecycle_status.as_deref(), Some("succeeded"));
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_1234567890"));
    assert_eq!(result.bundle_type.as_deref(), Some("skill"));
    assert_eq!(result.requested_at_ms, 1_500);
    assert_eq!(result.claimed_at_ms, 2_000);
    assert!(result.bundle_root.is_none());
    assert!(runtime.pending_actions.lock().unwrap().is_empty());
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-import-1");
    assert_eq!(results[0].status, "completed");
    assert_eq!(results[0].lifecycle_status.as_deref(), Some("succeeded"));
    assert!(results[0].bundle_root.is_none());
    assert!(import_root
        .join("bundle_1234567890")
        .join("content.bin")
        .exists());
    let events = runtime.events.lock().unwrap();
    let statuses: Vec<_> = events
        .iter()
        .filter_map(|event| match event {
            nekolink_protocol::LocalBridgeEvent::ActionUpdated(event) => Some(event.status),
            _ => None,
        })
        .collect();
    assert_eq!(
        statuses,
        vec![
            nekolink_protocol::LocalBridgeActionLifecycleStatus::Running,
            nekolink_protocol::LocalBridgeActionLifecycleStatus::Succeeded,
        ]
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_rollback_execution_removes_imported_files_and_records_result() {
    let dir = unique_bundle_temp_dir("local-bridge-rollback-execution");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    create_desktop_test_bundle(&staging_root, "bundle_1234567890", "bundle_1234567890");
    let imported =
        import_staged_bundle_at(&staging_root, &import_root, "bundle_1234567890").unwrap();
    assert!(
        std::path::Path::new(imported.import_path.as_deref().unwrap())
            .join("content.bin")
            .exists()
    );
    let action = LocalBridgePendingRollbackBundleImportAction {
        request_id: "bridge-rollback-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        bundle_id: "bundle_1234567890".to_string(),
        requested_at_ms: 1_500,
    };
    let result = execute_local_bridge_bundle_rollback_action(action, &import_root, 2_000).unwrap();

    assert_eq!(result.request_id, "bridge-rollback-1");
    assert_eq!(result.action_kind, "bundle.rollback");
    assert_eq!(result.status, "completed");
    assert_eq!(result.lifecycle_status.as_deref(), Some("succeeded"));
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_1234567890"));
    assert_eq!(result.rolled_back_file_count, 2);
    assert!(result.rollback_blocking_reason.is_none());
    assert!(!std::path::Path::new(imported.import_path.as_deref().unwrap()).exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_rollback_execution_records_blocking_reason() {
    let dir = unique_bundle_temp_dir("local-bridge-rollback-blocked");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    create_desktop_test_bundle(&staging_root, "bundle_1234567890", "bundle_1234567890");
    let imported =
        import_staged_bundle_at(&staging_root, &import_root, "bundle_1234567890").unwrap();
    fs::remove_file(
        std::path::Path::new(imported.import_path.as_deref().unwrap()).join("content.bin"),
    )
    .unwrap();
    let action = LocalBridgePendingRollbackBundleImportAction {
        request_id: "bridge-rollback-blocked-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        bundle_id: "bundle_1234567890".to_string(),
        requested_at_ms: 1_500,
    };
    let result = execute_local_bridge_bundle_rollback_action(action, &import_root, 2_000).unwrap();

    assert_eq!(result.request_id, "bridge-rollback-blocked-1");
    assert_eq!(result.action_kind, "bundle.rollback");
    assert_eq!(result.status, "failed");
    assert_eq!(result.lifecycle_status.as_deref(), Some("failed"));
    assert_eq!(result.reason.as_deref(), Some("bundle_rollback_blocked"));
    assert_eq!(
        result.rollback_blocking_reason.as_deref(),
        Some("imported_file_missing")
    );
    assert_eq!(result.rolled_back_file_count, 0);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_import_execution_rejects_expected_type_mismatch() {
    let dir = unique_bundle_temp_dir("local-bridge-import-execution-type-mismatch");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    create_desktop_test_bundle(&staging_root, "bundle_1234567890", "bundle_1234567890");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::ImportBundle(
            LocalBridgePendingImportBundleAction {
                request_id: "bridge-import-type".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                staged_bundle_id: "bundle_1234567890".to_string(),
                expected_bundle_type: Some(BundleType::Workspace),
                conflict_strategy: "reject".to_string(),
                requested_at_ms: 1_500,
            },
        ));

    let result =
        execute_next_local_bridge_bundle_import_at(&runtime, &staging_root, &import_root, 2_000)
            .unwrap()
            .expect("pending bundle.import action should be consumed");
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert_eq!(result.status, "failed");
    assert_eq!(result.reason.as_deref(), Some("bundle_type_mismatch"));
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_1234567890"));
    assert_eq!(result.bundle_type.as_deref(), Some("skill"));
    assert!(runtime.pending_actions.lock().unwrap().is_empty());
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-import-type");
    assert_eq!(results[0].status, "failed");
    assert_eq!(results[0].reason.as_deref(), Some("bundle_type_mismatch"));
    assert!(!import_root.join("bundle_1234567890").exists());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_import_execution_reports_name_conflict() {
    let dir = unique_bundle_temp_dir("local-bridge-import-execution-conflict");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    create_desktop_test_bundle(&staging_root, "bundle_1234567890", "bundle_1234567890");
    fs::create_dir_all(import_root.join("bundle_1234567890")).unwrap();
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::ImportBundle(
            LocalBridgePendingImportBundleAction {
                request_id: "bridge-import-conflict".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                staged_bundle_id: "bundle_1234567890".to_string(),
                expected_bundle_type: Some(BundleType::Skill),
                conflict_strategy: "reject".to_string(),
                requested_at_ms: 1_500,
            },
        ));

    let result =
        execute_next_local_bridge_bundle_import_at(&runtime, &staging_root, &import_root, 2_000)
            .unwrap()
            .expect("pending bundle.import action should be consumed");

    assert_eq!(result.status, "failed");
    assert_eq!(result.reason.as_deref(), Some("bundle_import_conflict"));
    assert_eq!(result.lifecycle_status.as_deref(), Some("conflict"));
    assert!(!import_root.join("bundle_1234567890.importing").exists());
    let events = runtime.events.lock().unwrap();
    let last_status = events.iter().rev().find_map(|event| match event {
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(event) => Some(event.status),
        _ => None,
    });
    assert_eq!(
        last_status,
        Some(nekolink_protocol::LocalBridgeActionLifecycleStatus::Conflict)
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_import_execution_skips_non_import_queue_head() {
    let dir = unique_bundle_temp_dir("local-bridge-import-execution-skip");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-1".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: Some("device-a".to_string()),
                bundle_root: "/tmp/exported/bundle".to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: true,
                requested_at_ms: 1_500,
            },
        ));

    let result =
        execute_next_local_bridge_bundle_import_at(&runtime, &staging_root, &import_root, 2_000)
            .unwrap();
    let actions = list_local_bridge_pending_actions_at(&runtime).unwrap();
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert!(result.is_none());
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].request_id, "bridge-send-1");
    assert!(results.is_empty());

    fs::remove_dir_all(dir).unwrap();
}
