//! Endpoint preflight, connection input, self-target and trusted-device key pinning tests.

use super::fixtures::*;
use super::*;

#[test]
fn desktop_endpoint_preflight_rejects_unusable_addresses() {
    assert!(validate_endpoint_for_desktop_send(&Endpoint::tcp("192.168.1.20", 45821)).is_ok());

    let loopback =
        validate_endpoint_for_desktop_send(&Endpoint::tcp("127.0.0.1", 45821)).unwrap_err();
    assert!(loopback.contains("指向了本机"));

    let unspecified =
        validate_endpoint_for_desktop_send(&Endpoint::tcp("0.0.0.0", 45821)).unwrap_err();
    assert!(unspecified.contains("监听地址"));

    let benchmark =
        validate_endpoint_for_desktop_send(&Endpoint::tcp("198.18.0.1", 45821)).unwrap_err();
    assert!(benchmark.contains("198.18/198.19"));

    let link_local =
        validate_endpoint_for_desktop_send(&Endpoint::tcp("169.254.0.2", 45821)).unwrap_err();
    assert!(link_local.contains("169.254"));
}

#[test]
fn current_lan_ip_is_treated_as_self_target() {
    let current = vec![IpAddr::from([10, 0, 0, 8]), IpAddr::from([192, 168, 1, 20])];

    assert!(is_current_lan_ip(IpAddr::from([192, 168, 1, 20]), &current));
    assert!(!is_current_lan_ip(
        IpAddr::from([192, 168, 1, 30]),
        &current
    ));
}

#[test]
fn connection_input_accepts_endpoint_label_as_manual_fallback() {
    let (endpoint, peer) = endpoint_and_peer_from_connection_input("192.168.1.20:45821").unwrap();

    assert_eq!(endpoint, Endpoint::tcp("192.168.1.20", 45821));
    assert_eq!(peer.target_host.as_deref(), Some("192.168.1.20:45821"));
    assert!(peer.device_id.is_none());
}

#[test]
fn connection_input_keeps_connection_ticket_identity() {
    let code = ConnectionTicket::new(Endpoint::tcp("192.168.1.20", 45821))
        .unwrap()
        .with_device_id("device-a")
        .with_device_name("MacBook")
        .with_fingerprint("sha256:abc")
        .to_code()
        .unwrap();
    let (endpoint, peer) = endpoint_and_peer_from_connection_input(&code).unwrap();

    assert_eq!(endpoint, Endpoint::tcp("192.168.1.20", 45821));
    assert_eq!(peer.device_id.as_deref(), Some("device-a"));
    assert_eq!(peer.name.as_deref(), Some("MacBook"));
    assert_eq!(peer.fingerprint.as_deref(), Some("sha256:abc"));
}

#[test]
fn nearby_device_requires_trusted_identity_before_send() {
    let device = nearby_device("device-a", "sha256:device-a");

    let result = trusted_peer_from_nearby_device(&device, &[]);

    assert!(result.unwrap_err().contains("可信配对"));
}

#[test]
fn nearby_device_uses_current_endpoint_after_trust_match() {
    let device = nearby_device("device-a", "sha256:device-a");
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];

    let (endpoint, peer) = trusted_peer_from_nearby_device(&device, &trusted).unwrap();

    assert_eq!(endpoint, Endpoint::tcp("192.168.1.20", 45821));
    assert_eq!(peer.device_id.as_deref(), Some("device-a"));
    assert_eq!(peer.fingerprint.as_deref(), Some("sha256:device-a"));
}

#[test]
fn nearby_device_send_pins_saved_trusted_public_key() {
    let public_key = test_public_key("device-a");
    let mut device = nearby_device("device-a", public_key.fingerprint.as_str());
    device.public_key = Some(public_key.public_key.clone());
    let trusted = vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        public_key.public_key.as_str(),
        public_key.fingerprint.as_str(),
    )];

    let (_endpoint, peer) = trusted_peer_from_nearby_device(&device, &trusted).unwrap();

    assert_eq!(
        peer.trusted_public_key.as_deref(),
        Some(public_key.public_key.as_str())
    );
    assert_eq!(
        peer.trusted_public_key_fingerprint.as_deref(),
        Some(public_key.fingerprint.as_str())
    );
}

#[test]
fn trusted_session_pin_accepts_matching_signed_public_key() {
    let key = test_identity_signing_key("device-a");
    let identity = test_identity_with_signing_key("device-a", &key);
    let binding = nekolink_protocol::SessionIdentityBinding::new(
        nekolink_protocol::SessionParticipantRole::Initiator,
        "session-trusted-pin",
        &identity,
        "x25519:session-key",
        "sha256:1111111111111111111111111111111111111111111111111111111111111111",
    )
    .unwrap();
    let signed = SignedSessionIdentityBinding::sign(binding, &key).unwrap();
    let trusted = vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        signed.public_key.as_str(),
        signed.public_key_fingerprint.as_str(),
    )];

    let result = verify_incoming_peer_against_trusted_devices(&trusted, &identity, &signed);

    assert!(result.is_ok());
}

