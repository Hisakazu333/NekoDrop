//! Local Bridge authorization persistence, management and granted scope tests.

use super::fixtures::*;
use super::*;

#[test]
fn confirmed_runtime_authorization_is_saved_for_restart() {
    let dir = unique_bundle_temp_dir("local-bridge-runtime-persisted-auth");
    let staging_root = dir.join("bundle_staging");
    let import_root = dir.join("bundle_imports");
    let authorizations_path = dir.join("local_bridge_authorizations.json");
    let runtime = LocalBridgeRuntimeState::default();
    let auth_request = serde_json::json!({
        "kind": "authorization.request",
        "payload": {
            "request_id": "bridge-auth-persist",
            "client": {
                "client_id": "generic-local-app",
                "display_name": "Generic Local App",
                "app_kind": "generic"
            },
            "requested_scopes": [
                "bundle.send"
            ],
            "reason": "Send a local bundle",
            "ttl_seconds": 900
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
    let authorization = confirm_local_bridge_runtime_authorization_and_save_at(
        &runtime,
        auth_response.authorization_code.as_deref().unwrap(),
        1_500,
        &authorizations_path,
    )
    .unwrap();
    let saved = crate::local_bridge_authorizations::load_local_bridge_authorizations_at(
        &authorizations_path,
        1_600,
    )
    .unwrap();

    assert_eq!(authorization.client_id, "generic-local-app");
    assert_eq!(saved, vec![authorization]);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn local_bridge_authorization_management_lists_revokes_and_prunes() {
    let dir = unique_bundle_temp_dir("local-bridge-authorization-management");
    let authorizations_path = dir.join("local_bridge_authorizations.json");
    let runtime = LocalBridgeRuntimeState::default();
    runtime.authorizations.lock().unwrap().extend([
        local_bridge_authorization(
            "multi-scope-app",
            &[
                LocalBridgePermissionScope::BundleSend,
                LocalBridgePermissionScope::BundleImportRequest,
            ],
            3_000,
            40_000,
        ),
        local_bridge_authorization(
            "local-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            20_000,
        ),
        local_bridge_authorization(
            "local-app",
            &[LocalBridgePermissionScope::BundleImportRequest],
            2_000,
            30_000,
        ),
        local_bridge_authorization(
            "expired-app",
            &[LocalBridgePermissionScope::BundleSend],
            1_000,
            2_000,
        ),
    ]);

    let listed = list_local_bridge_authorizations_at(&runtime, 3_000);
    let revoked = revoke_local_bridge_authorization_at(
        &runtime,
        "local-app",
        LocalBridgePermissionScope::BundleSend,
        3_500,
        &authorizations_path,
    )
    .unwrap();
    let pruned =
        prune_local_bridge_authorizations_at(&runtime, 5_000, &authorizations_path).unwrap();
    let multi_scope_revoked = revoke_local_bridge_authorization_at(
        &runtime,
        "multi-scope-app",
        LocalBridgePermissionScope::BundleSend,
        5_100,
        &authorizations_path,
    )
    .unwrap();
    let saved = crate::local_bridge_authorizations::load_local_bridge_authorizations_at(
        &authorizations_path,
        5_500,
    )
    .unwrap();

    assert_eq!(listed.len(), 3);
    assert!(revoked);
    assert!(multi_scope_revoked);
    assert_eq!(pruned, 1);
    assert_eq!(saved.len(), 2);
    assert_eq!(
        saved
            .iter()
            .find(|record| record.client_id == "multi-scope-app")
            .unwrap()
            .scopes,
        vec![LocalBridgePermissionScope::BundleImportRequest]
    );
    assert!(saved.iter().any(|record| {
        record.client_id == "local-app"
            && record.scopes == vec![LocalBridgePermissionScope::BundleImportRequest]
    }));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn confirmed_local_bridge_authorization_grants_requested_scopes() {
    let pending = PendingLocalBridgeAuthorization {
        request_id: "bridge-auth-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        requested_scopes: vec![LocalBridgePermissionScope::BundleImportRequest],
        reason: "Import staged bundle".to_string(),
        authorization_code: "ABC-123".to_string(),
        requested_at_ms: 1_000,
        expires_at_ms: 11_000,
    };

    let authorization =
        confirm_pending_local_bridge_authorization(&pending, "ABC-123", 2_000).unwrap();

    assert_eq!(authorization.client_id, "local-agent-app");
    assert_eq!(
        authorization.scopes,
        vec![LocalBridgePermissionScope::BundleImportRequest]
    );
    assert_eq!(authorization.granted_at_ms, 2_000);
    assert_eq!(authorization.last_used_at_ms, 2_000);
    assert_eq!(authorization.expires_at_ms, Some(11_000));
    assert!(local_bridge_client_has_scope(
        Some(&pending.client),
        &[authorization],
        LocalBridgePermissionScope::BundleImportRequest,
        3_000,
    ));
}

#[test]
fn confirmed_local_bridge_authorization_dedupes_requested_scopes() {
    let pending = PendingLocalBridgeAuthorization {
        request_id: "bridge-auth-1".to_string(),
        client: LocalBridgeClientIdentity {
            client_id: "local-agent-app".to_string(),
            display_name: "Local Agent App".to_string(),
            app_kind: Some("agent".to_string()),
        },
        requested_scopes: vec![
            LocalBridgePermissionScope::BundleRead,
            LocalBridgePermissionScope::BundleRead,
            LocalBridgePermissionScope::TransferStatusRead,
        ],
        reason: "Read local bridge state".to_string(),
        authorization_code: "ABC-123".to_string(),
        requested_at_ms: 1_000,
        expires_at_ms: 11_000,
    };

    let authorization =
        confirm_pending_local_bridge_authorization(&pending, "ABC-123", 2_000).unwrap();

    assert_eq!(
        authorization.scopes,
        vec![
            LocalBridgePermissionScope::BundleRead,
            LocalBridgePermissionScope::TransferStatusRead,
        ]
    );
}
