//! Local Bridge bundle send preflight, worker and execution tests.

use super::fixtures::*;
use super::*;

#[test]
fn local_bridge_bundle_send_preflight_accepts_valid_trusted_target() {
    let dir = unique_bundle_temp_dir("local-bridge-send-preflight-ready");
    let bundle_root = create_desktop_test_bundle(&dir, "bundle", "bundle_preflight_ready");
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
                bundle_root: bundle_root.display().to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: true,
                requested_at_ms: 1_500,
            },
        ));
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];

    let result = preflight_next_local_bridge_bundle_send_at(&runtime, &trusted, 2_000).unwrap();

    assert_eq!(result.status, "ready");
    assert_eq!(result.request_id.as_deref(), Some("bridge-send-1"));
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_preflight_ready"));
    assert_eq!(result.bundle_type.as_deref(), Some("skill"));
    assert_eq!(result.target_device_id.as_deref(), Some("device-a"));
    assert_eq!(result.claimed_at_ms, Some(2_000));
    assert!(result.message.contains("ready"));
    assert!(runtime.pending_actions.lock().unwrap().is_empty());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_send_preflight_rejects_missing_bundle_root() {
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-missing".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: Some("device-a".to_string()),
                bundle_root: "/tmp/nekodrop-missing-bundle-root".to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: false,
                requested_at_ms: 1_500,
            },
        ));

    let result = preflight_next_local_bridge_bundle_send_at(&runtime, &[], 2_000).unwrap();

    assert_eq!(result.status, "failed_preflight");
    assert_eq!(result.request_id.as_deref(), Some("bridge-send-missing"));
    assert_eq!(result.reason.as_deref(), Some("bundle_root_missing"));
    assert!(result.message.contains("bundle_root"));
    assert!(runtime.pending_actions.lock().unwrap().is_empty());
}

