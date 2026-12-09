//! Active session control channel replay and kind checks.

use super::*;

#[test]
fn active_session_control_rejects_replayed_encrypted_decision() {
    let mut session = ActiveSessionControl {
        session_id: "session-1".to_string(),
        cipher: nekolink_protocol::SESSION_CIPHER_XCHACHA20POLY1305.to_string(),
        keys: SessionKeyMaterial {
            send_key: [23_u8; nekolink_protocol::SESSION_TRAFFIC_KEY_LEN],
            receive_key: [23_u8; nekolink_protocol::SESSION_TRAFFIC_KEY_LEN],
        },
        counters: SessionTrafficCounters::default(),
        receive_window: SessionReplayWindow::default(),
        message_counter: 0,
        peer_identity: test_identity("neko-device-peer", "Peer"),
    };
    let header = nekolink_protocol::SessionTrafficFrameHeader::new(
        nekolink_protocol::SESSION_CIPHER_XCHACHA20POLY1305,
        nekolink_protocol::SessionFrameKind::Control,
        nekolink_protocol::SessionFrameDirection::Send,
        7,
    )
    .unwrap();
    let envelope = nekolink_protocol::EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:decision-1",
        &session.keys,
        header,
        nekolink_protocol::MessageKind::FileAccept,
        &TransferDecision::accept(),
    )
    .unwrap();
    let mut first_buffer = Vec::new();
    let mut second_buffer = Vec::new();
    nekodrop_network::write_session_control_envelope(&mut first_buffer, &envelope).unwrap();
    nekodrop_network::write_session_control_envelope(&mut second_buffer, &envelope).unwrap();

    assert_eq!(
        session
            .read_transfer_decision(&mut std::io::Cursor::new(first_buffer))
            .unwrap(),
        TransferDecision::accept()
    );
    let error = session
        .read_transfer_decision(&mut std::io::Cursor::new(second_buffer))
        .unwrap_err();

    assert!(error.to_string().contains("replayed session frame"));
}

#[test]
fn active_session_control_rejects_replayed_encrypted_offer() {
    let mut session = ActiveSessionControl {
        session_id: "session-1".to_string(),
        cipher: nekolink_protocol::SESSION_CIPHER_XCHACHA20POLY1305.to_string(),
        keys: SessionKeyMaterial {
            send_key: [23_u8; nekolink_protocol::SESSION_TRAFFIC_KEY_LEN],
            receive_key: [23_u8; nekolink_protocol::SESSION_TRAFFIC_KEY_LEN],
        },
        counters: SessionTrafficCounters::default(),
        receive_window: SessionReplayWindow::default(),
        message_counter: 0,
        peer_identity: test_identity("neko-device-peer", "Peer"),
    };
    let offer = TransferOffer::new(
        "transfer-1",
        "drop",
        vec![TransferOfferFile {
            manifest_path: "drop/sample.txt".to_string(),
            size: 5,
            sha256: "abc123".to_string(),
        }],
    );
    let header = nekolink_protocol::SessionTrafficFrameHeader::new(
        nekolink_protocol::SESSION_CIPHER_XCHACHA20POLY1305,
        nekolink_protocol::SessionFrameKind::Control,
        nekolink_protocol::SessionFrameDirection::Send,
        6,
    )
    .unwrap();
    let envelope = nekolink_protocol::EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:offer-1",
        &session.keys,
        header,
        nekolink_protocol::MessageKind::FileOffer,
        &offer,
    )
    .unwrap();
    let mut first_buffer = Vec::new();
    let mut second_buffer = Vec::new();
    nekodrop_network::write_session_control_envelope(&mut first_buffer, &envelope).unwrap();
    nekodrop_network::write_session_control_envelope(&mut second_buffer, &envelope).unwrap();

    assert_eq!(
        session
            .read_transfer_offer(&mut std::io::Cursor::new(first_buffer))
            .unwrap(),
        offer
    );
    let error = session
        .read_transfer_offer(&mut std::io::Cursor::new(second_buffer))
        .unwrap_err();

    assert!(error.to_string().contains("replayed session frame"));
}

#[test]
fn active_session_control_rejects_unexpected_encrypted_decision_kind() {
    let mut session = ActiveSessionControl {
        session_id: "session-1".to_string(),
        cipher: nekolink_protocol::SESSION_CIPHER_XCHACHA20POLY1305.to_string(),
        keys: SessionKeyMaterial {
            send_key: [23_u8; nekolink_protocol::SESSION_TRAFFIC_KEY_LEN],
            receive_key: [23_u8; nekolink_protocol::SESSION_TRAFFIC_KEY_LEN],
        },
        counters: SessionTrafficCounters::default(),
        receive_window: SessionReplayWindow::default(),
        message_counter: 0,
        peer_identity: test_identity("neko-device-peer", "Peer"),
    };
    let header = nekolink_protocol::SessionTrafficFrameHeader::new(
        nekolink_protocol::SESSION_CIPHER_XCHACHA20POLY1305,
        nekolink_protocol::SessionFrameKind::Control,
        nekolink_protocol::SessionFrameDirection::Send,
        8,
    )
    .unwrap();
    let envelope = nekolink_protocol::EncryptedSessionPayload::seal_control(
        "session-1",
        "session-1:decision-2",
        &session.keys,
        header,
        nekolink_protocol::MessageKind::FileOffer,
        &TransferDecision::accept(),
    )
    .unwrap();
    let mut buffer = Vec::new();
    nekodrop_network::write_session_control_envelope(&mut buffer, &envelope).unwrap();

    let error = session
        .read_transfer_decision(&mut std::io::Cursor::new(buffer))
        .unwrap_err();

    assert!(error
        .to_string()
        .contains("unexpected encrypted transfer decision kind"));
}
