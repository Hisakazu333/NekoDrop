//! Session key derivation and X25519 ephemeral keys.

use super::*;

#[test]
fn builds_session_key_derivation_context_from_verified_handshake() {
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

    let context = handshake.key_derivation_context();

    assert_eq!(context.session_id, "session-1");
    assert_eq!(context.key_agreement, SESSION_KEY_AGREEMENT_X25519);
    assert_eq!(context.cipher, SESSION_CIPHER_XCHACHA20POLY1305);
    assert_eq!(context.handshake_hash, ready.handshake_hash);
    assert_eq!(context.salt, ready.handshake_hash);
    assert_eq!(
        context.send_info,
        "nekolink/session-1/x25519/xchacha20poly1305/neko-device-abc123->neko-device-peer"
    );
    assert_eq!(
        context.receive_info,
        "nekolink/session-1/x25519/xchacha20poly1305/neko-device-peer->neko-device-abc123"
    );
}

#[test]
fn builds_session_key_derivation_context_for_local_device_direction() {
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

    let initiator_context = handshake
        .key_derivation_context_for_local_device("neko-device-abc123")
        .unwrap();
    let responder_context = handshake
        .key_derivation_context_for_local_device("neko-device-peer")
        .unwrap();

    assert_eq!(initiator_context.send_info, responder_context.receive_info);
    assert_eq!(initiator_context.receive_info, responder_context.send_info);

    let error = handshake
        .key_derivation_context_for_local_device("unknown-device")
        .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("not part of verified session"));
}

#[test]
fn derives_directional_session_key_material_from_shared_secret() {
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
    let initiator_context = handshake
        .key_derivation_context_for_local_device("neko-device-abc123")
        .unwrap();
    let responder_context = handshake
        .key_derivation_context_for_local_device("neko-device-peer")
        .unwrap();
    let shared_secret = [7_u8; SESSION_SHARED_SECRET_LEN];

    let initiator_keys = initiator_context
        .derive_key_material(&shared_secret)
        .unwrap();
    let responder_keys = responder_context
        .derive_key_material(&shared_secret)
        .unwrap();
    let repeated_keys = initiator_context
        .derive_key_material(&shared_secret)
        .unwrap();

    assert_eq!(initiator_keys, repeated_keys);
    assert_eq!(initiator_keys.send_key, responder_keys.receive_key);
    assert_eq!(initiator_keys.receive_key, responder_keys.send_key);
    assert_ne!(initiator_keys.send_key, initiator_keys.receive_key);
    assert_ne!(initiator_keys.send_key, [0_u8; SESSION_TRAFFIC_KEY_LEN]);
}

#[test]
fn rejects_session_key_derivation_with_malformed_salt() {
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
    let mut context = handshake.key_derivation_context();
    context.salt = "not-a-sha256-label".to_string();

    let error = context
        .derive_key_material(&[7_u8; SESSION_SHARED_SECRET_LEN])
        .unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("salt must be sha256"));
}

#[test]
fn derives_same_x25519_shared_secret_from_peer_public_keys() {
    let initiator = SessionEphemeralKeyPair::generate().unwrap();
    let responder = SessionEphemeralKeyPair::generate().unwrap();

    let initiator_secret = initiator
        .shared_secret_from_peer_public_key(&responder.public_key)
        .unwrap();
    let responder_secret = responder
        .shared_secret_from_peer_public_key(&initiator.public_key)
        .unwrap();

    assert_eq!(initiator.public_key.len(), SESSION_PUBLIC_KEY_BASE64_LEN);
    assert_eq!(responder.public_key.len(), SESSION_PUBLIC_KEY_BASE64_LEN);
    assert_eq!(initiator_secret, responder_secret);
    assert_ne!(initiator_secret, [0_u8; SESSION_SHARED_SECRET_LEN]);
}

#[test]
fn rejects_malformed_x25519_peer_public_key() {
    let keypair = SessionEphemeralKeyPair::generate().unwrap();

    let error = keypair
        .shared_secret_from_peer_public_key("not-valid-base64")
        .unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("ephemeral_public_key"));
}

#[test]
fn builds_stable_x25519_public_key_from_secret() {
    let first = SessionEphemeralKeyPair::from_secret([3_u8; SESSION_SHARED_SECRET_LEN]).unwrap();
    let second = SessionEphemeralKeyPair::from_secret([3_u8; SESSION_SHARED_SECRET_LEN]).unwrap();

    assert_eq!(first.public_key, second.public_key);
    assert_eq!(first.public_key.len(), SESSION_PUBLIC_KEY_BASE64_LEN);

    let error =
        SessionEphemeralKeyPair::from_secret([0_u8; SESSION_SHARED_SECRET_LEN]).unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("all zero"));
}

#[test]
fn session_ephemeral_keypair_debug_omits_secret_material() {
    let keypair = SessionEphemeralKeyPair::from_secret([3_u8; SESSION_SHARED_SECRET_LEN]).unwrap();

    let debug = format!("{keypair:?}");

    assert!(debug.contains("public_key"));
    assert!(!debug.contains("secret"));
    assert!(!debug.contains("[3, 3, 3"));
}
