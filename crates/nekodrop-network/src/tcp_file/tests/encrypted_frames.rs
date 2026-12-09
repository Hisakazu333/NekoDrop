//! Encrypted file frame integrity: tampering, ordering, replay, truncation and size limits.

use super::*;

#[test]
fn encrypted_file_frames_round_trip_and_reject_tampered_chunk_header() {
    let dir = unique_temp_dir("tcp-encrypted-file-frame");
    let file = dir.join("sample.txt");
    fs::write(&file, b"hello encrypted file payload").unwrap();
    let outgoing = vec![OutgoingFileFrame::new(
        "drop/sample.txt",
        file,
        "sha256-placeholder",
    )];
    let keys = SessionKeyMaterial {
        send_key: [41_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [41_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let mut counters = nekolink_protocol::SessionTrafficCounters::default();
    let mut stream = Cursor::new(Vec::new());

    send_encrypted_file_frames_with_resume_and_cancel(
        &mut stream,
        "transfer-1",
        &outgoing,
        28,
        &[],
        &keys,
        &mut counters,
        SESSION_CIPHER_XCHACHA20POLY1305,
        |_| {},
        || false,
    )
    .unwrap();

    let payload = stream.into_inner();

    let received = receive_encrypted_file_frames_with_expected_count(
        &mut Cursor::new(payload.clone()),
        1,
        &keys,
        |header, reader| {
            let mut plaintext = Vec::new();
            reader.read_to_end(&mut plaintext).map_err(|error| {
                NekoDropError::Network(format!("failed to read encrypted file payload: {error}"))
            })?;
            Ok((header.clone(), plaintext))
        },
    )
    .unwrap();
    assert_eq!(received[0].0.manifest_path, "drop/sample.txt");
    assert_eq!(received[0].1, b"hello encrypted file payload");

    let mut tampered_payload = payload;
    let manifest_header_len =
        u32::from_be_bytes(tampered_payload[4..8].try_into().unwrap()) as usize;
    let encrypted_header_len_start = 8 + manifest_header_len;
    let encrypted_header_len = u32::from_be_bytes(
        tampered_payload[encrypted_header_len_start..encrypted_header_len_start + 4]
            .try_into()
            .unwrap(),
    ) as usize;
    let encrypted_header_start = encrypted_header_len_start + 4;
    let mut encrypted_header: nekolink_protocol::EncryptedFileFrameHeader = serde_json::from_slice(
        &tampered_payload[encrypted_header_start..encrypted_header_start + encrypted_header_len],
    )
    .unwrap();
    encrypted_header.transfer_id = "transfer-2".to_string();
    let tampered_header = serde_json::to_vec(&encrypted_header).unwrap();
    assert_eq!(tampered_header.len(), encrypted_header_len);
    tampered_payload[encrypted_header_start..encrypted_header_start + encrypted_header_len]
        .copy_from_slice(&tampered_header);

    let error = receive_encrypted_file_frames_with_expected_count(
        &mut Cursor::new(tampered_payload),
        1,
        &keys,
        |header, reader| {
            let mut plaintext = Vec::new();
            reader.read_to_end(&mut plaintext).map_err(|error| {
                NekoDropError::Network(format!("failed to read encrypted file payload: {error}"))
            })?;
            Ok((header.clone(), plaintext))
        },
    )
    .unwrap_err();

    assert!(error.to_string().contains("failed to open session payload"));

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_file_receive_exposes_streaming_reader() {
    struct CountingReader<R> {
        inner: R,
        bytes_read: std::rc::Rc<std::cell::Cell<usize>>,
    }

    impl<R: Read> Read for CountingReader<R> {
        fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
            let read = self.inner.read(buf)?;
            self.bytes_read.set(self.bytes_read.get() + read);
            Ok(read)
        }
    }

    let dir = unique_temp_dir("tcp-encrypted-file-streaming-reader");
    let file = dir.join("sample.bin");
    let payload = vec![b'a'; COPY_BUFFER_SIZE + 4096];
    fs::write(&file, &payload).unwrap();
    let outgoing = vec![OutgoingFileFrame::new(
        "drop/sample.bin",
        file,
        "sha256-placeholder",
    )];
    let keys = SessionKeyMaterial {
        send_key: [51_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [51_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let mut counters = nekolink_protocol::SessionTrafficCounters::default();
    let mut stream = Cursor::new(Vec::new());

    send_encrypted_file_frames_with_resume_and_cancel(
        &mut stream,
        "transfer-streaming",
        &outgoing,
        payload.len() as u64,
        &[],
        &keys,
        &mut counters,
        SESSION_CIPHER_XCHACHA20POLY1305,
        |_| {},
        || false,
    )
    .unwrap();

    let wire_payload = stream.into_inner();
    let total_wire_len = wire_payload.len();
    let bytes_read = std::rc::Rc::new(std::cell::Cell::new(0));
    let mut stream = CountingReader {
        inner: Cursor::new(wire_payload),
        bytes_read: bytes_read.clone(),
    };
    let first_read_len = receive_encrypted_file_frames_with_expected_count(
        &mut stream,
        1,
        &keys,
        |_, reader| {
            let consumed_before_plain_read = bytes_read.get();
            assert!(
                consumed_before_plain_read < total_wire_len,
                "encrypted file payload should not be fully consumed before receiver reads plaintext"
            );
            let mut first = [0_u8; 16];
            let read = reader.read(&mut first).unwrap();
            let mut rest = Vec::new();
            reader.read_to_end(&mut rest).unwrap();
            assert_eq!(read + rest.len(), payload.len());
            Ok(read)
        },
    )
    .unwrap();

    assert_eq!(first_read_len, vec![16]);

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn encrypted_file_frames_reject_out_of_order_chunk() {
    let keys = SessionKeyMaterial {
        send_key: [61_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [61_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let mut counters = nekolink_protocol::SessionTrafficCounters::default();
    let first = seal_encrypted_chunk(
        &keys,
        &mut counters,
        "transfer-order",
        "drop/sample.txt",
        0,
        b"one ",
    );
    let second = seal_encrypted_chunk(
        &keys,
        &mut counters,
        "transfer-order",
        "drop/sample.txt",
        4,
        b"two!",
    );
    let mut stream = Cursor::new(Vec::new());
    write_single_file_stream(&mut stream, "drop/sample.txt", 8, &[second, first]);

    let error = receive_encrypted_file_frames_with_expected_count(
        &mut stream,
        1,
        &keys,
        read_encrypted_payload_to_vec,
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("encrypted file frame offset mismatch"),
        "unexpected error: {error}"
    );
}

#[test]
fn encrypted_file_frames_reject_replayed_chunk() {
    let keys = SessionKeyMaterial {
        send_key: [62_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [62_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let mut counters = nekolink_protocol::SessionTrafficCounters::default();
    let first = seal_encrypted_chunk(
        &keys,
        &mut counters,
        "transfer-replay",
        "drop/sample.txt",
        0,
        b"one ",
    );
    let second = seal_encrypted_chunk(
        &keys,
        &mut counters,
        "transfer-replay",
        "drop/sample.txt",
        4,
        b"two!",
    );
    let mut stream = Cursor::new(Vec::new());
    write_single_file_stream(
        &mut stream,
        "drop/sample.txt",
        8,
        &[first.clone(), first, second],
    );

    let error = receive_encrypted_file_frames_with_expected_count(
        &mut stream,
        1,
        &keys,
        read_encrypted_payload_to_vec,
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("encrypted file frame offset mismatch"),
        "replayed frame must be rejected by offset sequencing: {error}"
    );
}

#[test]
fn encrypted_file_frames_reject_truncated_payload() {
    let keys = SessionKeyMaterial {
        send_key: [63_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [63_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let mut counters = nekolink_protocol::SessionTrafficCounters::default();
    let first = seal_encrypted_chunk(
        &keys,
        &mut counters,
        "transfer-truncated",
        "drop/sample.txt",
        0,
        b"one ",
    );
    let mut stream = Cursor::new(Vec::new());
    write_single_file_stream(&mut stream, "drop/sample.txt", 8, &[first]);

    let error =
        receive_encrypted_file_frames_with_expected_count(&mut stream, 1, &keys, |_, reader| {
            let mut chunk = [0_u8; 4];
            reader.read_exact(&mut chunk).map_err(|error| {
                NekoDropError::Network(format!("failed to read chunk: {error}"))
            })?;
            Ok(chunk.to_vec())
        })
        .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("failed to drain encrypted file payload"),
        "truncated stream must be caught before finish() succeeds: {error}"
    );
}

#[test]
fn encrypted_file_frames_reject_chunk_over_declared_size() {
    let keys = SessionKeyMaterial {
        send_key: [64_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [64_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let mut counters = nekolink_protocol::SessionTrafficCounters::default();
    let oversized = seal_encrypted_chunk(
        &keys,
        &mut counters,
        "transfer-oversize",
        "drop/sample.txt",
        0,
        b"12345678",
    );
    let mut stream = Cursor::new(Vec::new());
    write_single_file_stream(&mut stream, "drop/sample.txt", 4, &[oversized]);

    let error = receive_encrypted_file_frames_with_expected_count(
        &mut stream,
        1,
        &keys,
        read_encrypted_payload_to_vec,
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("encrypted file payload exceeds declared size"),
        "unexpected error: {error}"
    );
}

// 修正 auto-round-1 提交信息里的静态论断：finish() 的总长校验（本文件
// `encrypted file payload size mismatch` 分支）并非"在公开接收路径上不可达"。
// next_frame_offset 以外层 FileFrameHeader.offset 初始化且 read_header 不校验
// offset <= size：对端发 offset > size 的外层头时，drain 循环立即退出
// （load_next_plaintext_chunk 直接返回 false，read 返回 0），finish() 的
// 总长校验随即触发。该分支由恶意/损坏外层头经公开接收路径可达，此测试钉住它。
#[test]
fn encrypted_file_frames_reject_outer_header_offset_over_declared_size() {
    let keys = SessionKeyMaterial {
        send_key: [65_u8; SESSION_TRAFFIC_KEY_LEN],
        receive_key: [65_u8; SESSION_TRAFFIC_KEY_LEN],
    };
    let mut stream = Cursor::new(Vec::new());
    stream.write_all(&1_u32.to_be_bytes()).unwrap();
    write_header(
        &mut stream,
        &FileFrameHeader {
            manifest_path: "drop/sample.txt".to_string(),
            size: 8,
            sha256: "sha256-placeholder".to_string(),
            offset: 9,
        },
    )
    .unwrap();
    stream.set_position(0);

    let error = receive_encrypted_file_frames_with_expected_count(
        &mut stream,
        1,
        &keys,
        read_encrypted_payload_to_vec,
    )
    .unwrap_err();

    assert!(
        error
            .to_string()
            .contains("encrypted file payload size mismatch"),
        "outer header with offset > size must fail finish() on the public receive path: {error}"
    );
}

fn seal_encrypted_chunk(
    keys: &SessionKeyMaterial,
    counters: &mut nekolink_protocol::SessionTrafficCounters,
    transfer_id: &str,
    manifest_path: &str,
    offset: u64,
    plaintext: &[u8],
) -> EncryptedFileFrame {
    let traffic = counters
        .next_send_header(SESSION_CIPHER_XCHACHA20POLY1305, SessionFrameKind::File)
        .unwrap();
    let header = EncryptedFileFrameHeader::new(
        transfer_id,
        manifest_path,
        offset,
        plaintext.len() as u64,
        traffic,
    )
    .unwrap();
    EncryptedFileFrame::seal(keys, header, plaintext).unwrap()
}

fn write_single_file_stream(
    stream: &mut Cursor<Vec<u8>>,
    manifest_path: &str,
    size: u64,
    frames: &[EncryptedFileFrame],
) {
    stream.write_all(&1_u32.to_be_bytes()).unwrap();
    write_header(
        stream,
        &FileFrameHeader {
            manifest_path: manifest_path.to_string(),
            size,
            sha256: "sha256-placeholder".to_string(),
            offset: 0,
        },
    )
    .unwrap();
    for frame in frames {
        write_encrypted_file_frame(stream, frame).unwrap();
    }
    stream.set_position(0);
}

fn read_encrypted_payload_to_vec(
    _: &FileFrameHeader,
    reader: &mut dyn Read,
) -> NekoDropResult<Vec<u8>> {
    let mut plaintext = Vec::new();
    reader
        .read_to_end(&mut plaintext)
        .map_err(|error| NekoDropError::Network(format!("failed to read chunk: {error}")))?;
    Ok(plaintext)
}
