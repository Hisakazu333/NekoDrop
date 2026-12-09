//! Local Bridge request and event JSON contracts and validation.

use super::*;

#[test]
fn local_bridge_send_bundle_request_uses_stable_json_shape() {
    let request = LocalBridgeRequest::SendBundle(LocalBridgeSendBundleRequest {
        request_id: "bridge-request-1".to_string(),
        client: None,
        target_device_id: Some("device-b".to_string()),
        bundle_root: "bundle".to_string(),
        bundle_type: BundleType::Skill,
        require_trusted_device: true,
    });

    request.validate().unwrap();

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["kind"], "bundle.send");
    assert_eq!(json["payload"]["request_id"], "bridge-request-1");
    assert_eq!(json["payload"]["target_device_id"], "device-b");
    assert_eq!(json["payload"]["bundle_root"], "bundle");
    assert_eq!(json["payload"]["bundle_type"], "skill");
    assert_eq!(json["payload"]["require_trusted_device"], true);
    assert_eq!(
        serde_json::from_value::<LocalBridgeRequest>(json).unwrap(),
        request
    );
}

#[test]
fn local_bridge_request_accepts_optional_client_identity() {
    let request = LocalBridgeRequest::ListDevices(LocalBridgeListDevicesRequest {
        request_id: "bridge-request-1".to_string(),
        client: Some(LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        }),
        trusted_only: true,
    });

    request.validate().unwrap();

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["kind"], "devices.list");
    assert_eq!(json["payload"]["client"]["client_id"], "local-agent-app");
    assert_eq!(json["payload"]["client"]["display_name"], "Local Agent App");
    assert_eq!(json["payload"]["client"]["app_kind"], "agent");
    assert_eq!(
        serde_json::from_value::<LocalBridgeRequest>(json).unwrap(),
        request
    );
}

#[test]
fn local_bridge_request_rejects_unsafe_client_identity() {
    let request = LocalBridgeRequest::ListDevices(LocalBridgeListDevicesRequest {
        request_id: "bridge-request-1".to_string(),
        client: Some(LocalBridgeClientIdentity {
            client_id: "../local-agent".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        }),
        trusted_only: true,
    });

    let error = request.validate().unwrap_err();

    assert!(error.message.contains("client_id"));
}

#[test]
fn local_bridge_authorization_request_uses_stable_json_shape() {
    let request = LocalBridgeRequest::AuthorizationRequest(LocalBridgeAuthorizationRequest {
        request_id: "bridge-auth-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        requested_scopes: vec![
            LocalBridgePermissionScope::DeviceRead,
            LocalBridgePermissionScope::BundleSend,
        ],
        reason: "Send a skill bundle to a trusted desktop device".to_string(),
        ttl_seconds: Some(900),
    });

    request.validate().unwrap();

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["kind"], "authorization.request");
    assert_eq!(json["payload"]["request_id"], "bridge-auth-1");
    assert_eq!(json["payload"]["client"]["client_id"], "local-agent-app");
    assert_eq!(json["payload"]["requested_scopes"][0], "device.read");
    assert_eq!(json["payload"]["requested_scopes"][1], "bundle.send");
    assert_eq!(
        json["payload"]["reason"],
        "Send a skill bundle to a trusted desktop device"
    );
    assert_eq!(json["payload"]["ttl_seconds"], 900);
    assert_eq!(
        serde_json::from_value::<LocalBridgeRequest>(json).unwrap(),
        request
    );
}

#[test]
fn local_bridge_authorization_request_requires_scopes_and_reason() {
    let request = LocalBridgeRequest::AuthorizationRequest(LocalBridgeAuthorizationRequest {
        request_id: "bridge-auth-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        requested_scopes: Vec::new(),
        reason: " ".to_string(),
        ttl_seconds: Some(900),
    });

    let error = request.validate().unwrap_err();

    assert!(error.message.contains("requested_scopes"));
}

