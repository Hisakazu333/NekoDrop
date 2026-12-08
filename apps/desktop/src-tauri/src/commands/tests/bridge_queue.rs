//! Local Bridge mutation queueing for send, import and rollback actions.

use super::fixtures::*;
use super::*;

#[test]
fn authorized_local_bridge_bundle_send_is_queued_as_pending_action() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-pending-send-action");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            5_000,
        ));
    let send_request = serde_json::json!({
        "kind": "bundle.send",
        "payload": {
            "request_id": "bridge-request-send",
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

    let response = handle_local_bridge_request_with_runtime_at(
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

    assert_eq!(response.status, "pending_runtime");
    let actions = runtime.pending_actions.lock().unwrap();
    assert_eq!(actions.len(), 1);
    match &actions[0] {
        crate::app_state::LocalBridgePendingAction::SendBundle(action) => {
            assert_eq!(action.request_id, "bridge-request-send");
            assert_eq!(action.client.client_id, "local-agent-app");
            assert_eq!(action.target_device_id.as_deref(), Some("device-a"));
            assert_eq!(action.bundle_root, "bundle");
            assert_eq!(action.bundle_type, BundleType::Skill);
            assert!(action.require_trusted_device);
            assert_eq!(action.requested_at_ms, 1_500);
        }
        other => panic!("expected send bundle action, got {other:?}"),
    }
    drop(actions);
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-request-send");
    assert_eq!(results[0].status, "queued");
    assert_eq!(results[0].lifecycle_status.as_deref(), Some("queued"));
    assert_eq!(results[0].bundle_type.as_deref(), Some("skill"));
    assert_eq!(results[0].target_device_id.as_deref(), Some("device-a"));
    assert!(results[0].bundle_root.is_none());
    let events = runtime.events.lock().unwrap();
    assert_eq!(events.len(), 1);
    match &events[0] {
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(event) => {
            assert_eq!(event.request_id, "bridge-request-send");
            assert_eq!(
                event.status,
                nekolink_protocol::LocalBridgeActionLifecycleStatus::Queued
            );
            assert_eq!(event.bundle_type, Some(BundleType::Skill));
            assert_eq!(event.target_device_id.as_deref(), Some("device-a"));
        }
        other => panic!("expected action.updated event, got {other:?}"),
    }
    assert_eq!(
        runtime.authorizations.lock().unwrap()[0].last_used_at_ms,
        1_500
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unauthorized_local_bridge_request_does_not_update_last_used_at() {
    let dir = unique_bundle_temp_dir("local-bridge-unauthorized-last-used");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            5_000,
        ));
    let send_request = serde_json::json!({
        "kind": "bundle.send",
        "payload": {
            "request_id": "bridge-request-send",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "automation"
            },
            "target_device_id": "device-a",
            "bundle_root": "bundle",
            "bundle_type": "skill",
            "require_trusted_device": true
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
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

    assert_eq!(response.status, "pending_auth");
    assert_eq!(
        runtime.authorizations.lock().unwrap()[0].last_used_at_ms,
        1_000
    );
    assert!(runtime.pending_actions.lock().unwrap().is_empty());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn authorized_local_bridge_bundle_import_is_queued_as_pending_action() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-pending-import-action");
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
            "expected_bundle_type": "skill"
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
        1_500,
    )
    .unwrap();

    assert_eq!(response.status, "pending_runtime");
    let actions = runtime.pending_actions.lock().unwrap();
    assert_eq!(actions.len(), 1);
    match &actions[0] {
        crate::app_state::LocalBridgePendingAction::ImportBundle(action) => {
            assert_eq!(action.request_id, "bridge-request-import");
            assert_eq!(action.client.client_id, "local-agent-app");
            assert_eq!(action.staged_bundle_id, "bundle_1234567890");
            assert_eq!(action.expected_bundle_type, Some(BundleType::Skill));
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
    assert_eq!(results[0].bundle_type.as_deref(), Some("skill"));
    assert!(results[0].import_receipt_path.is_none());
    let events = runtime.events.lock().unwrap();
    assert_eq!(events.len(), 1);
    match &events[0] {
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(event) => {
            assert_eq!(event.request_id, "bridge-request-import");
            assert_eq!(event.bundle_id.as_deref(), Some("bundle_1234567890"));
            assert_eq!(event.bundle_type, Some(BundleType::Skill));
        }
        other => panic!("expected action.updated event, got {other:?}"),
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn authorized_local_bridge_bundle_rollback_is_queued_as_pending_action() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-pending-rollback-action");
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
    let rollback_request = serde_json::json!({
        "kind": "bundle.rollback",
        "payload": {
            "request_id": "bridge-request-rollback",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "bundle_id": "bundle_1234567890"
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &rollback_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_500,
    )
    .unwrap();

    assert_eq!(response.status, "pending_runtime");
    let actions = runtime.pending_actions.lock().unwrap();
    assert_eq!(actions.len(), 1);
    match &actions[0] {
        crate::app_state::LocalBridgePendingAction::RollbackBundleImport(action) => {
            assert_eq!(action.request_id, "bridge-request-rollback");
            assert_eq!(action.client.client_id, "local-agent-app");
            assert_eq!(action.bundle_id, "bundle_1234567890");
            assert_eq!(action.requested_at_ms, 1_500);
        }
        other => panic!("expected rollback bundle action, got {other:?}"),
    }
    drop(actions);
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-request-rollback");
    assert_eq!(results[0].status, "queued");
    assert_eq!(results[0].bundle_id.as_deref(), Some("bundle_1234567890"));
    let events = runtime.events.lock().unwrap();
    assert_eq!(events.len(), 1);
    match &events[0] {
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(event) => {
            assert_eq!(event.request_id, "bridge-request-rollback");
            assert_eq!(event.bundle_id.as_deref(), Some("bundle_1234567890"));
            assert_eq!(event.bundle_type, None);
        }
        other => panic!("expected action.updated event, got {other:?}"),
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn unauthorized_local_bridge_bundle_mutation_is_not_queued() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-no-pending-action");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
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
            "expected_bundle_type": "skill"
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
        1_500,
    )
    .unwrap();

    assert_eq!(response.status, "pending_auth");
    assert!(runtime.pending_actions.lock().unwrap().is_empty());

    fs::remove_dir_all(dir).unwrap();
}