#[test]
fn local_bridge_bundle_send_preflight_rejects_bundle_type_mismatch() {
    let dir = unique_bundle_temp_dir("local-bridge-send-preflight-type-mismatch");
    let bundle_root = create_desktop_test_bundle(&dir, "bundle", "bundle_preflight_type");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-type".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: None,
                bundle_root: bundle_root.display().to_string(),
                bundle_type: BundleType::Workspace,
                require_trusted_device: false,
                requested_at_ms: 1_500,
            },
        ));

    let result = preflight_next_local_bridge_bundle_send_at(&runtime, &[], 2_000).unwrap();

    assert_eq!(result.status, "failed_preflight");
    assert_eq!(result.reason.as_deref(), Some("bundle_type_mismatch"));
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_preflight_type"));
    assert_eq!(result.bundle_type.as_deref(), Some("skill"));
    assert!(runtime.pending_actions.lock().unwrap().is_empty());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_send_preflight_rejects_sensitive_bundles_without_trusted_session_target() {
    let dir = unique_bundle_temp_dir("local-bridge-send-preflight-sensitive-policy");
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];

    for bundle_type in [
        BundleType::Skill,
        BundleType::Session,
        BundleType::Workspace,
        BundleType::AgentProfile,
    ] {
        let label = bundle_type_label(bundle_type);
        let bundle_id = format!("bundle_preflight_sensitive_{label}");
        let bundle_root = create_desktop_test_bundle_with_type(
            &dir,
            format!("bundle_{label}").as_str(),
            &bundle_id,
            bundle_type,
        );
        let runtime = LocalBridgeRuntimeState::default();
        runtime
            .pending_actions
            .lock()
            .unwrap()
            .push(LocalBridgePendingAction::SendBundle(
                LocalBridgePendingSendBundleAction {
                    request_id: format!("bridge-send-sensitive-{label}"),
                    client: LocalBridgeClientIdentity {
                        client_id: "local-agent-app".to_string(),
                        display_name: "Local Agent App".to_string(),
                        app_kind: Some("agent".to_string()),
                    },
                    target_device_id: Some("device-a".to_string()),
                    bundle_root: bundle_root.display().to_string(),
                    bundle_type,
                    require_trusted_device: false,
                    requested_at_ms: 1_500,
                },
            ));

        let result = preflight_next_local_bridge_bundle_send_at(&runtime, &trusted, 2_000).unwrap();

        assert_eq!(result.status, "failed_preflight");
        assert_eq!(
            result.reason.as_deref(),
            Some("sensitive_bundle_requires_trusted_device")
        );
        assert_eq!(result.bundle_id.as_deref(), Some(bundle_id.as_str()));
        assert_eq!(result.bundle_type.as_deref(), Some(label));
        assert!(runtime.pending_actions.lock().unwrap().is_empty());
    }

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_send_preflight_rejects_missing_trusted_target() {
    let dir = unique_bundle_temp_dir("local-bridge-send-preflight-untrusted-target");
    let bundle_root = create_desktop_test_bundle(&dir, "bundle", "bundle_preflight_trusted");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-untrusted".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: Some("device-a".to_string()),
                bundle_root: bundle_root.display().to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: true,
                requested_at_ms: 1_500,
            },
        ));

    let result = preflight_next_local_bridge_bundle_send_at(&runtime, &[], 2_000).unwrap();

    assert_eq!(result.status, "failed_preflight");
    assert_eq!(result.reason.as_deref(), Some("trusted_target_missing"));
    assert_eq!(result.target_device_id.as_deref(), Some("device-a"));
    assert!(runtime.pending_actions.lock().unwrap().is_empty());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_worker_executes_bundle_send_action_and_records_result() {
    let dir = unique_bundle_temp_dir("local-bridge-worker-send");
    let bundle_root = create_desktop_test_bundle(&dir, "bundle", "bundle_worker_send");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-worker".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: Some("device-a".to_string()),
                bundle_root: bundle_root.display().to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: true,
                requested_at_ms: 1_500,
            },
        ));
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];
    let mut sent_bundle_root = None;

    let result = execute_next_local_bridge_bundle_send_with(&runtime, &trusted, 2_000, |action| {
        sent_bundle_root = Some(action.bundle_root.clone());
        Ok(())
    })
    .unwrap()
    .expect("worker should execute queued bundle.send");
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert_eq!(
        sent_bundle_root.as_deref(),
        Some(bundle_root.to_str().unwrap())
    );
    assert_eq!(result.request_id, "bridge-send-worker");
    assert_eq!(result.status, "completed");
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_worker_send"));
    assert!(result.bundle_root.is_none());
    assert!(runtime.pending_actions.lock().unwrap().is_empty());
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].status, "completed");

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_send_preflight_records_result_without_sensitive_path() {
    let dir = unique_bundle_temp_dir("local-bridge-send-preflight-result-history");
    let bundle_root = create_desktop_test_bundle_with_type(
        &dir,
        "bundle",
        "bundle_preflight_result",
        BundleType::ConfigSnapshot,
    );
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-result".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: None,
                bundle_root: bundle_root.display().to_string(),
                bundle_type: BundleType::ConfigSnapshot,
                require_trusted_device: false,
                requested_at_ms: 1_500,
            },
        ));

    let preflight = preflight_next_local_bridge_bundle_send_at(&runtime, &[], 2_000).unwrap();
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert_eq!(preflight.status, "ready");
    assert_eq!(preflight.bundle_type.as_deref(), Some("config_snapshot"));
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-send-result");
    assert_eq!(results[0].action_kind, "bundle.send");
    assert_eq!(results[0].status, "ready");
    assert_eq!(
        results[0].bundle_id.as_deref(),
        Some("bundle_preflight_result")
    );
    assert!(results[0].bundle_root.is_none());
    assert_eq!(results[0].claimed_at_ms, 2_000);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_send_preflight_records_failure_reason() {
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-failed-result".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: Some("device-a".to_string()),
                bundle_root: "/tmp/nekodrop-missing-bundle-result".to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: false,
                requested_at_ms: 1_500,
            },
        ));

    let preflight = preflight_next_local_bridge_bundle_send_at(&runtime, &[], 2_000).unwrap();
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert_eq!(preflight.status, "failed_preflight");
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-send-failed-result");
    assert_eq!(results[0].status, "failed_preflight");
    assert_eq!(results[0].reason.as_deref(), Some("bundle_root_missing"));
    assert!(results[0].message.contains("bundle_root"));
    assert!(results[0].bundle_root.is_none());
}