#[test]
fn local_bridge_authorization_request_rejects_invalid_ttl() {
    let request = LocalBridgeRequest::AuthorizationRequest(LocalBridgeAuthorizationRequest {
        request_id: "bridge-auth-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        requested_scopes: vec![LocalBridgePermissionScope::BundleRead],
        reason: "Read staged bundle metadata".to_string(),
        ttl_seconds: Some(604_801),
    });

    let error = request.validate().unwrap_err();

    assert!(error.message.contains("ttl_seconds"));
}

#[test]
fn local_bridge_authorization_request_rejects_duplicate_scopes() {
    let request = LocalBridgeRequest::AuthorizationRequest(LocalBridgeAuthorizationRequest {
        request_id: "bridge-auth-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        requested_scopes: vec![
            LocalBridgePermissionScope::BundleRead,
            LocalBridgePermissionScope::BundleRead,
        ],
        reason: "Read staged bundle metadata".to_string(),
        ttl_seconds: Some(900),
    });

    let error = request.validate().unwrap_err();

    assert!(error.message.contains("duplicates"));
}

#[test]
fn local_bridge_bundle_detail_request_uses_stable_json_shape() {
    let request = LocalBridgeRequest::BundleDetail(LocalBridgeBundleDetailRequest {
        request_id: "bridge-request-detail".to_string(),
        client: None,
        staged_bundle_id: "bundle_1234567890".to_string(),
    });

    request.validate().unwrap();

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["kind"], "bundle.detail");
    assert_eq!(json["payload"]["request_id"], "bridge-request-detail");
    assert_eq!(json["payload"]["staged_bundle_id"], "bundle_1234567890");
    assert_eq!(
        serde_json::from_value::<LocalBridgeRequest>(json).unwrap(),
        request
    );
}

#[test]
fn local_bridge_poll_events_request_uses_stable_json_shape() {
    let request = LocalBridgeRequest::PollEvents(LocalBridgePollEventsRequest {
        request_id: "bridge-events-1".to_string(),
        client: Some(LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        }),
        after_event_id: Some("bridge-event-1".to_string()),
        action_request_id: Some("bridge-send-1".to_string()),
        limit: Some(10),
        timeout_ms: Some(30_000),
    });

    request.validate().unwrap();

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["kind"], "events.poll");
    assert_eq!(json["payload"]["request_id"], "bridge-events-1");
    assert_eq!(json["payload"]["after_event_id"], "bridge-event-1");
    assert_eq!(json["payload"]["action_request_id"], "bridge-send-1");
    assert_eq!(json["payload"]["limit"], 10);
    assert_eq!(json["payload"]["timeout_ms"], 30_000);
    assert_eq!(
        serde_json::from_value::<LocalBridgeRequest>(json).unwrap(),
        request
    );
}

#[test]
fn local_bridge_action_results_request_uses_stable_json_shape() {
    let request = LocalBridgeRequest::ActionResults(LocalBridgeActionResultsRequest {
        request_id: "bridge-results-1".to_string(),
        client: Some(LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        }),
        action_request_id: Some("bridge-send-1".to_string()),
        after_claimed_at_ms: Some(1_000),
        limit: Some(10),
    });

    request.validate().unwrap();

    let json = serde_json::to_value(&request).unwrap();
    assert_eq!(json["kind"], "actions.results");
    assert_eq!(json["payload"]["request_id"], "bridge-results-1");
    assert_eq!(json["payload"]["action_request_id"], "bridge-send-1");
    assert_eq!(json["payload"]["after_claimed_at_ms"], 1_000);
    assert_eq!(json["payload"]["limit"], 10);
    assert_eq!(
        serde_json::from_value::<LocalBridgeRequest>(json).unwrap(),
        request
    );
}

#[test]
fn local_bridge_rejects_unsafe_bundle_roots() {
    let request = LocalBridgeRequest::SendBundle(LocalBridgeSendBundleRequest {
        request_id: "bridge-request-1".to_string(),
        client: None,
        target_device_id: None,
        bundle_root: "../bundle".to_string(),
        bundle_type: BundleType::Skill,
        require_trusted_device: true,
    });

    let error = request.validate().unwrap_err();

    assert!(error.message.contains("bundle_root"));
}

