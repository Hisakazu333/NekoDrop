//! Session identity bindings and their signatures.

use super::*;

#[test]
fn builds_session_identity_bindings_from_verified_handshake() {
    let identity = DeviceIdentity::new(
        "neko-device-abc123",
        "Hisakazu Mac",
        DeviceKind::Desktop,
        PlatformKind::Macos,
        "sha256:abc123",
        [
            Capability::FileTransfer,
            Capability::DevicePairing,
            Capability::EncryptedSession,
        ],
    );
    let peer = DeviceIdentity::new(
        "neko-device-peer",
        "Peer Windows",
        DeviceKind::Desktop,
        PlatformKind::Windows,
        "sha256:peer",
        [
            Capability::FileTransfer,
            Capability::DevicePairing,
            Capability::EncryptedSession,
        ],
    );
    let hello = SessionHelloPayload::default_crypto("session-1", identity, "base64-local-key");
    let ready = SessionReadyPayload::for_hello(
        &hello,
        peer,
        "base64-peer-key",
        SESSION_CIPHER_XCHACHA20POLY1305,
    )
    .unwrap();
    let handshake = VerifiedSessionHandshake::from_ready(&hello, &ready).unwrap();

    let initiator = SessionIdentityBinding::for_initiator(&handshake).unwrap();
    let responder = SessionIdentityBinding::for_responder(&handshake).unwrap();

    assert_eq!(initiator.role, SessionParticipantRole::Initiator);
    assert_eq!(initiator.session_id, "session-1");
    assert_eq!(initiator.device_id, "neko-device-abc123");
    assert_eq!(initiator.public_key_fingerprint, "sha256:abc123");
    assert_eq!(initiator.session_ephemeral_public_key, "base64-local-key");
    assert_eq!(initiator.handshake_hash, ready.handshake_hash);
    assert_ne!(
        initiator.canonical_payload_hash().unwrap(),
        responder.canonical_payload_hash().unwrap()
    );

    assert_eq!(responder.role, SessionParticipantRole::Responder);
    assert_eq!(responder.device_id, "neko-device-peer");
    assert_eq!(responder.public_key_fingerprint, "sha256:peer");
    assert_eq!(responder.session_ephemeral_public_key, "base64-peer-key");
    assert!(initiator.verify_identity(&handshake.initiator).is_ok());
    assert!(responder.verify_identity(&handshake.responder).is_ok());

    let error = initiator.verify_identity(&handshake.responder).unwrap_err();
    assert!(error
        .message
        .contains("session identity binding does not match device identity"));
}

#[test]
fn session_identity_binding_hash_changes_with_session_material() {
    let identity = DeviceIdentity::new(
        "neko-device-abc123",
        "Hisakazu Mac",
        DeviceKind::Desktop,
        PlatformKind::Macos,
        "sha256:abc123",
        [
            Capability::FileTransfer,
            Capability::DevicePairing,
            Capability::EncryptedSession,
        ],
    );
    let binding = SessionIdentityBinding::new(
        SessionParticipantRole::Initiator,
        "session-1",
        &identity,
        "base64-local-key",
        format!("sha256:{}", "1".repeat(64)),
    )
    .unwrap();

    let mut changed_key = binding.clone();
    changed_key.session_ephemeral_public_key = "base64-other-key".to_string();
    let mut changed_hash = binding.clone();
    changed_hash.handshake_hash = format!("sha256:{}", "2".repeat(64));

    assert_ne!(
        binding.canonical_payload_hash().unwrap(),
        changed_key.canonical_payload_hash().unwrap()
    );
    assert_ne!(
        binding.canonical_payload_hash().unwrap(),
        changed_hash.canonical_payload_hash().unwrap()
    );
}

#[test]
fn signed_session_identity_binding_verifies_and_rejects_tampering() {
    let identity = DeviceIdentity::new(
        "neko-device-abc123",
        "Hisakazu Mac",
        DeviceKind::Desktop,
        PlatformKind::Macos,
        "sha256:abc123",
        [
            Capability::FileTransfer,
            Capability::DevicePairing,
            Capability::EncryptedSession,
        ],
    );
    let binding = SessionIdentityBinding::new(
        SessionParticipantRole::Initiator,
        "session-1",
        &identity,
        "base64-local-key",
        format!("sha256:{}", "1".repeat(64)),
    )
    .unwrap();
    let signing_key = DeviceIdentitySigningKey::from_seed([7_u8; 32]);

    let signed = SignedSessionIdentityBinding::sign(binding.clone(), &signing_key).unwrap();

    assert_eq!(signed.algorithm, DEVICE_IDENTITY_SIGNATURE_ED25519);
    assert_eq!(
        signed.public_key_fingerprint,
        signing_key.public_key_fingerprint()
    );
    signed.verify(&binding).unwrap();

    let mut tampered = signed.clone();
    tampered.binding.handshake_hash = format!("sha256:{}", "2".repeat(64));
    let error = tampered.verify(&tampered.binding).unwrap_err();
    assert!(error
        .message
        .contains("session identity signature verification failed"));

    let other_key = DeviceIdentitySigningKey::from_seed([8_u8; 32]);
    let error = signed
        .verify_with_public_key(&binding, &other_key.public_key())
        .unwrap_err();
    assert!(error
        .message
        .contains("session identity signature public key mismatch"));
}
