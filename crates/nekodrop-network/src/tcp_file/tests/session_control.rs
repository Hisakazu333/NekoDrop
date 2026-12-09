//! Encrypted session control envelope and payload reader/writer tests.

use super::*;

#[test]
fn encrypted_session_control_envelope_round_trips_through_json_frame() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        7,
    )
    .unwrap();
    let envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:control-1",
        &keys,
        header,
        MessageKind::FileDecline,
        &TransferDecision::decline("no"),
    )
    .unwrap();
    let mut buffer = Vec::new();

    write_session_control_envelope(&mut buffer, &envelope).unwrap();
    let received = read_session_control_envelope(&mut Cursor::new(buffer)).unwrap();
    let opened: TransferDecision = EncryptedSessionPayload::open_control(&received, &keys).unwrap();

    assert_eq!(received.kind, MessageKind::SessionControl);
    assert_eq!(opened, TransferDecision::decline("no"));
}

#[test]
fn session_control_reader_rejects_unexpected_outer_kind() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        7,
    )
    .unwrap();
    let mut envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:control-1",
        &keys,
        header,
        MessageKind::FileDecline,
        &TransferDecision::decline("no"),
    )
    .unwrap();
    envelope.kind = MessageKind::FileOffer;
    let mut buffer = Vec::new();
    write_json_frame(&mut buffer, &envelope).unwrap();

    let error = read_session_control_envelope(&mut Cursor::new(buffer)).unwrap_err();

    assert!(error.to_string().contains("unexpected message kind"));
}

#[test]
fn encrypted_session_control_payload_reader_opens_inner_payload() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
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
        "session-1:control-2",
        &keys,
        header,
        MessageKind::FileDecline,
        &TransferDecision::decline("busy"),
    )
    .unwrap();
    let mut buffer = Vec::new();
    write_session_control_envelope(&mut buffer, &envelope).unwrap();

    let opened: TransferDecision =
        read_session_control_payload(&mut Cursor::new(buffer), &keys).unwrap();

    assert_eq!(opened, TransferDecision::decline("busy"));
}

#[test]
fn encrypted_session_control_payload_reader_rejects_replayed_frame() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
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
        "session-1:control-2",
        &keys,
        header,
        MessageKind::FileDecline,
        &TransferDecision::decline("busy"),
    )
    .unwrap();
    let mut first_buffer = Vec::new();
    let mut second_buffer = Vec::new();
    write_session_control_envelope(&mut first_buffer, &envelope).unwrap();
    write_session_control_envelope(&mut second_buffer, &envelope).unwrap();
    let mut replay_window = nekolink_protocol::SessionReplayWindow::default();

    let opened: TransferDecision = read_session_control_payload_once(
        &mut Cursor::new(first_buffer),
        &keys,
        &mut replay_window,
    )
    .unwrap();
    let error = read_session_control_payload_once::<TransferDecision>(
        &mut Cursor::new(second_buffer),
        &keys,
        &mut replay_window,
    )
    .unwrap_err();

    assert_eq!(opened, TransferDecision::decline("busy"));
    assert!(error.to_string().contains("replayed session frame"));
}

#[test]
fn encrypted_session_control_payload_kind_reader_rejects_replayed_frame() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        10,
    )
    .unwrap();
    let envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:control-2",
        &keys,
        header,
        MessageKind::FileDecline,
        &TransferDecision::decline("busy"),
    )
    .unwrap();
    let mut first_buffer = Vec::new();
    let mut second_buffer = Vec::new();
    write_session_control_envelope(&mut first_buffer, &envelope).unwrap();
    write_session_control_envelope(&mut second_buffer, &envelope).unwrap();
    let mut replay_window = nekolink_protocol::SessionReplayWindow::default();

    let opened: TransferDecision = read_session_control_payload_kind_once(
        &mut Cursor::new(first_buffer),
        &keys,
        &mut replay_window,
        MessageKind::FileDecline,
    )
    .unwrap();
    let error = read_session_control_payload_kind_once::<TransferDecision>(
        &mut Cursor::new(second_buffer),
        &keys,
        &mut replay_window,
        MessageKind::FileDecline,
    )
    .unwrap_err();

    assert_eq!(opened, TransferDecision::decline("busy"));
    assert!(error.to_string().contains("replayed session frame"));
}

#[test]
fn encrypted_session_control_payload_writer_seals_transfer_offer() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        11,
    )
    .unwrap();
    let offer = TransferOffer::new(
        "transfer-1",
        "drop",
        vec![TransferOfferFile {
            manifest_path: "drop/sample.txt".to_string(),
            size: 11,
            sha256: "abc123".to_string(),
        }],
    );
    let mut buffer = Vec::new();

    write_session_control_payload(
        &mut buffer,
        "session-1",
        "session-1:control-3",
        &keys,
        header,
        MessageKind::FileOffer,
        &offer,
    )
    .unwrap();
    let opened: TransferOffer =
        read_session_control_payload(&mut Cursor::new(buffer), &keys).unwrap();

    assert_eq!(opened, offer);
}

#[test]
fn encrypted_session_control_payload_reader_checks_inner_kind() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        12,
    )
    .unwrap();
    let mut buffer = Vec::new();
    write_session_control_payload(
        &mut buffer,
        "session-1",
        "session-1:control-4",
        &keys,
        header,
        MessageKind::FileDecline,
        &TransferDecision::decline("busy"),
    )
    .unwrap();

    let error = read_session_control_payload_kind::<TransferOffer>(
        &mut Cursor::new(buffer),
        &keys,
        MessageKind::FileOffer,
    )
    .unwrap_err();

    assert!(error
        .to_string()
        .contains("unexpected encrypted control kind"));
}

#[test]
fn encrypted_session_control_payload_reader_rejects_tampered_envelope_aad() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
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
        "session-1:control-2",
        &keys,
        header,
        MessageKind::FileDecline,
        &TransferDecision::decline("busy"),
    )
    .unwrap();
    envelope.message_id = "session-1:control-tampered".to_string();
    let mut buffer = Vec::new();
    write_json_frame(&mut buffer, &envelope).unwrap();

    let error = read_session_control_payload::<TransferDecision>(&mut Cursor::new(buffer), &keys)
        .unwrap_err();

    assert!(error.to_string().contains("failed to open session payload"));
}
