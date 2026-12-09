//! Envelope, device identity, pairing and capability contracts.

use super::*;

#[test]
fn validates_envelope_protocol_and_kind() {
    let envelope = Envelope::new(
        "session-1",
        "message-1",
        MessageKind::FileOffer,
        TransferOffer::new(
            "transfer-1",
            "drop",
            vec![TransferOfferFile {
                manifest_path: "drop/file.txt".to_string(),
                size: 10,
                sha256: "abc".to_string(),
            }],
        ),
    );

    envelope.validate_kind(MessageKind::FileOffer).unwrap();
    assert!(envelope.validate_kind(MessageKind::FileAccept).is_err());
}

#[test]
fn validates_device_identity() {
    let identity = DeviceIdentity::new(
        "neko-device-abc123",
        "Hisakazu Mac",
        DeviceKind::Desktop,
        PlatformKind::Macos,
        "sha256:abc123",
        [
            Capability::FileTransfer,
            Capability::FileReceive,
            Capability::DevicePairing,
        ],
    );
    identity.validate().unwrap();

    let hello = DeviceHello::new(identity, "NekoDrop", "0.1.0");
    hello.validate().unwrap();
}

#[test]
fn pairing_request_requires_public_key_matching_fingerprint() {
    let signing_key = DeviceIdentitySigningKey::from_seed([17_u8; 32]);
    let public_key = signing_key.public_key();
    let request = PairingRequestPayload {
        request_id: "pairing-1".to_string(),
        device_id: "neko-device-local".to_string(),
        device_name: "Local Mac".to_string(),
        platform: "macos".to_string(),
        public_key: public_key.public_key.clone(),
        public_key_fingerprint: public_key.fingerprint.clone(),
        pairing_code: "ABC-123".to_string(),
        listen_port: 45821,
    };

    request.validate().unwrap();

    let mut tampered = request;
    tampered.public_key_fingerprint = format!("sha256:{}", "0".repeat(64));
    let error = tampered.validate().unwrap_err();

    assert!(error
        .message
        .contains("public_key_fingerprint must match public_key"));
}

#[test]
fn checks_and_intersects_capabilities() {
    let identity = DeviceIdentity::new(
        "neko-device-abc123",
        "Hisakazu Mac",
        DeviceKind::Desktop,
        PlatformKind::Macos,
        "sha256:abc123",
        [
            Capability::FileTransfer,
            Capability::FileReceive,
            Capability::DevicePairing,
        ],
    );
    let hello = DeviceHello::new(identity, "NekoDrop", "0.1.0");

    assert!(hello.supports(Capability::FileTransfer));
    assert!(hello
        .identity
        .require_capability(Capability::DevicePairing)
        .is_ok());
    assert!(hello
        .identity
        .require_capability(Capability::AgentCommand)
        .is_err());
    assert_eq!(
        shared_capabilities(
            &hello.identity.capabilities,
            &[Capability::FileTransfer, Capability::AgentCommand]
        ),
        vec![Capability::FileTransfer]
    );
}

#[test]
fn parses_unknown_device_kinds_conservatively() {
    assert_eq!(DeviceKind::parse("phone"), DeviceKind::Phone);
    assert_eq!(DeviceKind::parse("watch"), DeviceKind::Unknown);
    assert_eq!(
        PlatformKind::parse("openharmony"),
        PlatformKind::OpenHarmony
    );
    assert_eq!(PlatformKind::parse("visionos"), PlatformKind::Unknown);
}
