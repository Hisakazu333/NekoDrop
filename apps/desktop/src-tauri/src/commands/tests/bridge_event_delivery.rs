//! Local Bridge runtime events, long-poll waiting and event producer tests.

use super::fixtures::*;
use super::*;

#[test]
fn authorized_local_bridge_client_can_poll_runtime_events() {
    let dir = unique_bundle_temp_dir("local-bridge-events-poll");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .authorizations
        .lock()
        .unwrap()
        .push(local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::BundleRead],
            1_000,
            5_000,
        ));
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
            "request_id": "bridge-events-1",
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
    assert_eq!(response.security_state, "authorized");
    assert_eq!(response.events.len(), 1);
    assert_eq!(
        response.events[0]["payload"]["event_id"].as_str(),
        Some("bridge-event-1")
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_can_wait_for_new_events() {
    let dir = unique_bundle_temp_dir("local-bridge-events-long-poll");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = Arc::new(LocalBridgeRuntimeState::default());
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
    let producer_runtime = runtime.clone();
    let producer = thread::spawn(move || {
        thread::sleep(Duration::from_millis(20));
        push_local_bridge_runtime_event(
            &producer_runtime,
            nekolink_protocol::LocalBridgeEvent::TransferUpdated(
                nekolink_protocol::LocalBridgeTransferUpdatedEvent {
                    event_id: "bridge-event-waited".to_string(),
                    transfer_id: "transfer-1".to_string(),
                    phase: nekolink_protocol::LocalBridgeTransferPhase::Sending,
                    bytes_transferred: 10,
                    total_bytes: 100,
                },
            ),
        )
        .unwrap();
    });
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-wait",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "limit": 10,
            "timeout_ms": 500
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
        true,
        1_500,
    )
    .unwrap();
    producer.join().unwrap();

    assert_eq!(response.status, "ok");
    assert_eq!(response.events.len(), 1);
    assert_eq!(
        response.events[0]["payload"]["event_id"].as_str(),
        Some("bridge-event-waited")
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_event_poll_timeout_does_not_delay_pending_auth() {
    let dir = unique_bundle_temp_dir("local-bridge-events-pending-auth-no-wait");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-auth-timeout",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "after_event_id": null,
            "limit": 10,
            "timeout_ms": 500
        }
    })
    .to_string();
    let started = Instant::now();

    let response = handle_local_bridge_request_with_runtime_at(
        &poll_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        true,
        1_500,
    )
    .unwrap();

    assert_eq!(response.status, "pending_auth");
    assert!(started.elapsed() < Duration::from_millis(100));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_transfer_status_producer_pushes_transfer_updated_event() {
    let runtime = LocalBridgeRuntimeState::default();
    let status = TransferStatusState {
        direction: "send".to_string(),
        phase: "completed".to_string(),
        root_name: Some("drop".to_string()),
        file_count: 2,
        file_index: 2,
        current_file: None,
        bytes_transferred: 200,
        total_bytes: 200,
        message: "发送完成".to_string(),
        updated_at_ms: 42,
    };

    push_local_bridge_transfer_status_event(&runtime, "transfer-1", &status).unwrap();

    let events = runtime.events.lock().unwrap();
    assert_eq!(events.len(), 1);
    match &events[0] {
        nekolink_protocol::LocalBridgeEvent::TransferUpdated(event) => {
            assert!(event
                .event_id
                .starts_with("transfer:transfer-1:completed:42-"));
            assert_eq!(event.transfer_id, "transfer-1");
            assert_eq!(
                event.phase,
                nekolink_protocol::LocalBridgeTransferPhase::Completed
            );
            assert_eq!(event.bytes_transferred, 200);
            assert_eq!(event.total_bytes, 200);
        }
        other => panic!("expected transfer.updated, got {other:?}"),
    }
}

#[test]
fn local_bridge_bundle_report_producer_pushes_bundle_received_event() {
    let runtime = LocalBridgeRuntimeState::default();
    let bundle = ReceivedBundleReport {
        bundle_id: "bundle_1234567890".to_string(),
        bundle_type: BundleType::Skill,
        display_name: "voice_transcribe".to_string(),
        source_app: "Generic Agent App".to_string(),
        file_count: 2,
        total_bytes: 28,
        staging_path: std::path::PathBuf::from("/tmp/staged/bundle_1234567890"),
        import_allowed: true,
    };

    push_local_bridge_bundle_received_event(&runtime, "transfer-1", &bundle).unwrap();

    let events = runtime.events.lock().unwrap();
    assert_eq!(events.len(), 1);
    match &events[0] {
        nekolink_protocol::LocalBridgeEvent::BundleReceived(event) => {
            assert_eq!(event.event_id, "bundle:transfer-1:bundle_1234567890");
            assert_eq!(event.transfer_id, "transfer-1");
            assert_eq!(event.bundle_id, "bundle_1234567890");
            assert_eq!(event.bundle_type, BundleType::Skill);
            assert!(event.import_allowed);
        }
        other => panic!("expected bundle.received, got {other:?}"),
    }
}

#[test]
fn local_bridge_event_poll_reads_events_from_producers() {
    let dir = unique_bundle_temp_dir("local-bridge-produced-events-poll");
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
                LocalBridgePermissionScope::BundleRead,
                LocalBridgePermissionScope::TransferStatusRead,
            ],
            1_000,
            5_000,
        ));
    let status = TransferStatusState {
        direction: "receive".to_string(),
        phase: "completed".to_string(),
        root_name: Some("drop".to_string()),
        file_count: 2,
        file_index: 2,
        current_file: None,
        bytes_transferred: 28,
        total_bytes: 28,
        message: "接收完成".to_string(),
        updated_at_ms: 42,
    };
    let bundle = ReceivedBundleReport {
        bundle_id: "bundle_1234567890".to_string(),
        bundle_type: BundleType::Skill,
        display_name: "voice_transcribe".to_string(),
        source_app: "Generic Agent App".to_string(),
        file_count: 2,
        total_bytes: 28,
        staging_path: std::path::PathBuf::from("/tmp/staged/bundle_1234567890"),
        import_allowed: true,
    };
    push_local_bridge_transfer_status_event(&runtime, "transfer-1", &status).unwrap();
    push_local_bridge_bundle_received_event(&runtime, "transfer-1", &bundle).unwrap();
    let poll_request = serde_json::json!({
        "kind": "events.poll",
        "payload": {
            "request_id": "bridge-events-produced",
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
    assert_eq!(response.events.len(), 2);
    assert_eq!(response.events[0]["kind"], "transfer.updated");
    assert_eq!(response.events[1]["kind"], "bundle.received");

    fs::remove_dir_all(dir).unwrap();
}
