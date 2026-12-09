//! Encrypted session transfer offer and decision helper tests, including replay rejection.

use super::*;

#[test]
fn session_transfer_offer_helpers_use_encrypted_control_frames() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        13,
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

    write_session_transfer_offer(
        &mut buffer,
        "session-1",
        "session-1:offer-1",
        &keys,
        header,
        &offer,
    )
    .unwrap();
    let received = read_session_transfer_offer(&mut Cursor::new(buffer), &keys).unwrap();

    assert_eq!(received, offer);
}

#[test]
fn session_transfer_offer_once_helper_rejects_replayed_frame() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        14,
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
    let envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:offer-2",
        &keys,
        header,
        MessageKind::FileOffer,
        &offer,
    )
    .unwrap();
    let mut first_buffer = Vec::new();
    let mut second_buffer = Vec::new();
    write_session_control_envelope(&mut first_buffer, &envelope).unwrap();
    write_session_control_envelope(&mut second_buffer, &envelope).unwrap();
    let mut replay_window = nekolink_protocol::SessionReplayWindow::default();

    assert_eq!(
        read_session_transfer_offer_once(
            &mut Cursor::new(first_buffer),
            &keys,
            &mut replay_window,
        )
        .unwrap(),
        offer
    );
    let error = read_session_transfer_offer_once(
        &mut Cursor::new(second_buffer),
        &keys,
        &mut replay_window,
    )
    .unwrap_err();

    assert!(error.to_string().contains("replayed session frame"));
}

#[test]
fn session_transfer_decision_helpers_use_encrypted_control_frames() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let accept_header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        14,
    )
    .unwrap();
    let decline_header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        15,
    )
    .unwrap();
    let mut accepted_buffer = Vec::new();
    let mut declined_buffer = Vec::new();

    write_session_transfer_decision(
        &mut accepted_buffer,
        "session-1",
        "session-1:accept-1",
        &keys,
        accept_header,
        &TransferDecision::accept(),
    )
    .unwrap();
    write_session_transfer_decision(
        &mut declined_buffer,
        "session-1",
        "session-1:decline-1",
        &keys,
        decline_header,
        &TransferDecision::decline("busy"),
    )
    .unwrap();

    assert_eq!(
        read_session_transfer_decision(&mut Cursor::new(accepted_buffer), &keys).unwrap(),
        TransferDecision::accept()
    );
    assert_eq!(
        read_session_transfer_decision(&mut Cursor::new(declined_buffer), &keys).unwrap(),
        TransferDecision::decline("busy")
    );
}

#[test]
fn session_transfer_decision_once_helper_rejects_replayed_frame() {
    let keys = SessionKeyMaterial {
        send_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [23_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        16,
    )
    .unwrap();
    let envelope = EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:accept-2",
        &keys,
        header,
        MessageKind::FileAccept,
        &TransferDecision::accept(),
    )
    .unwrap();
    let mut first_buffer = Vec::new();
    let mut second_buffer = Vec::new();
    write_session_control_envelope(&mut first_buffer, &envelope).unwrap();
    write_session_control_envelope(&mut second_buffer, &envelope).unwrap();
    let mut replay_window = nekolink_protocol::SessionReplayWindow::default();

    assert_eq!(
        read_session_transfer_decision_once(
            &mut Cursor::new(first_buffer),
            &keys,
            &mut replay_window,
        )
        .unwrap(),
        TransferDecision::accept()
    );
    let error = read_session_transfer_decision_once(
        &mut Cursor::new(second_buffer),
        &keys,
        &mut replay_window,
    )
    .unwrap_err();

    assert!(error.to_string().contains("replayed session frame"));
}
