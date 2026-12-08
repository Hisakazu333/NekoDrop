//! Local Bridge read-only requests: device listing, scope checks and client echo tests.

use super::fixtures::*;
use super::*;

#[test]
fn local_bridge_devices_list_returns_trusted_devices_without_bundle_scope() {
    let dir = unique_bundle_temp_dir("local-bridge-devices");
    let staging_root = dir.join("bundle_staging");
    let bundle_root = create_desktop_test_bundle(&dir, "source", "bundle_1234567890");
    nekodrop_storage::stage_bundle_directory(&bundle_root, &staging_root).unwrap();
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];
    let request = serde_json::json!({
        "kind": "devices.list",
        "payload": {
            "request_id": "bridge-request-1",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "trusted_only": true
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_auth_at(
        &request,
        &trusted,
        None,
        &staging_root,
        &dir.join("bundle_imports"),
        &[local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::DeviceRead],
            1_000,
            5_000,
        )],
        2_000,
    )
    .unwrap();

    assert_eq!(response.request_id, "bridge-request-1");
    assert_eq!(response.status, "ok");
    assert_eq!(response.devices.len(), 1);
    assert_eq!(response.devices[0].device_id, "device-a");
    assert!(response.staged_bundles.is_empty());
    assert!(response.transfer_status.is_none());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_devices_list_includes_staged_bundles_with_bundle_scope() {
    let dir = unique_bundle_temp_dir("local-bridge-devices-with-bundle-scope");
    let staging_root = dir.join("bundle_staging");
    let bundle_root = create_desktop_test_bundle(&dir, "source", "bundle_1234567890");
    nekodrop_storage::stage_bundle_directory(&bundle_root, &staging_root).unwrap();
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];
    let request = serde_json::json!({
        "kind": "devices.list",
        "payload": {
            "request_id": "bridge-request-1",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "trusted_only": true
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_auth_at(
        &request,
        &trusted,
        None,
        &staging_root,
        &dir.join("bundle_imports"),
        &[local_bridge_authorization(
            "local-agent-app",
            &[
                LocalBridgePermissionScope::DeviceRead,
                LocalBridgePermissionScope::BundleRead,
            ],
            1_000,
            5_000,
        )],
        2_000,
    )
    .unwrap();

    assert_eq!(response.request_id, "bridge-request-1");
    assert_eq!(response.status, "ok");
    assert_eq!(response.devices.len(), 1);
    assert_eq!(response.devices[0].device_id, "device-a");
    assert_eq!(response.staged_bundles.len(), 1);
    assert_eq!(response.staged_bundles[0].bundle_id, "bundle_1234567890");
    assert!(response.staged_bundles[0].staging_path.is_empty());
    assert!(response.staged_bundles[0].import_destination.is_none());
    assert!(response.transfer_status.is_none());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_read_only_requests_require_matching_scope() {
    let dir = unique_bundle_temp_dir("local-bridge-read-only-security");
    let staging_root = dir.join("bundle_staging");
    let request = serde_json::json!({
        "kind": "transfer.status",
        "payload": {
            "request_id": "bridge-request-status",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "transfer_id": null
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_auth_at(
        &request,
        &[],
        None,
        &staging_root,
        &dir.join("bundle_imports"),
        &[local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        )],
        2_000,
    )
    .unwrap();

    assert_eq!(response.status, "ok");
    assert_eq!(response.security_state, "read_only");
    assert!(!response.requires_user_confirmation);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_read_only_requests_without_scope_require_authorization() {
    let dir = unique_bundle_temp_dir("local-bridge-read-only-requires-scope");
    let staging_root = dir.join("bundle_staging");
    let request = serde_json::json!({
        "kind": "transfer.status",
        "payload": {
            "request_id": "bridge-request-status",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "transfer_id": null
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_auth_at(
        &request,
        &[],
        None,
        &staging_root,
        &dir.join("bundle_imports"),
        &[local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::DeviceRead],
            1_000,
            5_000,
        )],
        2_000,
    )
    .unwrap();

    assert_eq!(response.status, "pending_auth");
    assert_eq!(response.security_state, "requires_user_confirmation");
    assert!(response.requires_user_confirmation);
    assert!(response.transfer_status.is_none());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_unauthorized_read_only_response_marks_anonymous_client() {
    let dir = unique_bundle_temp_dir("local-bridge-client-anonymous-pending");
    let staging_root = dir.join("bundle_staging");
    let request = serde_json::json!({
        "kind": "transfer.status",
        "payload": {
            "request_id": "bridge-request-status",
            "transfer_id": null
        }
    })
    .to_string();

    let response = handle_local_bridge_request_at(&request, &[], None, &staging_root).unwrap();

    assert_eq!(response.status, "pending_auth");
    assert_eq!(response.client_state, "anonymous");
    assert!(response.client_id.is_none());
    assert!(response.client_display_name.is_none());

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_authorized_read_only_response_echoes_identified_client() {
    let dir = unique_bundle_temp_dir("local-bridge-client-read-identified");
    let staging_root = dir.join("bundle_staging");
    let request = serde_json::json!({
        "kind": "transfer.status",
        "payload": {
            "request_id": "bridge-request-status",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "transfer_id": null
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_auth_at(
        &request,
        &[],
        None,
        &staging_root,
        &dir.join("bundle_imports"),
        &[local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        )],
        2_000,
    )
    .unwrap();

    assert_eq!(response.client_state, "identified");
    assert_eq!(response.client_id.as_deref(), Some("local-agent-app"));
    assert_eq!(
        response.client_display_name.as_deref(),
        Some("Local Agent App")
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_response_echoes_identified_client() {
    let dir = unique_bundle_temp_dir("local-bridge-client-identified");
    let staging_root = dir.join("bundle_staging");
    let request = serde_json::json!({
        "kind": "transfer.status",
        "payload": {
            "request_id": "bridge-request-status",
            "client": {
                "client_id": "local-agent-app",
                "display_name": "Local Agent App",
                "app_kind": "agent"
            },
            "transfer_id": null
        }
    })
    .to_string();

    let response = handle_local_bridge_request_with_auth_at(
        &request,
        &[],
        None,
        &staging_root,
        &dir.join("bundle_imports"),
        &[local_bridge_authorization(
            "local-agent-app",
            &[LocalBridgePermissionScope::TransferStatusRead],
            1_000,
            5_000,
        )],
        2_000,
    )
    .unwrap();

    assert_eq!(response.client_state, "identified");
    assert_eq!(response.client_id.as_deref(), Some("local-agent-app"));
    assert_eq!(
        response.client_display_name.as_deref(),
        Some("Local Agent App")
    );

    fs::remove_dir_all(dir).unwrap();
}