#[test]
fn trusted_session_pin_rejects_public_key_rotation_for_same_device() {
    let key = test_identity_signing_key("device-a");
    let rotated_key = test_identity_signing_key("device-a-rotated");
    let identity = test_identity_with_signing_key("device-a", &key);
    let binding = nekolink_protocol::SessionIdentityBinding::new(
        nekolink_protocol::SessionParticipantRole::Initiator,
        "session-trusted-pin-rotated",
        &identity,
        "x25519:session-key",
        "sha256:2222222222222222222222222222222222222222222222222222222222222222",
    )
    .unwrap();
    let signed = SignedSessionIdentityBinding::sign(binding, &key).unwrap();
    let rotated_public_key = rotated_key.public_key();
    let trusted = vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        rotated_public_key.public_key.as_str(),
        rotated_public_key.fingerprint.as_str(),
    )];

    let error =
        verify_incoming_peer_against_trusted_devices(&trusted, &identity, &signed).unwrap_err();

    assert!(error.contains("可信设备身份校验失败"));
}

#[test]
fn trusted_session_pin_rejects_binding_identity_mismatch() {
    let key = test_identity_signing_key("device-a");
    let identity = test_identity_with_signing_key("device-a", &key);
    let mismatched_identity = test_identity_with_signing_key("device-b", &key);
    let binding = nekolink_protocol::SessionIdentityBinding::new(
        nekolink_protocol::SessionParticipantRole::Initiator,
        "session-trusted-pin-mismatch",
        &mismatched_identity,
        "x25519:session-key",
        "sha256:6666666666666666666666666666666666666666666666666666666666666666",
    )
    .unwrap();
    let signed = SignedSessionIdentityBinding::sign(binding, &key).unwrap();
    let trusted = vec![trusted_record_with_public_key(
        "device-a",
        "MacBook",
        signed.public_key.as_str(),
        signed.public_key_fingerprint.as_str(),
    )];

    let error =
        verify_incoming_peer_against_trusted_devices(&trusted, &identity, &signed).unwrap_err();

    assert!(error.contains("binding"));
}

#[test]
fn untrusted_authenticated_session_is_not_pinned_to_trusted_devices() {
    let key = test_identity_signing_key("device-b");
    let identity = test_identity_with_signing_key("device-b", &key);
    let binding = nekolink_protocol::SessionIdentityBinding::new(
        nekolink_protocol::SessionParticipantRole::Initiator,
        "session-untrusted",
        &identity,
        "x25519:session-key",
        "sha256:3333333333333333333333333333333333333333333333333333333333333333",
    )
    .unwrap();
    let signed = SignedSessionIdentityBinding::sign(binding, &key).unwrap();
    let trusted = vec![trusted_record("device-a", "MacBook", "sha256:device-a")];

    let result = verify_incoming_peer_against_trusted_devices(&trusted, &identity, &signed);

    assert!(result.is_ok());
}

#[test]
fn connection_ticket_peer_rejects_session_fingerprint_mismatch() {
    let key = test_identity_signing_key("device-a");
    let identity = test_identity_with_signing_key("device-a", &key);
    let binding = nekolink_protocol::SessionIdentityBinding::new(
        nekolink_protocol::SessionParticipantRole::Responder,
        "session-ticket-peer",
        &identity,
        "x25519:session-key",
        "sha256:4444444444444444444444444444444444444444444444444444444444444444",
    )
    .unwrap();
    let signed = SignedSessionIdentityBinding::sign(binding, &key).unwrap();
    let peer = TransferPeer {
        device_id: Some("device-a".to_string()),
        name: Some("MacBook".to_string()),
        fingerprint: Some("sha256:different".to_string()),
        trusted_public_key: None,
        trusted_public_key_fingerprint: None,
        target_host: Some("192.168.1.20:45821".to_string()),
    };

    let error = verify_peer_matches_transfer_peer(&peer, &identity, &signed).unwrap_err();

    assert!(error.contains("指纹不匹配"));
}

#[test]
fn manual_endpoint_peer_without_identity_allows_authenticated_session() {
    let key = test_identity_signing_key("device-a");
    let identity = test_identity_with_signing_key("device-a", &key);
    let binding = nekolink_protocol::SessionIdentityBinding::new(
        nekolink_protocol::SessionParticipantRole::Responder,
        "session-manual-peer",
        &identity,
        "x25519:session-key",
        "sha256:5555555555555555555555555555555555555555555555555555555555555555",
    )
    .unwrap();
    let signed = SignedSessionIdentityBinding::sign(binding, &key).unwrap();
    let peer = TransferPeer {
        device_id: None,
        name: None,
        fingerprint: None,
        trusted_public_key: None,
        trusted_public_key_fingerprint: None,
        target_host: Some("192.168.1.20:45821".to_string()),
    };

    let result = verify_peer_matches_transfer_peer(&peer, &identity, &signed);

    assert!(result.is_ok());
}

#[test]
fn self_peer_is_rejected_by_device_id() {
    let identity = test_identity("device-a");
    let peer = TransferPeer {
        device_id: Some("device-a".to_string()),
        name: Some("This Mac".to_string()),
        fingerprint: Some("sha256:self".to_string()),
        trusted_public_key: None,
        trusted_public_key_fingerprint: None,
        target_host: Some("192.168.1.20:45821".to_string()),
    };

    let error = reject_self_peer(&identity, &peer).unwrap_err();

    assert!(error.contains("本机"));
}

#[test]
fn manual_endpoint_without_identity_is_not_self_rejected() {
    let identity = test_identity("device-a");
    let peer = TransferPeer {
        device_id: None,
        name: None,
        fingerprint: None,
        trusted_public_key: None,
        trusted_public_key_fingerprint: None,
        target_host: Some("192.168.1.30:45821".to_string()),
    };

    assert!(reject_self_peer(&identity, &peer).is_ok());
}
