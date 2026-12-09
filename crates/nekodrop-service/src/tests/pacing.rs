//! Send throttle math and loopback pacing.

use super::*;

#[test]
fn throttle_math_holds_the_rate() {
    // 1 MB/s 限速：窗口内 256KiB 已耗 0.2s → 允许 0.25s，还需睡 0.05s
    let sleep = throttle_sleep_ns(1024 * 1024, 256 * 1024, 200_000_000).unwrap();
    assert_eq!(sleep, 50_000_000, "got {sleep}");
    // 需要等更久时被单次封顶（保证取消响应）
    let capped_case = throttle_sleep_ns(1024 * 1024, 256 * 1024, 0).unwrap();
    assert_eq!(capped_case, SEND_PACER_MAX_SLEEP_NS);
    // 未超速不睡
    assert_eq!(
        throttle_sleep_ns(1024 * 1024, 100 * 1024, 100_000_000),
        None
    );
    // 不限速 / 零字节不睡
    assert_eq!(throttle_sleep_ns(0, 999_999, 1), None);
    assert_eq!(throttle_sleep_ns(1024, 0, 1), None);
    // 单次睡眠封顶 100ms（保证取消响应）
    let capped = throttle_sleep_ns(1, 1024 * 1024, 0).unwrap();
    assert_eq!(capped, SEND_PACER_MAX_SLEEP_NS);
}

#[test]
fn send_paths_respects_throttle_on_loopback() {
    // 回环实测：512KB 数据限 512KB/s，至少应耗约 1 秒（下限放宽到 0.6s 抗 CI 抖动）
    let dir = std::env::temp_dir().join(format!("nekodrop-throttle-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let payload = dir.join("payload.bin");
    std::fs::write(&payload, vec![7_u8; 512 * 1024]).unwrap();
    let receive_dir = dir.join("recv");
    std::fs::create_dir_all(&receive_dir).unwrap();

    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        accept_transfer(&listener, &receive_dir).unwrap();
    });

    let mut pacer = SendPacer::from_kbps(512);
    let started = Instant::now();
    let report = send_paths_with_progress(
        &Endpoint::tcp(addr.ip().to_string(), addr.port()),
        &[payload],
        |event| {
            if let TransferProgressEvent::Sending(progress) = event {
                pacer.observe(progress.bytes_transferred);
            }
        },
    )
    .unwrap();
    assert_eq!(report.sent_files.len(), 1);
    let elapsed = started.elapsed();
    server.join().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        elapsed >= Duration::from_millis(600),
        "throttled transfer finished too fast: {elapsed:?}"
    );
}
