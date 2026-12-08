//! Local Bridge pending action listing, removal and FIFO consumption tests.

use super::*;

#[test]
fn local_bridge_pending_actions_are_listed_as_safe_summaries() {
    let runtime = LocalBridgeRuntimeState::default();
    runtime.pending_actions.lock().unwrap().extend([
        LocalBridgePendingAction::SendBundle(LocalBridgePendingSendBundleAction {
            request_id: "bridge-send-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            target_device_id: Some("device-a".to_string()),
            bundle_root: "/tmp/exported/bundle".to_string(),
            bundle_type: BundleType::Workspace,
            require_trusted_device: true,
            requested_at_ms: 1_500,
        }),
        LocalBridgePendingAction::ImportBundle(LocalBridgePendingImportBundleAction {
            request_id: "bridge-import-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            staged_bundle_id: "bundle_1234567890".to_string(),
            expected_bundle_type: Some(BundleType::Skill),
            conflict_strategy: "reject".to_string(),
            requested_at_ms: 1_600,
        }),
    ]);

    let actions = list_local_bridge_pending_actions_at(&runtime).unwrap();

    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].request_id, "bridge-send-1");
    assert_eq!(actions[0].action_kind, "bundle.send");
    assert_eq!(actions[0].client_display_name, "Local Agent App");
    assert_eq!(actions[0].bundle_type.as_deref(), Some("workspace"));
    assert_eq!(actions[0].target_device_id.as_deref(), Some("device-a"));
    assert!(actions[0].bundle_root.is_none());
    assert_eq!(actions[1].request_id, "bridge-import-1");
    assert_eq!(actions[1].action_kind, "bundle.import");
    assert_eq!(
        actions[1].staged_bundle_id.as_deref(),
        Some("bundle_1234567890")
    );
    assert_eq!(actions[1].expected_bundle_type.as_deref(), Some("skill"));
}

#[test]
fn local_bridge_pending_action_can_be_removed_by_request_id() {
    let runtime = LocalBridgeRuntimeState::default();
    runtime.pending_actions.lock().unwrap().extend([
        LocalBridgePendingAction::SendBundle(LocalBridgePendingSendBundleAction {
            request_id: "bridge-send-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            target_device_id: Some("device-a".to_string()),
            bundle_root: "bundle-a".to_string(),
            bundle_type: BundleType::Workspace,
            require_trusted_device: true,
            requested_at_ms: 1_500,
        }),
        LocalBridgePendingAction::ImportBundle(LocalBridgePendingImportBundleAction {
            request_id: "bridge-import-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            staged_bundle_id: "bundle_1234567890".to_string(),
            expected_bundle_type: Some(BundleType::Skill),
            conflict_strategy: "reject".to_string(),
            requested_at_ms: 1_600,
        }),
    ]);

    let removed = remove_local_bridge_pending_action_at(&runtime, "bridge-send-1").unwrap();
    let missing = remove_local_bridge_pending_action_at(&runtime, "bridge-missing").unwrap();
    let actions = list_local_bridge_pending_actions_at(&runtime).unwrap();

    assert!(removed);
    assert!(!missing);
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].request_id, "bridge-import-1");
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-send-1");
    assert_eq!(results[0].status, "cancelled");
    assert_eq!(results[0].lifecycle_status.as_deref(), Some("cancelled"));
    assert!(results[0].bundle_root.is_none());
    let events = runtime.events.lock().unwrap();
    assert_eq!(events.len(), 1);
    match &events[0] {
        nekolink_protocol::LocalBridgeEvent::ActionUpdated(event) => {
            assert_eq!(event.request_id, "bridge-send-1");
            assert_eq!(
                event.status,
                nekolink_protocol::LocalBridgeActionLifecycleStatus::Cancelled
            );
        }
        other => panic!("expected action.updated event, got {other:?}"),
    }
}

#[test]
fn local_bridge_pending_action_can_be_taken_by_request_id() {
    let runtime = LocalBridgeRuntimeState::default();
    runtime.pending_actions.lock().unwrap().extend([
        LocalBridgePendingAction::SendBundle(LocalBridgePendingSendBundleAction {
            request_id: "bridge-send-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            target_device_id: Some("device-a".to_string()),
            bundle_root: "bundle-a".to_string(),
            bundle_type: BundleType::Workspace,
            require_trusted_device: true,
            requested_at_ms: 1_500,
        }),
        LocalBridgePendingAction::ImportBundle(LocalBridgePendingImportBundleAction {
            request_id: "bridge-import-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            staged_bundle_id: "bundle_1234567890".to_string(),
            expected_bundle_type: Some(BundleType::Skill),
            conflict_strategy: "reject".to_string(),
            requested_at_ms: 1_600,
        }),
    ]);

    let taken =
        take_local_bridge_pending_action_by_request_id(&runtime, "bridge-import-1").unwrap();
    let missing =
        take_local_bridge_pending_action_by_request_id(&runtime, "bridge-missing").unwrap();
    let actions = list_local_bridge_pending_actions_at(&runtime).unwrap();

    assert!(matches!(
        taken,
        Some(LocalBridgePendingAction::ImportBundle(ref action)) if action.request_id == "bridge-import-1"
    ));
    assert!(missing.is_none());
    // Taking by id must not disturb the queue order of remaining actions.
    assert_eq!(actions.len(), 1);
    assert_eq!(actions[0].request_id, "bridge-send-1");
}

#[test]
fn local_bridge_pending_action_consumer_takes_next_action_fifo() {
    let runtime = LocalBridgeRuntimeState::default();
    runtime.pending_actions.lock().unwrap().extend([
        LocalBridgePendingAction::SendBundle(LocalBridgePendingSendBundleAction {
            request_id: "bridge-send-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            target_device_id: Some("device-a".to_string()),
            bundle_root: "/tmp/exported/bundle-a".to_string(),
            bundle_type: BundleType::Workspace,
            require_trusted_device: true,
            requested_at_ms: 1_500,
        }),
        LocalBridgePendingAction::ImportBundle(LocalBridgePendingImportBundleAction {
            request_id: "bridge-import-1".to_string(),
            client: LocalBridgeClientIdentity {
                client_id: "local-agent-app".to_string(),
                display_name: "Local Agent App".to_string(),
                app_kind: Some("agent".to_string()),
            },
            staged_bundle_id: "bundle_1234567890".to_string(),
            expected_bundle_type: Some(BundleType::Skill),
            conflict_strategy: "reject".to_string(),
            requested_at_ms: 1_600,
        }),
    ]);

    let claimed = take_next_local_bridge_pending_action_at(&runtime)
        .unwrap()
        .expect("first action should be claimed");
    let remaining = list_local_bridge_pending_actions_at(&runtime).unwrap();

    assert_eq!(claimed.request_id, "bridge-send-1");
    assert_eq!(claimed.action_kind, "bundle.send");
    assert_eq!(
        claimed.bundle_root.as_deref(),
        Some("/tmp/exported/bundle-a")
    );
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].request_id, "bridge-import-1");
}

#[test]
fn local_bridge_pending_action_consumer_returns_none_for_empty_queue() {
    let runtime = LocalBridgeRuntimeState::default();

    let claimed = take_next_local_bridge_pending_action_at(&runtime).unwrap();

    assert!(claimed.is_none());
}
