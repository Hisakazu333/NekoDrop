//! Plain control frame round trips and JSON frame size/peer-close limits.

use super::*;

#[test]
fn transfer_offer_round_trips_through_nekolink_envelope() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let offer = TransferOffer::new(
        "transfer-1",
        "drop",
        vec![TransferOfferFile {
            manifest_path: "drop/sample.txt".to_string(),
            size: 11,
            sha256: "abc123".to_string(),
        }],
    );

    let receiver = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        read_transfer_offer(&mut stream).unwrap()
    });

    let mut stream = TcpStream::connect(address).unwrap();
    write_transfer_offer(&mut stream, &offer).unwrap();
    let received = receiver.join().unwrap();

    assert_eq!(received, offer);
}

#[test]
fn large_transfer_offer_round_trips_under_control_frame_limit() {
    let files = (0..5_000)
        .map(|index| TransferOfferFile {
            manifest_path: format!(
                "drop/album-{}/disc-{}/track-{:04}-sample-audio-file.m4a",
                index / 100,
                index / 10,
                index
            ),
            size: 128 * 1024 * 1024,
            sha256: "a".repeat(64),
        })
        .collect::<Vec<_>>();
    let offer = TransferOffer::new("transfer-large-folder", "drop", files);
    let mut buffer = Vec::new();

    write_transfer_offer(&mut buffer, &offer).unwrap();
    let received = read_transfer_offer(&mut Cursor::new(buffer)).unwrap();

    assert_eq!(received, offer);
}

#[test]
fn json_frame_writer_rejects_control_payload_over_limit() {
    let payload = serde_json::json!({
        "blob": "x".repeat(MAX_JSON_FRAME_SIZE)
    });
    let mut buffer = Vec::new();

    let error = write_json_frame(&mut buffer, &payload).unwrap_err();

    assert!(error
        .to_string()
        .contains("JSON frame exceeds maximum size"));
}

#[test]
fn json_frame_reader_rejects_declared_control_payload_over_limit() {
    let mut buffer = Vec::new();
    buffer.extend_from_slice(&((MAX_JSON_FRAME_SIZE + 1) as u32).to_be_bytes());

    let error = read_json_frame::<serde_json::Value>(&mut Cursor::new(buffer)).unwrap_err();

    assert!(error.to_string().contains("invalid JSON frame length"));
}

#[test]
fn json_frame_reader_reports_peer_close_before_frame_length() {
    let error = read_json_frame::<serde_json::Value>(&mut Cursor::new(Vec::new())).unwrap_err();

    assert!(error
        .to_string()
        .contains("peer closed connection before sending JSON frame length"));
}

#[test]
fn json_frame_reader_reports_peer_close_during_payload() {
    let mut buffer = Vec::new();
    buffer.extend_from_slice(&4_u32.to_be_bytes());
    buffer.extend_from_slice(b"{}");

    let error = read_json_frame::<serde_json::Value>(&mut Cursor::new(buffer)).unwrap_err();

    assert!(error
        .to_string()
        .contains("peer closed connection while sending JSON frame payload"));
}

#[test]
fn transfer_decision_round_trips_through_nekolink_envelope() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let receiver = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        read_transfer_decision(&mut stream).unwrap()
    });

    let mut stream = TcpStream::connect(address).unwrap();
    write_transfer_decision(&mut stream, &TransferDecision::decline("no")).unwrap();
    let received = receiver.join().unwrap();

    assert_eq!(received, TransferDecision::decline("no"));
}

#[test]
fn pairing_request_round_trips_through_nekolink_envelope() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let signing_key = nekolink_protocol::DeviceIdentitySigningKey::from_seed([21_u8; 32]);
    let public_key = signing_key.public_key();
    let request = PairingRequestPayload {
        request_id: "pairing-1".to_string(),
        device_id: "neko-device-local".to_string(),
        device_name: "Local Mac".to_string(),
        platform: "macos".to_string(),
        public_key: public_key.public_key,
        public_key_fingerprint: public_key.fingerprint,
        pairing_code: "ABC-123".to_string(),
        listen_port: 45821,
    };

    let receiver = thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let received = read_incoming_control_frame(&mut stream).unwrap();
        write_pairing_decision(&mut stream, "pairing-1", &PairingDecisionPayload::accept())
            .unwrap();
        received
    });

    let mut stream = TcpStream::connect(address).unwrap();
    write_pairing_request(&mut stream, &request).unwrap();
    let decision = read_pairing_decision(&mut stream).unwrap();
    let received = receiver.join().unwrap();

    assert_eq!(decision, PairingDecisionPayload::accept());
    assert_eq!(received, IncomingControlFrame::PairingRequest(request));
}
