//! Encrypted session payloads, control envelopes and file frame AAD binding.

use super::*;

#[test]
fn seals_and_opens_xchacha20poly1305_session_payloads() {
    let keys = SessionKeyMaterial {
        send_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        3,
    )
    .unwrap();
    let plaintext = br#"{"kind":"file.offer"}"#;
    let aad = b"session-1";

    let sealed = keys.seal_send_payload(&header, aad, plaintext).unwrap();
    let opened = keys.open_receive_payload(&header, aad, &sealed).unwrap();

    assert_ne!(sealed, plaintext);
    assert_eq!(opened, plaintext);
}

#[test]
fn rejects_tampered_session_payloads() {
    let keys = SessionKeyMaterial {
        send_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        3,
    )
    .unwrap();
    let aad = b"session-1";
    let mut sealed = keys
        .seal_send_payload(&header, aad, b"control payload")
        .unwrap();
    sealed[0] ^= 0x80;

    let error = keys
        .open_receive_payload(&header, aad, &sealed)
        .unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("failed to open session payload"));
}

#[test]
fn seals_and_opens_aes256gcm_session_payloads() {
    let keys = SessionKeyMaterial {
        send_key: [19_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [19_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_AES256GCM,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        5,
    )
    .unwrap();

    let sealed = keys
        .seal_send_payload(&header, b"session-1", b"aes payload")
        .unwrap();
    let opened = keys
        .open_receive_payload(&header, b"session-1", &sealed)
        .unwrap();

    assert_ne!(sealed, b"aes payload");
    assert_eq!(opened, b"aes payload");
}

#[test]
fn builds_encrypted_session_control_envelope() {
    let keys = SessionKeyMaterial {
        send_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        9,
    )
    .unwrap();
    let payload = TransferDecision::accept();

    let envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "message-1",
        &keys,
        header,
        MessageKind::FileAccept,
        &payload,
    )
    .unwrap();
    let opened: TransferDecision = EncryptedSessionPayload::open_control(&envelope, &keys).unwrap();

    assert_eq!(envelope.kind, MessageKind::SessionControl);
    assert_eq!(envelope.payload.inner_kind, MessageKind::FileAccept);
    assert_eq!(envelope.payload.header.kind, SessionFrameKind::Control);
    assert!(!envelope.payload.ciphertext.is_empty());
    assert!(!String::from_utf8_lossy(&envelope.payload.ciphertext).contains("accepted"));
    assert_eq!(opened.accepted, payload.accepted);
}

#[test]
fn opens_encrypted_session_control_envelope_once_with_replay_window() {
    let keys = SessionKeyMaterial {
        send_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        9,
    )
    .unwrap();
    let envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "message-1",
        &keys,
        header,
        MessageKind::FileAccept,
        &TransferDecision::accept(),
    )
    .unwrap();
    let mut replay_window = SessionReplayWindow::default();

    let opened: TransferDecision =
        EncryptedSessionPayload::open_control_once(&envelope, &keys, &mut replay_window).unwrap();
    let error = EncryptedSessionPayload::open_control_once::<TransferDecision>(
        &envelope,
        &keys,
        &mut replay_window,
    )
    .unwrap_err();

    assert!(opened.accepted);
    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("replayed session frame"));
}

#[test]
fn tampered_encrypted_session_control_does_not_advance_replay_window() {
    let keys = SessionKeyMaterial {
        send_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        9,
    )
    .unwrap();
    let envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "message-1",
        &keys,
        header,
        MessageKind::FileAccept,
        &TransferDecision::accept(),
    )
    .unwrap();
    let mut tampered = envelope.clone();
    tampered.message_id = "message-2".to_string();
    let mut replay_window = SessionReplayWindow::default();

    let tampered_error = EncryptedSessionPayload::open_control_once::<TransferDecision>(
        &tampered,
        &keys,
        &mut replay_window,
    )
    .unwrap_err();
    let opened: TransferDecision =
        EncryptedSessionPayload::open_control_once(&envelope, &keys, &mut replay_window).unwrap();

    assert_eq!(tampered_error.code, ErrorCode::InvalidPayload);
    assert!(tampered_error
        .message
        .contains("failed to open session payload"));
    assert!(opened.accepted);
}

#[test]
fn rejects_encrypted_session_control_envelope_with_tampered_aad() {
    let keys = SessionKeyMaterial {
        send_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [11_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        9,
    )
    .unwrap();
    let mut envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "message-1",
        &keys,
        header,
        MessageKind::FileAccept,
        &TransferDecision::accept(),
    )
    .unwrap();
    envelope.message_id = "message-2".to_string();

    let error =
        EncryptedSessionPayload::open_control::<TransferDecision>(&envelope, &keys).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("failed to open session payload"));
}

#[test]
fn encrypted_file_frame_binds_transfer_path_offset_and_size_to_aad() {
    let keys = SessionKeyMaterial {
        send_key: [31_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [31_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let traffic_header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::File,
        SessionFrameDirection::Send,
        12,
    )
    .unwrap();
    let frame_header =
        EncryptedFileFrameHeader::new("transfer-1", "drop/sample.txt", 6, 5, traffic_header)
            .unwrap();
    let sealed = EncryptedFileFrame::seal(&keys, frame_header.clone(), b"world").unwrap();

    assert_eq!(sealed.open(&keys).unwrap(), b"world");
    assert_ne!(sealed.ciphertext, b"world");

    let mut tampered_transfer = sealed.clone();
    tampered_transfer.header.transfer_id = "transfer-2".to_string();
    assert!(tampered_transfer.open(&keys).is_err());

    let mut tampered_path = sealed.clone();
    tampered_path.header.manifest_path = "drop/other.txt".to_string();
    assert!(tampered_path.open(&keys).is_err());

    let mut tampered_offset = sealed.clone();
    tampered_offset.header.offset = 7;
    assert!(tampered_offset.open(&keys).is_err());

    let mut tampered_size = sealed.clone();
    tampered_size.header.plain_size = 6;
    assert!(tampered_size.open(&keys).is_err());

    let mut tampered_traffic = sealed.clone();
    tampered_traffic.header.traffic.direction = SessionFrameDirection::Receive;
    assert!(tampered_traffic.open(&keys).is_err());
}
