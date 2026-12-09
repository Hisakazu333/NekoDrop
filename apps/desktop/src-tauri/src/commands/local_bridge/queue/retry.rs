//! Request-id retry handling: duplicate detection, terminal result reuse and payload
//! conflict responses. Request/result matching predicates live in `local_bridge::matching`.

use super::*;

pub(crate) fn local_bridge_retry_send_response(
    request: &nekolink_protocol::LocalBridgeSendBundleRequest,
    pending_actions: &[LocalBridgePendingAction],
    action_results: &[LocalBridgePendingActionResult],
) -> Option<LocalBridgeResponseDto> {
    let request_client = request.client.as_ref()?;
    let request_kind = "bundle.send";
    let request_id = request.request_id.as_str();

    if let Some(pending_action) = pending_actions.iter().find(|pending_action| {
        local_bridge_pending_action_request_id(pending_action) == request_id
            && local_bridge_pending_action_kind(pending_action) == request_kind
            && local_bridge_pending_action_client(pending_action).client_id
                == request_client.client_id
            && local_bridge_pending_action_client(pending_action).app_kind
                == request_client.app_kind
    }) {
        if local_bridge_send_request_matches_pending_action(request, pending_action) {
            return Some(local_bridge_pending_action_retry_response(
                request_id,
                Some(request_client.clone()),
                pending_action,
            ));
        }
        return Some(local_bridge_retry_payload_conflict_response(
            request_id,
            Some(request_client.clone()),
            pending_action,
        ));
    }

    let Some(existing_result) = action_results.iter().rev().find(|result| {
        result.request_id == request_id
            && result.action_kind == request_kind
            && result.client_id == request_client.client_id
            && result.client_app_kind == request_client.app_kind
            && local_bridge_send_result_matches_request(result, request)
    }) else {
        if action_results.iter().rev().any(|result| {
            result.request_id == request_id
                && result.action_kind == request_kind
                && result.client_id == request_client.client_id
                && result.client_app_kind == request_client.app_kind
        }) {
            return Some(local_bridge_retry_result_payload_conflict_response(
                request_id,
                Some(request_client.clone()),
                action_results.iter().rev().find(|result| {
                    result.request_id == request_id
                        && result.action_kind == request_kind
                        && result.client_id == request_client.client_id
                        && result.client_app_kind == request_client.app_kind
                })?,
            ));
        }
        return None;
    };

    Some(local_bridge_action_results_response(
        request_id.to_string(),
        Some(request_client.clone()),
        vec![local_bridge_pending_action_result_to_dto(
            existing_result,
            false,
        )],
    ))
}

pub(crate) fn local_bridge_retry_import_response(
    request: &nekolink_protocol::LocalBridgeImportBundleRequest,
    pending_actions: &[LocalBridgePendingAction],
    action_results: &[LocalBridgePendingActionResult],
) -> Option<LocalBridgeResponseDto> {
    let request_client = request.client.as_ref()?;
    let request_kind = "bundle.import";
    let request_id = request.request_id.as_str();

    if let Some(pending_action) = pending_actions.iter().find(|pending_action| {
        local_bridge_pending_action_request_id(pending_action) == request_id
            && local_bridge_pending_action_kind(pending_action) == request_kind
            && local_bridge_pending_action_client(pending_action).client_id
                == request_client.client_id
            && local_bridge_pending_action_client(pending_action).app_kind
                == request_client.app_kind
    }) {
        if local_bridge_import_request_matches_pending_action(request, pending_action) {
            return Some(local_bridge_pending_action_retry_response(
                request_id,
                Some(request_client.clone()),
                pending_action,
            ));
        }
        return Some(local_bridge_retry_payload_conflict_response(
            request_id,
            Some(request_client.clone()),
            pending_action,
        ));
    }

    let Some(existing_result) = action_results.iter().rev().find(|result| {
        result.request_id == request_id
            && result.action_kind == request_kind
            && result.client_id == request_client.client_id
            && result.client_app_kind == request_client.app_kind
            && local_bridge_import_result_matches_request(result, request)
    }) else {
        if action_results.iter().rev().any(|result| {
            result.request_id == request_id
                && result.action_kind == request_kind
                && result.client_id == request_client.client_id
                && result.client_app_kind == request_client.app_kind
        }) {
            return Some(local_bridge_retry_result_payload_conflict_response(
                request_id,
                Some(request_client.clone()),
                action_results.iter().rev().find(|result| {
                    result.request_id == request_id
                        && result.action_kind == request_kind
                        && result.client_id == request_client.client_id
                        && result.client_app_kind == request_client.app_kind
                })?,
            ));
        }
        return None;
    };

    Some(local_bridge_action_results_response(
        request_id.to_string(),
        Some(request_client.clone()),
        vec![local_bridge_pending_action_result_to_dto(
            existing_result,
            false,
        )],
    ))
}

