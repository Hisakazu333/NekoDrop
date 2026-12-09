//! Plain file frame streaming over loopback TCP, resume offsets and frame count limits.

use super::*;

#[test]
fn sends_and_receives_real_file_over_loopback_tcp() {
    let dir = unique_temp_dir("tcp-loopback");
    let source_dir = dir.join("source");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(&source_dir).unwrap();
    fs::create_dir_all(&receive_dir).unwrap();
    let source_file = source_dir.join("sample.txt");
    fs::write(&source_file, b"real tcp transfer").unwrap();
    let checksum = sha256_file(&source_file).unwrap().value;
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        move || {
            accept_one_file_frame(&listener, |header, stream| {
                write_received_file(
                    &receive_dir,
                    &header.manifest_path,
                    header.size,
                    &header.sha256,
                    stream,
                )
            })
        }
    });

    let mut stream = TcpStream::connect(address).unwrap();
    let sent =
        send_single_file_frame(&mut stream, "incoming/sample.txt", &source_file, checksum).unwrap();

    let received = receiver.join().unwrap().unwrap();

    assert_eq!(sent.bytes_sent, 17);
    assert!(received.verified);
    assert_eq!(
        fs::read_to_string(receive_dir.join("incoming/sample.txt")).unwrap(),
        "real tcp transfer"
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sends_and_receives_manifest_files_over_one_loopback_tcp_connection() {
    let dir = unique_temp_dir("tcp-manifest-loopback");
    let source_root = dir.join("source").join("drop");
    let receive_dir = dir.join("receive");
    fs::create_dir_all(source_root.join("nested")).unwrap();
    fs::create_dir_all(&receive_dir).unwrap();
    fs::write(source_root.join("nested").join("one.txt"), b"one").unwrap();
    fs::write(source_root.join("two.txt"), b"two").unwrap();

    let plan = create_source_plan_from_paths(&[source_root]).unwrap();
    let outgoing = plan
        .files
        .iter()
        .map(|file| {
            OutgoingFileFrame::new(
                file.manifest_path.clone(),
                file.source_path.clone(),
                file.sha256.clone(),
            )
        })
        .collect::<Vec<_>>();
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();

    let receiver = thread::spawn({
        let receive_dir = receive_dir.clone();
        move || {
            accept_file_frames(&listener, |header, stream| {
                write_received_file(
                    &receive_dir,
                    &header.manifest_path,
                    header.size,
                    &header.sha256,
                    stream,
                )
            })
        }
    });

    let mut stream = TcpStream::connect(address).unwrap();
    let sent = send_file_frames(&mut stream, &outgoing).unwrap();
    let received = receiver.join().unwrap().unwrap();

    assert_eq!(sent.len(), 2);
    assert_eq!(received.len(), 2);
    assert_eq!(
        fs::read_to_string(receive_dir.join("drop/nested/one.txt")).unwrap(),
        "one"
    );
    assert_eq!(
        fs::read_to_string(receive_dir.join("drop/two.txt")).unwrap(),
        "two"
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn sends_resumed_file_frames_from_offset() {
    let dir = unique_temp_dir("tcp-resume-offset");
    let file = dir.join("sample.txt");
    fs::write(&file, b"hello world").unwrap();
    let outgoing = vec![OutgoingFileFrame::new(
        "sample.txt",
        file,
        "sha256-placeholder",
    )];
    let resume_files = vec![TransferResumeFile::new("sample.txt", 6).unwrap()];
    let mut stream = Cursor::new(Vec::new());
    let mut progress = Vec::new();

    let sent = send_file_frames_with_resume_and_cancel(
        &mut stream,
        &outgoing,
        11,
        &resume_files,
        |event| progress.push(event),
        || false,
    )
    .unwrap();

    assert_eq!(sent[0].bytes_sent, 5);
    stream.set_position(0);
    let received = receive_file_frames(&mut stream, |header, stream| {
        assert_eq!(header.manifest_path, "sample.txt");
        assert_eq!(header.size, 11);
        assert_eq!(header.offset, 6);
        let mut payload = vec![0_u8; (header.size - header.offset) as usize];
        stream.read_exact(&mut payload).unwrap();
        Ok(payload)
    })
    .unwrap();

    assert_eq!(received, vec![b"world".to_vec()]);
    assert_eq!(
        progress.last().map(|event| event.bytes_transferred),
        Some(11)
    );

    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn receive_file_frames_rejects_declared_count_over_limit() {
    let mut stream = Cursor::new((MAX_FILE_FRAME_COUNT + 1).to_be_bytes().to_vec());

    let error = receive_file_frames(&mut stream, |_, _| -> NekoDropResult<()> {
        panic!("count validation should happen before reading file headers");
    })
    .unwrap_err();

    assert!(error
        .to_string()
        .contains("file frame count exceeds maximum"));
}

#[test]
fn receive_file_frames_rejects_count_that_differs_from_expected_count() {
    let mut stream = Cursor::new(2_u32.to_be_bytes().to_vec());

    let error = receive_file_frames_with_expected_count(&mut stream, 1, |_, _| Ok(())).unwrap_err();

    assert!(error.to_string().contains("file frame count mismatch"));
}
