//! Local Bridge event poll cursor and paging tests.

use super::fixtures::*;
use super::*;

#[test]
fn local_bridge_event_poll_treats_hidden_cursor_as_missing() {
    let dir = unique_bundle_temp_dir("local-bridge-hidden-event-cursor");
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
                event_id: "bridge-action-import-hidden".to_string(),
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
                updated_at_ms: 2_000,
            },
        ),
    )
    .unwrap();
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(
            nekolink_protocol::LocalBridgeActionUpdatedEvent {
                event_id: "bridge-action-send-visible".to_string(),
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
                updated_at_ms: 2_100,
            },
        ),
    )
    .unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-hidden-cursor",
            "client": {
                "client_id": "sender-app",
                "display_name": "Sender App",
                "app_kind": "agent"
            },
            "after_event_id": "bridge-action-import-hidden",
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
    assert!(response.events.is_empty());
    assert_eq!(response.events_cursor_state, "missing");
    assert_eq!(response.events_last_id, None);
    assert_eq!(response.events_next_after_id, None);
    assert!(!response.events_has_more);
    assert_eq!(
        response.events_visible_first_id.as_deref(),
        Some("bridge-action-send-visible")
    );
    assert_eq!(
        response.events_visible_last_id.as_deref(),
        Some("bridge-action-send-visible")
    );
    assert_eq!(response.events_visible_count, 1);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_returns_only_events_after_cursor() {
    let dir = unique_bundle_temp_dir("local-bridge-events-after");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        ));
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::TransferUpdated(
            nekolink_protocol::LocalBridgeTransferUpdatedEvent {
                event_id: "bridge-event-1".to_string(),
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
        nekolink_protocol::LocalBridgeEvent::TransferUpdated(
            nekolink_protocol::LocalBridgeTransferUpdatedEvent {
                event_id: "bridge-event-2".to_string(),
                transfer_id: "transfer-1".to_string(),
                phase: nekolink_protocol::LocalBridgeTransferPhase::Completed,
                bytes_transferred: 100,
                total_bytes: 100,
            },
        ),
    )
    .unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-2",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": "bridge-event-1",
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

    assert_eq!(response.events.len(), 1);
    assert_eq!(
        response.events[0]["payload"]["event_id"].as_str(),
        Some("bridge-event-2")
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_returns_cursor_metadata_for_paging() {
    let dir = unique_bundle_temp_dir("local-bridge-events-cursor-page");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        ));
    for (event_id, bytes_transferred) in [
        ("bridge-event-1", 10_u64),
        ("bridge-event-2", 20_u64),
        ("bridge-event-3", 30_u64),
    ] {
        push_local_bridge_runtime_event(
            &runtime,
            nekolink_protocol::LocalBridgeEvent::TransferUpdated(
                nekolink_protocol::LocalBridgeTransferUpdatedEvent {
                    event_id: event_id.to_string(),
                    transfer_id: "transfer-1".to_string(),
                    phase: nekolink_protocol::LocalBridgeTransferPhase::Sending,
                    bytes_transferred,
                    total_bytes: 100,
                },
            ),
        )
        .unwrap();
    }
    let first_page_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-page-1",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "limit": 1
        }
    })
    .to_string();

    let first_page = handle_local_bridge_request_with_runtime_at(
        &first_page_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_500,
    )
    .unwrap();
    let second_page_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-page-2",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": first_page.events_next_after_id,
            "limit": 2
        }
    })
    .to_string();
    let second_page = handle_local_bridge_request_with_runtime_at(
        &second_page_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_600,
    )
    .unwrap();

    assert_eq!(first_page.events.len(), 1);
    assert_eq!(first_page.events_last_id.as_deref(), Some("bridge-event-1"));
    assert_eq!(
        first_page.events_next_after_id.as_deref(),
        Some("bridge-event-1")
    );
    assert!(first_page.events_has_more);
    assert_eq!(first_page.events_cursor_state, "ok");
    assert_eq!(
        first_page.events_visible_first_id.as_deref(),
        Some("bridge-event-1")
    );
    assert_eq!(
        first_page.events_visible_last_id.as_deref(),
        Some("bridge-event-3")
    );
    assert_eq!(first_page.events_visible_count, 3);
    assert_eq!(second_page.events.len(), 2);
    assert_eq!(
        second_page.events[0]["payload"]["event_id"].as_str(),
        Some("bridge-event-2")
    );
    assert_eq!(
        second_page.events_last_id.as_deref(),
        Some("bridge-event-3")
    );
    assert!(!second_page.events_has_more);
    assert_eq!(second_page.events_cursor_state, "ok");
    assert_eq!(
        second_page.events_visible_first_id.as_deref(),
        Some("bridge-event-1")
    );
    assert_eq!(
        second_page.events_visible_last_id.as_deref(),
        Some("bridge-event-3")
    );
    assert_eq!(second_page.events_visible_count, 3);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_reports_missing_cursor() {
    let dir = unique_bundle_temp_dir("local-bridge-events-missing-cursor");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        ));
    push_local_bridge_runtime_event(
        &runtime,
        nekolink_protocol::LocalBridgeEvent::TransferUpdated(
            nekolink_protocol::LocalBridgeTransferUpdatedEvent {
                event_id: "bridge-event-current".to_string(),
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
            "request_id": "bridge-events-missing-cursor",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": "bridge-event-pruned",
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

    assert_eq!(response.status, "ok");
    assert_eq!(response.events.len(), 0);
    assert_eq!(response.events_cursor_state, "missing");
    assert_eq!(response.events_last_id, None);
    assert_eq!(response.events_next_after_id, None);
    assert!(!response.events_has_more);
    assert_eq!(
        response.events_visible_first_id.as_deref(),
        Some("bridge-event-current")
    );
    assert_eq!(
        response.events_visible_last_id.as_deref(),
        Some("bridge-event-current")
    );
    assert_eq!(response.events_visible_count, 1);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_reports_empty_cursor_state() {
    let dir = unique_bundle_temp_dir("local-bridge-events-empty-cursor");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        ));
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-empty-cursor",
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

    assert_eq!(response.status, "ok");
    assert_eq!(response.events.len(), 0);
    assert_eq!(response.events_cursor_state, "empty");

    fs::remove_dir_all(dir).unwrap();
}
