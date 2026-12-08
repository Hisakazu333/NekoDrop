//! Local Bridge event poll authorization, scope and request-id filtering tests.

use super::fixtures::*;
use super::*;

#[test]
fn authorized_local_bridge_client_can_poll_bundle_send_preflight_events() {
    let runtime = LocalBridgeRuntimeState::default();
    let dir = unique_bundle_temp_dir("local-bridge-send-preflight-event");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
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
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-event".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: Some("device-a".to_string()),
                bundle_root: "/tmp/nekodrop-missing-bundle-event".to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: false,
                requested_at_ms: 1_500,
            },
        ));
    preflight_next_local_bridge_bundle_send_at(&runtime, &[], 2_000).unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-send",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &poll_request,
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
    assert_eq!(response.events.len(), 1);
    assert_eq!(
        response.events[0]["kind"].as_str(),
        Some("bundle.send.preflight")
    );
    assert_eq!(
        response.events[0]["payload"]["request_id"].as_str(),
        Some("bridge-send-event")
    );
    assert_eq!(
        response.events[0]["payload"]["status"].as_str(),
        Some("failed_preflight")
    );
    assert!(response.events[0]["payload"].get("bundle_root").is_none());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn authorized_local_bridge_client_can_poll_action_updated_events_by_scope() {
    let dir = unique_bundle_temp_dir("local-bridge-action-updated-poll");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime.authorizations.lock().unwrap().extend([
        local_bridge_authorization(
            "sender-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            5_000,
        ),
        local_bridge_authorization(
            "importer-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_000,
            5_000,
        ),
    ]);
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(
            nekolink_protocol::LocalBridgeActionUpdatedEvent {
                event_id: "bridge-action-send-running".to_string(),
                request_id: "bridge-send-1".to_string(),
                action_kind: "bundle.send".to_string(),
                client_id: "sender-app".to_string(),
                client_app_kind: Some("agent".to_string()),
                status: nekolink_protocol::LocalBridgeActionLifecycleStatus::Running,
                reason: None,
                message: "send running".to_string(),
                bundle_id: Some("bundle_send".to_string()),
                bundle_type: Some(BundleType::Skill),
                target_device_id: Some("device-a".to_string()),
                updated_at_ms: 2_000,
            },
        ),
    )
    .unwrap();
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(
            nekolink_protocol::LocalBridgeActionUpdatedEvent {
                event_id: "bridge-action-import-running".to_string(),
                request_id: "bridge-import-1".to_string(),
                action_kind: "bundle.import".to_string(),
                client_id: "importer-app".to_string(),
                client_app_kind: Some("agent".to_string()),
                status: nekolink_protocol::LocalBridgeActionLifecycleStatus::Running,
                reason: None,
                message: "import running".to_string(),
                bundle_id: Some("bundle_1234567890".to_string()),
                bundle_type: Some(BundleType::Skill),
                target_device_id: None,
                updated_at_ms: 2_100,
            },
        ),
    )
    .unwrap();
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(
            nekolink_protocol::LocalBridgeActionUpdatedEvent {
                event_id: "bridge-action-send-automation-running".to_string(),
                request_id: "bridge-send-automation".to_string(),
                action_kind: "bundle.send".to_string(),
                client_id: "sender-app".to_string(),
                client_app_kind: Some("automation".to_string()),
                status: nekolink_protocol::LocalBridgeActionLifecycleStatus::Running,
                reason: None,
                message: "automation send running".to_string(),
                bundle_id: Some("bundle_automation".to_string()),
                bundle_type: Some(BundleType::Skill),
                target_device_id: Some("device-a".to_string()),
                updated_at_ms: 2_200,
            },
        ),
    )
    .unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-action",
            "client": {
                "client_id": "sender-app",
                "display_name": "Sender App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &poll_request,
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
    assert_eq!(response.events.len(), 1);
    assert_eq!(response.events[0]["kind"].as_str(), Some("action.updated"));
    assert_eq!(
        response.events[0]["payload"]["request_id"].as_str(),
        Some("bridge-send-1")
    );
    assert_eq!(
        response.events[0]["payload"]["status"].as_str(),
        Some("running")
    );
    assert!(response.events[0]["payload"].get("bundle_root").is_none());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_can_filter_action_updates_by_request_id() {
    let dir = unique_bundle_temp_dir("local-bridge-action-event-filter");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "sender-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            5_000,
        ));
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(
            nekolink_protocol::LocalBridgeActionUpdatedEvent {
                event_id: "bridge-action-send-a-running".to_string(),
                request_id: "bridge-send-a".to_string(),
                action_kind: "bundle.send".to_string(),
                client_id: "sender-app".to_string(),
                client_app_kind: Some("agent".to_string()),
                status: nekolink_protocol::LocalBridgeActionLifecycleStatus::Running,
                reason: None,
                message: "send a running".to_string(),
                bundle_id: Some("bundle_a".to_string()),
                bundle_type: Some(BundleType::Skill),
                target_device_id: Some("device-a".to_string()),
                updated_at_ms: 2_000,
            },
        ),
    )
    .unwrap();
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::TransferUpdated(
            nekolink_protocol::LocalBridgeTransferUpdatedEvent {
                event_id: "bridge-transfer-noise".to_string(),
                transfer_id: "transfer-1".to_string(),
                phase: nekolink_protocol::LocalBridgeTransferPhase::Sending,
                bytes_transferred: 10,
                total_bytes: 100,
            },
        ),
    )
    .unwrap();
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(
            nekolink_protocol::LocalBridgeActionUpdatedEvent {
                event_id: "bridge-action-send-b-running".to_string(),
                request_id: "bridge-send-b".to_string(),
                action_kind: "bundle.send".to_string(),
                client_id: "sender-app".to_string(),
                client_app_kind: Some("agent".to_string()),
                status: nekolink_protocol::LocalBridgeActionLifecycleStatus::Running,
                reason: None,
                message: "send b running".to_string(),
                bundle_id: Some("bundle_b".to_string()),
                bundle_type: Some(BundleType::Skill),
                target_device_id: Some("device-b".to_string()),
                updated_at_ms: 2_100,
            },
        ),
    )
    .unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-filter-action",
            "client": {
                "client_id": "sender-app",
                "display_name": "Sender App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "action_request_id": "bridge-send-b",
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &poll_request,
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
    assert_eq!(response.events.len(), 1);
    assert_eq!(response.events[0]["kind"].as_str(), Some("action.updated"));
    assert_eq!(
        response.events[0]["payload"]["request_id"].as_str(),
        Some("bridge-send-b")
    );
    assert_eq!(
        response.events_last_id.as_deref(),
        Some("bridge-action-send-b-running")
    );
    assert_eq!(response.events_cursor_state, "ok");
    assert_eq!(
        response.events_visible_first_id.as_deref(),
        Some("bridge-action-send-b-running")
    );
    assert_eq!(
        response.events_visible_last_id.as_deref(),
        Some("bridge-action-send-b-running")
    );
    assert_eq!(response.events_visible_count, 1);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_updates_only_scopes_used_by_returned_events() {
    let dir = unique_bundle_temp_dir("local-bridge-events-last-used-scope");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime.authorizations.lock().unwrap().extend([
        local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        ),
        local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleRead],
            1_100,
            5_000,
        ),
        local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_200,
            5_000,
        ),
        local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            1_300,
            5_000,
        ),
    ]);
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::TransferUpdated(
            nekolink_protocol::LocalBridgeTransferUpdatedEvent {
                event_id: "bridge-event-transfer".to_string(),
                transfer_id: "transfer-1".to_string(),
                phase: nekolink_protocol::LocalBridgeTransferPhase::Sending,
                bytes_transferred: 10,
                total_bytes: 100,
            },
        ),
    )
    .unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-last-used",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &poll_request,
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
    assert_eq!(response.events.len(), 1);
    let authorizations = runtime.authorizations.lock().unwrap();
    let last_used_for_scope = |scope| {
        authorizations
            .iter()
            .find(|record| record.scopes == vec![scope])
            .map(|record| record.last_used_at_ms)
            .unwrap()
    };
    assert_eq!(
        last_used_for_scope(LocalBridgePermissionScope::TransferStatusRead),
        2_000
    );
    assert_eq!(
        last_used_for_scope(LocalBridgePermissionScope::BundleRead),
        1_100
    );
    assert_eq!(
        last_used_for_scope(LocalBridgePermissionScope::BundleSend),
        1_200
    );
    assert_eq!(
        last_used_for_scope(LocalBridgePermissionScope::BundleImportRequest),
        1_300
    );
    drop(authorizations);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_requires_authorized_client_scope() {
    let dir = unique_bundle_temp_dir("local-bridge-events-auth");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::BundleReceived(
            nekolink_protocol::LocalBridgeBundleReceivedEvent {
                event_id: "bridge-event-1".to_string(),
                transfer_id: "transfer-1".to_string(),
                bundle_id: "bundle_1234567890".to_string(),
                bundle_type: BundleType::Skill,
                display_name: "voice_transcribe".to_string(),
                source_app: "Generic Agent App".to_string(),
                file_count: 2,
                total_bytes: 28,
                import_allowed: true,
            },
        ),
    )
    .unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-auth",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "limit": 10
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_runtime_at(
        &poll_request,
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
    assert_eq!(response.security_state, "requires_user_confirmation");
    assert!(response.events.is_empty());

    fs::remove_dir_all(dir).unwrap();
}
