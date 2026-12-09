//! Session traffic frame headers, counters, replay window and nonces.

use super::*;

#[test]
fn allocates_directional_session_traffic_frame_headers() {
    let mut counters = SessionTrafficCounters::default();

    let first = counters
        .next_send_header(SESSION_CIPHER_XCHACHA20POLY1305, SessionFrameKind::Control)
        .unwrap();
    let second = counters
        .next_send_header(SESSION_CIPHER_XCHACHA20POLY1305, SessionFrameKind::File)
        .unwrap();
    let receive = counters
        .next_receive_header(SESSION_CIPHER_XCHACHA20POLY1305, SessionFrameKind::Control)
        .unwrap();

    assert_eq!(first.direction, SessionFrameDirection::Send);
    assert_eq!(first.kind, SessionFrameKind::Control);
    assert_eq!(first.counter, 0);
    assert_eq!(first.nonce.len(), SESSION_XCHACHA20POLY1305_NONCE_LEN);
    assert_eq!(second.direction, SessionFrameDirection::Send);
    assert_eq!(second.kind, SessionFrameKind::File);
    assert_eq!(second.counter, 1);
    assert_eq!(receive.direction, SessionFrameDirection::Receive);
    assert_eq!(receive.counter, 0);
    assert_eq!(first.cipher, SESSION_CIPHER_XCHACHA20POLY1305);
    assert_ne!(first.nonce, second.nonce);
    assert_eq!(first.nonce, receive.nonce);
}

#[test]
fn rejects_session_traffic_counter_overflow() {
    let mut counters = SessionTrafficCounters::new(u64::MAX, 0);

    let error = counters
        .next_send_header(SESSION_CIPHER_XCHACHA20POLY1305, SessionFrameKind::Control)
        .unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("counter exhausted"));
}

#[test]
fn session_replay_window_rejects_duplicate_receive_counters() {
    let mut window = SessionReplayWindow::default();
    let header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Receive,
        7,
    )
    .unwrap();

    window.accept(&header).unwrap();
    let error = window.accept(&header).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("replayed session frame"));
}

#[test]
fn session_replay_window_rejects_counters_older_than_window() {
    let mut window = SessionReplayWindow::with_window_size(4).unwrap();
    for counter in 0..=4 {
        let header = SessionTrafficFrameHeader::new(
            SESSION_CIPHER_XCHACHA20POLY1305,
            SessionFrameKind::Control,
            SessionFrameDirection::Receive,
            counter,
        )
        .unwrap();
        window.accept(&header).unwrap();
    }

    let old_header = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Receive,
        0,
    )
    .unwrap();
    let error = window.accept(&old_header).unwrap_err();

    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("outside replay window"));
}

#[test]
fn builds_session_traffic_nonce_for_negotiated_cipher() {
    let xchacha = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_XCHACHA20POLY1305,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        7,
    )
    .unwrap();
    let aes = SessionTrafficFrameHeader::new(
        SESSION_CIPHER_AES256GCM,
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        7,
    )
    .unwrap();

    assert_eq!(xchacha.nonce.len(), SESSION_XCHACHA20POLY1305_NONCE_LEN);
    assert_eq!(aes.nonce.len(), SESSION_AES256GCM_NONCE_LEN);
    assert_ne!(xchacha.nonce, aes.nonce);

    let error = SessionTrafficFrameHeader::new(
        "rot13",
        SessionFrameKind::Control,
        SessionFrameDirection::Send,
        7,
    )
    .unwrap_err();
    assert_eq!(error.code, ErrorCode::InvalidPayload);
    assert!(error.message.contains("unsupported session cipher"));
}