pub(crate) fn local_bridge_retry_rollback_response(
    request: &nekolink_protocol::LocalBridgeRollbackBundleImportRequest,
    pending_actions: &[LocalBridgePendingAction],
    action_results: &[LocalBridgePendingActionResult],
) -> Option<LocalBridgeResponseDto> {
    let request_client = request.client.as_ref()?;
    let request_kind = "bundle.rollback";
    let request_id = request.request_id.as_str();

    if let Some(pending_action) = pending_actions.iter().find(|pending_action| {
        local_bridge_pending_action_request_id(pending_action) == request_id
            && local_bridge_pending_action_kind(pending_action) == request_kind
            && local_bridge_pending_action_client(pending_action).client_id
                == request_client.client_id
            && local_bridge_pending_action_client(pending_action).app_kind
                == request_client.app_kind
    }) {
        if local_bridge_rollback_request_matches_pending_action(request, pending_action) {
            return Some(local_bridge_pending_action_retry_response(
                request_id,
                Some(request_client.clone()),
                pending_action,
            ));
        }
        return Some(local_bridge_retry_payload_conflict_response(
            request_id,
            Some(request_client.clone()),
            pending_action,
        ));
    }

    let Some(existing_result) = action_results.iter().rev().find(|result| {
        result.request_id == request_id
            && result.action_kind == request_kind
            && result.client_id == request_client.client_id
            && result.client_app_kind == request_client.app_kind
            && local_bridge_rollback_result_matches_request(result, request)
    }) else {
        if action_results.iter().rev().any(|result| {
            result.request_id == request_id
                && result.action_kind == request_kind
                && result.client_id == request_client.client_id
                && result.client_app_kind == request_client.app_kind
        }) {
            return Some(local_bridge_retry_result_payload_conflict_response(
                request_id,
                Some(request_client.clone()),
                action_results.iter().rev().find(|result| {
                    result.request_id == request_id
                        && result.action_kind == request_kind
                        && result.client_id == request_client.client_id
                        && result.client_app_kind == request_client.app_kind
                })?,
            ));
        }
        return None;
    };

    Some(local_bridge_action_results_response(
        request_id.to_string(),
        Some(request_client.clone()),
        vec![local_bridge_pending_action_result_to_dto(
            existing_result,
            false,
        )],
    ))
}

pub(crate) fn local_bridge_existing_action_result_for_retry(
    pending_actions: &[LocalBridgePendingAction],
    action_results: &[LocalBridgePendingActionResult],
    action: &LocalBridgePendingAction,
) -> Option<LocalBridgePendingActionResultDto> {
    if pending_actions
        .iter()
        .any(|pending_action| local_bridge_pending_actions_are_same_request(pending_action, action))
    {
        return None;
    }
    action_results
        .iter()
        .rev()
        .find(|result| local_bridge_action_result_matches_action(result, action))
        .map(|result| local_bridge_pending_action_result_to_dto(result, false))
}

pub(crate) fn local_bridge_retry_payload_conflict_response(
    request_id: &str,
    client: Option<LocalBridgeClientIdentity>,
    existing_action: &LocalBridgePendingAction,
) -> LocalBridgeResponseDto {
    let action_results = vec![local_bridge_pending_action_result_to_dto(
        &local_bridge_queued_result_for_pending_action(existing_action),
        false,
    )];
    let mut response =
        local_bridge_action_results_response(request_id.to_string(), client, action_results);
    response.status = "conflict".to_string();
    response.message = "local bridge request_id already belongs to a different payload".to_string();
    response
}

pub(crate) fn local_bridge_retry_result_payload_conflict_response(
    request_id: &str,
    client: Option<LocalBridgeClientIdentity>,
    existing_result: &LocalBridgePendingActionResult,
) -> LocalBridgeResponseDto {
    let mut response = local_bridge_action_results_response(
        request_id.to_string(),
        client,
        vec![local_bridge_pending_action_result_to_dto(
            existing_result,
            false,
        )],
    );
    response.status = "conflict".to_string();
    response.message = "local bridge request_id already belongs to a different payload".to_string();
    response
}

pub(crate) fn local_bridge_pending_action_retry_response(
    request_id: &str,
    client: Option<LocalBridgeClientIdentity>,
    pending_action: &LocalBridgePendingAction,
) -> LocalBridgeResponseDto {
    let mut response = local_bridge_authorized_runtime_pending_response(
        request_id.to_string(),
        client,
        "local bridge action is already queued for the desktop runtime",
    );
    response.action_results = vec![local_bridge_pending_action_result_to_dto(
        &local_bridge_queued_result_for_pending_action(pending_action),
        false,
    )];
    response
}

pub(crate) fn local_bridge_queued_result_for_pending_action(
    pending_action: &LocalBridgePendingAction,
) -> LocalBridgePendingActionResult {
    local_bridge_action_lifecycle_result(
        pending_action,
        LocalBridgeActionLifecycleStatus::Queued,
        None,
        "local bridge action is queued for the desktop runtime",
        local_bridge_pending_action_bundle_id(pending_action),
        local_bridge_pending_action_bundle_type(pending_action),
        local_bridge_pending_action_target_device_id(pending_action),
        local_bridge_pending_action_requested_at_ms(pending_action),
    )
}

pub(crate) fn local_bridge_pending_actions_are_same_request(
    left: &LocalBridgePendingAction,
    right: &LocalBridgePendingAction,
) -> bool {
    local_bridge_pending_action_kind(left) == local_bridge_pending_action_kind(right)
        && local_bridge_pending_action_request_id(left)
            == local_bridge_pending_action_request_id(right)
        && local_bridge_client_identity_matches(
            local_bridge_pending_action_client(left),
            local_bridge_pending_action_client(right),
        )
        && match (left, right) {
            (
                LocalBridgePendingAction::SendBundle(left),
                LocalBridgePendingAction::SendBundle(right),
            ) => local_bridge_send_request_matches_send_action_payload(left, right),
            (
                LocalBridgePendingAction::ImportBundle(left),
                LocalBridgePendingAction::ImportBundle(right),
            ) => local_bridge_import_request_matches_import_action_payload(left, right),
            (
                LocalBridgePendingAction::RollbackBundleImport(left),
                LocalBridgePendingAction::RollbackBundleImport(right),
            ) => local_bridge_rollback_request_matches_rollback_action_payload(left, right),
            _ => false,
        }
}