#[test]
fn local_bridge_bundle_send_execution_records_completed_result_without_sensitive_path() {
    let dir = unique_bundle_temp_dir("local-bridge-send-execution-completed");
    let bundle_root = create_desktop_test_bundle(&dir, "bundle", "bundle_send_execution");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-execute".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: Some("device-a".to_string()),
                bundle_root: bundle_root.display().to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: true,
                requested_at_ms: 1_500,
            },
        ));
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];

    let result = execute_next_local_bridge_bundle_send_with(&runtime, &trusted, 2_000, |action| {
        assert_eq!(action.request_id, "bridge-send-execute");
        assert_eq!(action.bundle_root, bundle_root.display().to_string());
        Ok(())
    })
    .unwrap()
    .expect("pending bundle.send action should be executed");
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert_eq!(result.request_id, "bridge-send-execute");
    assert_eq!(result.action_kind, "bundle.send");
    assert_eq!(result.status, "completed");
    assert_eq!(result.lifecycle_status.as_deref(), Some("succeeded"));
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_send_execution"));
    assert_eq!(result.bundle_type.as_deref(), Some("skill"));
    assert_eq!(result.target_device_id.as_deref(), Some("device-a"));
    assert_eq!(result.requested_at_ms, 1_500);
    assert_eq!(result.claimed_at_ms, 2_000);
    assert!(result.bundle_root.is_none());
    assert!(runtime.pending_actions.lock().unwrap().is_empty());
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-send-execute");
    assert_eq!(results[0].status, "completed");
    assert_eq!(results[0].lifecycle_status.as_deref(), Some("succeeded"));
    assert!(results[0].bundle_root.is_none());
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
fn local_bridge_bundle_send_execution_requires_target_device() {
    let dir = unique_bundle_temp_dir("local-bridge-send-execution-target-required");
    let bundle_root = create_desktop_test_bundle(&dir, "bundle", "bundle_send_no_target");
    let runtime = LocalBridgeRuntimeState::default();
    runtime
        .pending_actions
        .lock()
        .unwrap()
        .push(LocalBridgePendingAction::SendBundle(
            LocalBridgePendingSendBundleAction {
                request_id: "bridge-send-no-target".to_string(),
                client: LocalBridgeClientIdentity {
                    client_id: "local-agent-app".to_string(),
                    display_name: "Local Agent App".to_string(),
                    app_kind: Some("agent".to_string()),
                },
                target_device_id: None,
                bundle_root: bundle_root.display().to_string(),
                bundle_type: BundleType::Skill,
                require_trusted_device: false,
                requested_at_ms: 1_500,
            },
        ));
    let mut called = false;

    let result = execute_next_local_bridge_bundle_send_with(&runtime, &[], 2_000, |_| {
        called = true;
        Ok(())
    })
    .unwrap()
    .expect("pending bundle.send action should be consumed");
    let results = list_local_bridge_pending_action_results_at(&runtime).unwrap();

    assert!(!called);
    assert_eq!(result.status, "failed");
    assert_eq!(result.lifecycle_status.as_deref(), Some("failed"));
    assert_eq!(
        result.reason.as_deref(),
        Some("sensitive_bundle_requires_trusted_device")
    );
    assert_eq!(result.bundle_id.as_deref(), Some("bundle_send_no_target"));
    assert_eq!(result.bundle_type.as_deref(), Some("skill"));
    assert!(result.bundle_root.is_none());
    assert!(runtime.pending_actions.lock().unwrap().is_empty());
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].request_id, "bridge-send-no-target");
    assert_eq!(results[0].status, "failed");
    assert_eq!(results[0].lifecycle_status.as_deref(), Some("failed"));
    assert_eq!(
        results[0].reason.as_deref(),
        Some("sensitive_bundle_requires_trusted_device")
    );
    assert!(results[0].bundle_root.is_none());

    fs::remove_dir_all(dir).unwrap();
}
