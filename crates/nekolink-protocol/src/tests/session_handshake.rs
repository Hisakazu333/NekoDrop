//! Session handshake transcript hash, ready payloads and verified handshakes.

use super::*;

#[test]
fn derives_stable_session_handshake_hash_from_transcript_fields() {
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
    let hello = SessionHelloPayload::new(
        "session-1",
        identity,
        "x25519",
        "base64-local-key",
        vec!["xchacha20poly1305".to_string()],
    );
    let ready = SessionReadyPayload::new(
        "session-1",
        peer,
        "x25519",
        "base64-peer-key",
        "xchacha20poly1305",
        "sha256:placeholder",
    );

    let first = session_handshake_hash(&hello, &ready).unwrap();
    let second = session_handshake_hash(&hello, &ready).unwrap();
    let mut changed_ready = ready.clone();
    changed_ready.ephemeral_public_key = "base64-other-peer-key".to_string();
    let changed = session_handshake_hash(&hello, &changed_ready).unwrap();

    assert!(first.starts_with("sha256:"));
    assert_eq!(first, second);
    assert_ne!(first, changed);
}

#[test]
fn builds_session_ready_with_transcript_hash() {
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
    let hello = SessionHelloPayload::new(
        "session-1",
        identity,
        "x25519",
        "base64-local-key",
        vec!["xchacha20poly1305".to_string(), "aes256gcm".to_string()],
    );

    let ready =
        SessionReadyPayload::for_hello(&hello, peer, "base64-peer-key", "xchacha20poly1305")
            .unwrap();
    let expected_hash = session_handshake_hash(&hello, &ready).unwrap();

    assert_eq!(ready.session_id, "session-1");
    assert_eq!(ready.key_agreement, "x25519");
    assert_eq!(ready.cipher, "xchacha20poly1305");
    assert_eq!(ready.handshake_hash, expected_hash);
}

#[test]
fn builds_session_ready_with_local_cipher_preference() {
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
    let hello = SessionHelloPayload::new(
        "session-1",
        identity,
        SESSION_KEY_AGREEMENT_X25519,
        "base64-local-key",
        vec![SESSION_CIPHER_AES256GCM.to_string()],
    );

    let ready = SessionReadyPayload::for_hello_with_cipher_preference(
        &hello,
        peer,
        "base64-peer-key",
        &default_session_cipher_preference(),
    )
    .unwrap();

    assert_eq!(ready.key_agreement, SESSION_KEY_AGREEMENT_X25519);
    assert_eq!(ready.cipher, SESSION_CIPHER_AES256GCM);
    ready.verify_for_hello(&hello).unwrap();
}

#[test]
fn rejects_session_ready_builder_with_unoffered_cipher() {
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
    let hello = SessionHelloPayload::new(
        "session-1",
        identity,
        "x25519",
        "base64-local-key",
        vec!["xchacha20poly1305".to_string()],
    );

    let error =
        SessionReadyPayload::for_hello(&hello, peer, "base64-peer-key", "aes256gcm").unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("must be offered"));
}

#[test]
fn verifies_session_ready_against_hello_transcript_hash() {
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
    let hello = SessionHelloPayload::new(
        "session-1",
        identity,
        "x25519",
        "base64-local-key",
        vec!["xchacha20poly1305".to_string()],
    );
    let ready =
        SessionReadyPayload::for_hello(&hello, peer, "base64-peer-key", "xchacha20poly1305")
            .unwrap();

    ready.verify_for_hello(&hello).unwrap();

    let mut tampered = ready.clone();
    tampered.handshake_hash = format!("sha256:{}", "0".repeat(64));
    let error = tampered.verify_for_hello(&hello).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("handshake_hash mismatch"));
}

#[test]
fn rejects_malformed_session_ready_handshake_hash_before_verifying_transcript() {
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
    let hello = SessionHelloPayload::new(
        "session-1",
        identity,
        SESSION_KEY_AGREEMENT_X25519,
        "base64-local-key",
        vec![SESSION_CIPHER_XCHACHA20POLY1305.to_string()],
    );
    let mut ready = SessionReadyPayload::for_hello(
        &hello,
        peer,
        "base64-peer-key",
        SESSION_CIPHER_XCHACHA20POLY1305,
    )
    .unwrap();
    ready.handshake_hash = "sha256:not-hex".to_string();

    let error = ready.verify_for_hello(&hello).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("handshake_hash must be sha256"));
}

#[test]
fn builds_verified_session_handshake_from_ready() {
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
    let ready = SessionReadyPayload::for_hello_with_cipher_preference(
        &hello,
        peer,
        "base64-peer-key",
        &default_session_cipher_preference(),
    )
    .unwrap();

    let handshake = VerifiedSessionHandshake::from_ready(&hello, &ready).unwrap();

    assert_eq!(handshake.session_id, "session-1");
    assert_eq!(handshake.key_agreement, SESSION_KEY_AGREEMENT_X25519);
    assert_eq!(handshake.cipher, SESSION_CIPHER_XCHACHA20POLY1305);
    assert_eq!(handshake.handshake_hash, ready.handshake_hash);
    assert_eq!(
        handshake.initiator_ephemeral_public_key,
        hello.ephemeral_public_key
    );
    assert_eq!(
        handshake.responder_ephemeral_public_key,
        ready.ephemeral_public_key
    );
    assert_eq!(handshake.initiator.device_id, hello.identity.device_id);
    assert_eq!(handshake.responder.device_id, ready.identity.device_id);
}

#[test]
fn rejects_session_handshake_hash_for_mismatched_transcript() {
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
    let hello = SessionHelloPayload::new(
        "session-1",
        identity.clone(),
        "x25519",
        "base64-local-key",
        vec!["xchacha20poly1305".to_string()],
    );
    let ready = SessionReadyPayload::new(
        "session-2",
        identity,
        "x25519",
        "base64-peer-key",
        "xchacha20poly1305",
        "sha256:placeholder",
    );

    let error = session_handshake_hash(&hello, &ready).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("matching session_id"));
}
