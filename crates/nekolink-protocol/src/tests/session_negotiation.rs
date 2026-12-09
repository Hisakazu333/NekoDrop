//! Session hello validation, capability gating and cipher / key agreement negotiation.

use super::*;

#[test]
fn validates_session_handshake_payloads() {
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
        "base64-x25519-public-key",
        vec!["xchacha20poly1305".to_string()],
    );
    let ready = SessionReadyPayload::new(
        "session-1",
        identity,
        "x25519",
        "base64-peer-public-key",
        "xchacha20poly1305",
        "sha256:handshake-transcript",
    );

    hello.validate().unwrap();
    ready.validate().unwrap();
    assert!(hello
        .identity
        .require_capability(Capability::EncryptedSession)
        .is_ok());
    assert_eq!(hello.session_id, ready.session_id);
    assert_eq!(ready.cipher, "xchacha20poly1305");
}

#[test]
fn rejects_session_handshake_without_encrypted_session_capability() {
    let identity = DeviceIdentity::new(
        "neko-device-abc123",
        "Hisakazu Mac",
        DeviceKind::Desktop,
        PlatformKind::Macos,
        "sha256:abc123",
        [Capability::FileTransfer],
    );
    let hello = SessionHelloPayload::new(
        "session-1",
        identity,
        "x25519",
        "base64-x25519-public-key",
        vec!["xchacha20poly1305".to_string()],
    );

    let error = hello.validate().unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("encrypted_session"));
}

#[test]
fn builds_session_hello_with_default_crypto_labels() {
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

    let hello = SessionHelloPayload::default_crypto("session-1", identity, "base64-local-key");

    hello.validate().unwrap();
    assert_eq!(hello.key_agreement, SESSION_KEY_AGREEMENT_X25519);
    assert_eq!(hello.supported_ciphers, default_session_cipher_preference());
}

#[test]
fn selects_first_mutual_session_cipher_by_local_preference() {
    let selected = select_session_cipher(
        &["xchacha20poly1305".to_string(), "aes256gcm".to_string()],
        &["aes256gcm".to_string(), "xchacha20poly1305".to_string()],
    )
    .unwrap();

    assert_eq!(selected, "xchacha20poly1305");
}

#[test]
fn rejects_session_cipher_negotiation_without_overlap() {
    let error = select_session_cipher(
        &["xchacha20poly1305".to_string()],
        &["aes256gcm".to_string()],
    )
    .unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error
        .message
        .contains("no mutually supported session cipher"));
}

#[test]
fn rejects_session_cipher_negotiation_with_unknown_ciphers() {
    let error = select_session_cipher(&["rot13".to_string()], &["rot13".to_string()]).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("unsupported session cipher"));
}

#[test]
fn rejects_unknown_session_key_agreement() {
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
        identity,
        "p256",
        "base64-local-key",
        default_session_cipher_preference(),
    );

    let error = hello.validate().unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("unsupported session key_agreement"));
}

#[test]
fn rejects_unknown_session_ciphers() {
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
        SESSION_KEY_AGREEMENT_X25519,
        "base64-local-key",
        vec!["rot13".to_string()],
    );
    let ready = SessionReadyPayload::new(
        "session-1",
        identity,
        SESSION_KEY_AGREEMENT_X25519,
        "base64-peer-key",
        "rot13",
        "sha256:placeholder",
    );

    let hello_error = hello.validate().unwrap_err();
    let ready_error = ready.validate().unwrap_err();

    assert_eq!(hello_error.code, ErrorCode::InvalidPayload);
    assert!(hello_error.message.contains("unsupported session cipher"));
    assert_eq!(ready_error.code, ErrorCode::InvalidPayload);
    assert!(ready_error.message.contains("unsupported session cipher"));
}