#[test]
fn local_bridge_bundle_received_event_uses_stable_json_shape() {
    let event = LocalBridgeEvent::BundleReceived(LocalBridgeBundleReceivedEvent {
        event_id: "bridge-event-1".to_string(),
        transfer_id: "transfer-1".to_string(),
        bundle_id: "bundle_1234567890".to_string(),
        bundle_type: BundleType::Skill,
        display_name: "voice_transcribe".to_string(),
        source_app: "Generic Agent App".to_string(),
        file_count: 2,
        total_bytes: 28,
        import_allowed: true,
    });

    event.validate().unwrap();

    let json = serde_json::to_value(&event).unwrap();
    assert_eq!(json["kind"], "bundle.received");
    assert_eq!(json["payload"]["event_id"], "bridge-event-1");
    assert_eq!(json["payload"]["bundle_type"], "skill");
    assert_eq!(
        serde_json::from_value::<LocalBridgeEvent>(json).unwrap(),
        event
    );
}

#[test]
fn local_bridge_bundle_send_preflight_event_uses_stable_json_shape() {
    let event = LocalBridgeEvent::BundleSendPreflight(LocalBridgeBundleSendPreflightEvent {
        event_id: "bridge-event-send-1".to_string(),
        request_id: "bridge-send-1".to_string(),
        client_id: "local-agent-app".to_string(),
        client_app_kind: Some("agent".to_string()),
        status: LocalBridgeBundleSendPreflightStatus::FailedPreflight,
        reason: Some("bundle_root_missing".to_string()),
        bundle_id: None,
        bundle_type: Some(BundleType::Skill),
        target_device_id: Some("device-a".to_string()),
    });

    event.validate().unwrap();

    let json = serde_json::to_value(&event).unwrap();
    assert_eq!(json["kind"], "bundle.send.preflight");
    assert_eq!(json["payload"]["event_id"], "bridge-event-send-1");
    assert_eq!(json["payload"]["request_id"], "bridge-send-1");
    assert_eq!(json["payload"]["client_id"], "local-agent-app");
    assert_eq!(json["payload"]["client_app_kind"], "agent");
    assert_eq!(json["payload"]["status"], "failed_preflight");
    assert_eq!(json["payload"]["reason"], "bundle_root_missing");
    assert_eq!(json["payload"]["bundle_type"], "skill");
    assert!(json["payload"].get("bundle_root").is_none());
    assert_eq!(
        serde_json::from_value::<LocalBridgeEvent>(json).unwrap(),
        event
    );
}

#[test]
fn local_bridge_action_updated_event_uses_stable_json_shape() {
    let event = LocalBridgeEvent::ActionUpdated(LocalBridgeActionUpdatedEvent {
        event_id: "bridge-action-bridge-send-1-running-2000".to_string(),
        request_id: "bridge-send-1".to_string(),
        action_kind: "bundle.send".to_string(),
        client_id: "local-agent-app".to_string(),
        client_app_kind: Some("agent".to_string()),
        status: LocalBridgeActionLifecycleStatus::Running,
        reason: None,
        message: "local bridge bundle send is running".to_string(),
        bundle_id: Some("bundle_1234567890".to_string()),
        bundle_type: Some(BundleType::Skill),
        target_device_id: Some("device-a".to_string()),
        updated_at_ms: 2_000,
    });

    event.validate().unwrap();

    let json = serde_json::to_value(&event).unwrap();
    assert_eq!(json["kind"], "action.updated");
    assert_eq!(
        json["payload"]["event_id"],
        "bridge-action-bridge-send-1-running-2000"
    );
    assert_eq!(json["payload"]["request_id"], "bridge-send-1");
    assert_eq!(json["payload"]["action_kind"], "bundle.send");
    assert_eq!(json["payload"]["client_id"], "local-agent-app");
    assert_eq!(json["payload"]["client_app_kind"], "agent");
    assert_eq!(json["payload"]["status"], "running");
    assert_eq!(json["payload"]["bundle_type"], "skill");
    assert_eq!(json["payload"]["target_device_id"], "device-a");
    assert_eq!(json["payload"]["updated_at_ms"], 2_000);
    assert!(json["payload"].get("bundle_root").is_none());
    assert_eq!(
        serde_json::from_value::<LocalBridgeEvent>(json).unwrap(),
        event
    );
}
