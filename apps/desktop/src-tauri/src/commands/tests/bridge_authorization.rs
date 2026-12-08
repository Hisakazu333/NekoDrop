//! Local Bridge authorization gates and pending authorization request tests.

use super::fixtures::*;
use super::*;

#[test]
fn local_bridge_mutating_requests_require_user_confirmation() {
    let dir = unique_bundle_temp_dir("local-bridge-mutating-security");
    let staging_root = dir.join("bundle_staging");
    let request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-request-import",
            "staged_bundle_id": "bundle_1234567890",
            "expected_bundle_type": "skill"
        }
    })
    .to_string();

    let response = handle_local_bridge_request_at(&request, &[], None, &staging_root).unwrap();

    assert_eq!(response.status, "pending_auth");
    assert_eq!(response.security_state, "requires_user_confirmation");
    assert!(response.requires_user_confirmation);
    assert!(response.message.contains("user confirmation"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_bundle_mutations_are_pending_auth() {
    let dir = unique_bundle_temp_dir("local-bridge-pending");
    let staging_root = dir.join("bundle_staging");
    let send_request = serde_json::json!({
        "kind": "bundle.send",
        "payload": {
            "request_id": "bridge-request-send",
            "target_device_id": "device-a",
            "bundle_root": "bundle",
            "bundle_type": "skill",
            "require_trusted_device": true
        }
    })
    .to_string();
    let import_request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-request-import",
            "staged_bundle_id": "bundle_1234567890",
            "expected_bundle_type": "skill"
        }
    })
    .to_string();

    let send_response =
        handle_local_bridge_request_at(&send_request, &[], None, &staging_root).unwrap();
    let import_response =
        handle_local_bridge_request_at(&import_request, &[], None, &staging_root).unwrap();

    assert_eq!(send_response.request_id, "bridge-request-send");
    assert_eq!(send_response.status, "pending_auth");
    assert!(send_response.message.contains("auth"));
    assert_eq!(import_response.request_id, "bridge-request-import");
    assert_eq!(import_response.status, "pending_auth");
    assert!(import_response.message.contains("runtime"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_authorized_client_can_pass_import_gate() {
    let dir = unique_bundle_temp_dir("local-bridge-authorized-import");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let authorizations = vec![local_bridge_authorization(
        "local-agent-app",
        &[LocalBridgePermissionScope::BundleImportRequest],
        1_000,
        2_000,
    )];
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

    let response = handle_local_bridge_request_with_auth_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &authorizations,
        1_500,
    )
    .unwrap();

    assert_eq!(response.status, "pending_runtime");
    assert_eq!(response.security_state, "authorized");
    assert!(!response.requires_user_confirmation);
    assert!(response.message.contains("authorized"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_expired_authorization_requires_confirmation_again() {
    let dir = unique_bundle_temp_dir("local-bridge-expired-auth");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let authorizations = vec![local_bridge_authorization(
        "local-agent-app",
        &[LocalBridgePermissionScope::BundleImportRequest],
        1_000,
        1_100,
    )];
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

    let response = handle_local_bridge_request_with_auth_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &authorizations,
        1_500,
    )
    .unwrap();

    assert_eq!(response.status, "pending_auth");
    assert_eq!(response.security_state, "requires_user_confirmation");

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_authorization_is_bound_to_client_app_kind() {
    let dir = unique_bundle_temp_dir("local-bridge-app-kind-auth");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let authorizations = vec![local_bridge_authorization(
        "local-agent-app",
        &[LocalBridgePermissionScope::BundleImportRequest],
        1_000,
        5_000,
    )];
    let import_request = serde_json::json!({
        "kind": "bundle.import",
        "payload": {
            "request_id": "bridge-request-import",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "automation"
            },
            "staged_bundle_id": "bundle_1234567890",
            "expected_bundle_type": "skill"
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_auth_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &authorizations,
        1_500,
    )
    .unwrap();

    assert_eq!(response.status, "pending_auth");
    assert_eq!(response.security_state, "requires_user_confirmation");

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_authorization_request_waits_for_user_confirmation() {
    let dir = unique_bundle_temp_dir("local-bridge-authorization");
    let staging_root = dir.join("bundle_staging");
    let request = serde_json::json!({
        "kind": "authorization.request",
        "payload": {
            "request_id": "bridge-auth-1",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "requested_scopes": [
                "device.read",
                "bundle.send"
            ],
            "reason": "Send a skill bundle to a trusted desktop device",
            "ttl_seconds": 900
        }
    })
    .to_string();

    let response = handle_local_bridge_request_at(&request, &[], None, &staging_root).unwrap();

    assert_eq!(response.request_id, "bridge-auth-1");
    assert_eq!(response.status, "pending_auth");
    assert_eq!(response.security_state, "requires_user_confirmation");
    assert!(response.requires_user_confirmation);
    assert_eq!(response.client_state, "identified");
    assert_eq!(response.client_id.as_deref(), Some("local-agent-app"));
    assert_eq!(
        response.authorization_scopes,
        vec!["device.read".to_string(), "bundle.send".to_string()]
    );
    assert_eq!(
        response.authorization_reason.as_deref(),
        Some("Send a skill bundle to a trusted desktop device")
    );
    assert_eq!(response.authorization_ttl_seconds, Some(900));
    assert!(response.authorization_code.as_deref().is_some_and(|code| {
        code.len() == 7
            && code.as_bytes()[3] == b'-'
            && code
                .chars()
                .filter(|character| *character != '-')
                .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_lowercase())
    }));
    assert!(response.authorization_expires_at_ms.is_some());
    assert!(response.message.contains("authorization"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_authorization_request_creates_short_code() {
    let request = LocalBridgeAuthorizationRequest {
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
        reason: "Send a skill bundle".to_string(),
        ttl_seconds: Some(900),
    };

    let pending = pending_local_bridge_authorization_from_request(&request, 1_000).unwrap();

    assert_eq!(pending.request_id, "bridge-auth-1");
    assert_eq!(pending.client.client_id, "local-agent-app");
    assert_eq!(pending.requested_scopes, request.requested_scopes);
    assert_eq!(pending.expires_at_ms, 901_000);
    assert_eq!(pending.authorization_code.len(), 7);
    assert_eq!(pending.authorization_code.as_bytes()[3], b'-');
    assert!(pending
        .authorization_code
        .chars()
        .filter(|character| *character != '-')
        .all(|character| character.is_ascii_hexdigit() && !character.is_ascii_lowercase()));
}

#[test]
fn local_bridge_runtime_stores_pending_authorization_request() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-pending-auth");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    let request = serde_json::json!({
        "kind": "authorization.request",
        "payload": {
            "request_id": "bridge-auth-runtime",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "requested_scopes": [
                "bundle.send"
            ],
            "reason": "Send a local bundle",
            "ttl_seconds": 900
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
        1_000,
    )
    .unwrap();

    assert_eq!(response.status, "pending_auth");
    let pending = runtime
        .pending_authorization
        .lock()
        .unwrap()
        .clone()
        .unwrap();
    assert_eq!(pending.request_id, "bridge-auth-runtime");
    assert_eq!(pending.client.client_id, "local-agent-app");
    assert_eq!(
        response.authorization_code.as_deref(),
        Some(pending.authorization_code.as_str())
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn confirmed_runtime_authorization_allows_future_mutating_request() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-confirmed-auth");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let runtime = LocalBridgeRuntimeState::default();
    let auth_request = serde_json::json!({
        "kind": "authorization.request",
        "payload": {
            "request_id": "bridge-auth-runtime",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "requested_scopes": [
                "bundle.import.request"
            ],
            "reason": "Import a staged bundle",
            "ttl_seconds": 900
        }
    })
    .to_string();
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

    let auth_response = handle_local_bridge_request_with_runtime_at(
        &auth_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_000,
    )
    .unwrap();
    let authorization = confirm_local_bridge_runtime_authorization_at(
        &runtime,
        auth_response.authorization_code.as_deref().unwrap(),
        1_500,
    )
    .unwrap();
    let response = handle_local_bridge_request_with_runtime_at(
        &import_request,
        &[],
        None,
        &staging_root,
        &import_root,
        &runtime,
        false,
        1_600,
    )
    .unwrap();

    assert_eq!(authorization.client_id, "local-agent-app");
    assert_eq!(response.status, "pending_runtime");
    assert_eq!(response.security_state, "authorized");
    assert!(!response.requires_user_confirmation);
    assert!(runtime.pending_authorization.lock().unwrap().is_none());
    assert_eq!(runtime.authorizations.lock().unwrap().len(), 1);

    fs::remove_dir_all(dir).unwrap();
}
