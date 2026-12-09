//! Bundle send preflight for queued Local Bridge actions.

use super::*;

pub(crate) fn preflight_next_local_bridge_bundle_send_at(
    runtime: &LocalBridgeRuntimeState,
    trusted_devices: &[TrustedDeviceRecord],
    now_ms: u128,
) -> Result<LocalBridgeBundleSendPreflightDto, String> {
    let action = {
        let mut actions = runtime
            .pending_actions
            .lock()
            .map_err(|error| error.to_string())?;
        let Some(LocalBridgePendingAction::SendBundle(_)) = actions.first() else {
            return Ok(LocalBridgeBundleSendPreflightDto {
                status: "skipped".to_string(),
                request_id: None,
                reason: Some("no_bundle_send_action".to_string()),
                message: "no pending local bridge bundle send action".to_string(),
                client_id: None,
                client_display_name: None,
                client_app_kind: None,
                bundle_id: None,
                bundle_type: None,
                bundle_root: None,
                target_device_id: None,
                require_trusted_device: None,
                requested_at_ms: None,
                claimed_at_ms: Some(now_ms),
            });
        };
        match actions.remove(0) {
            LocalBridgePendingAction::SendBundle(action) => action,
            LocalBridgePendingAction::ImportBundle(_) => unreachable!("first action checked above"),
            LocalBridgePendingAction::RollbackBundleImport(_) => {
                unreachable!("first action checked above")
            }
        }
    };

    let result = preflight_local_bridge_bundle_send_action(action, trusted_devices, now_ms)?;
    push_local_bridge_pending_action_result(runtime, &result)?;
    Ok(result)
}

pub(crate) fn preflight_local_bridge_bundle_send_action(
    action: LocalBridgePendingSendBundleAction,
    trusted_devices: &[TrustedDeviceRecord],
    now_ms: u128,
) -> Result<LocalBridgeBundleSendPreflightDto, String> {
    let bundle_root = Path::new(&action.bundle_root);
    if !bundle_root.exists() || !bundle_root.is_dir() {
        return Ok(local_bridge_bundle_send_preflight_result(
            "failed_preflight",
            &action,
            None,
            None,
            Some("bundle_root_missing"),
            "local bridge bundle_root is missing or is not a directory",
            now_ms,
        ));
    }

    let detected = match detect_bundle_directory(bundle_root) {
        Ok(Some(detected)) => detected,
        Ok(None) => {
            return Ok(local_bridge_bundle_send_preflight_result(
                "failed_preflight",
                &action,
                None,
                None,
                Some("bundle_manifest_missing"),
                "local bridge bundle_root does not contain bundle.json",
                now_ms,
            ));
        }
        Err(error) => {
            return Ok(local_bridge_bundle_send_preflight_result(
                "failed_preflight",
                &action,
                None,
                None,
                Some("bundle_invalid"),
                &format!("local bridge bundle validation failed: {error}"),
                now_ms,
            ));
        }
    };

    let detected_type = detected.manifest.bundle_type;
    if detected_type != action.bundle_type {
        return Ok(local_bridge_bundle_send_preflight_result(
            "failed_preflight",
            &action,
            Some(detected.manifest.bundle_id.as_str()),
            Some(detected_type),
            Some("bundle_type_mismatch"),
            "local bridge bundle_type does not match the detected bundle manifest",
            now_ms,
        ));
    }

    if detected_type.requires_authenticated_encrypted_session() && !action.require_trusted_device {
        return Ok(local_bridge_bundle_send_preflight_result(
            "failed_preflight",
            &action,
            Some(detected.manifest.bundle_id.as_str()),
            Some(detected_type),
            Some("sensitive_bundle_requires_trusted_device"),
            "local bridge sensitive bundle send requires a trusted authenticated session target",
            now_ms,
        ));
    }

    if action.require_trusted_device {
        let Some(target_device_id) = action.target_device_id.as_deref() else {
            return Ok(local_bridge_bundle_send_preflight_result(
                "failed_preflight",
                &action,
                Some(detected.manifest.bundle_id.as_str()),
                Some(detected_type),
                Some("trusted_target_required"),
                "local bridge bundle send requires a trusted target device",
                now_ms,
            ));
        };
        if !trusted_devices
            .iter()
            .any(|device| device.device_id == target_device_id)
        {
            return Ok(local_bridge_bundle_send_preflight_result(
                "failed_preflight",
                &action,
                Some(detected.manifest.bundle_id.as_str()),
                Some(detected_type),
                Some("trusted_target_missing"),
                "local bridge bundle send target is not a trusted device",
                now_ms,
            ));
        }
    }

    Ok(local_bridge_bundle_send_preflight_result(
        "ready",
        &action,
        Some(detected.manifest.bundle_id.as_str()),
        Some(detected_type),
        None,
        "local bridge bundle send is ready for the desktop send worker",
        now_ms,
    ))
}

pub(crate) fn local_bridge_bundle_send_preflight_result(
    status: &str,
    action: &LocalBridgePendingSendBundleAction,
    bundle_id: Option<&str>,
    bundle_type: Option<BundleType>,
    reason: Option<&str>,
    message: &str,
    now_ms: u128,
) -> LocalBridgeBundleSendPreflightDto {
    LocalBridgeBundleSendPreflightDto {
        status: status.to_string(),
        request_id: Some(action.request_id.clone()),
        reason: reason.map(str::to_string),
        message: message.to_string(),
        client_id: Some(action.client.client_id.clone()),
        client_display_name: Some(action.client.display_name.clone()),
        client_app_kind: action.client.app_kind.clone(),
        bundle_id: bundle_id.map(str::to_string),
        bundle_type: bundle_type.map(bundle_type_label).map(str::to_string),
        bundle_root: Some(action.bundle_root.clone()),
        target_device_id: action.target_device_id.clone(),
        require_trusted_device: Some(action.require_trusted_device),
        requested_at_ms: Some(action.requested_at_ms),
        claimed_at_ms: Some(now_ms),
    }
}
