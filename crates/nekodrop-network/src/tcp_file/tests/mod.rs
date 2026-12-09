//! tcp_file regression tests grouped by framing, streaming and control concern.

use std::fs;
use std::io::{Cursor, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::thread;

use nekodrop_storage::{create_source_plan_from_paths, sha256_file, write_received_file};
use nekolink_protocol::{
    default_session_cipher_preference, Capability, DeviceIdentity, DeviceIdentitySigningKey,
    DeviceKind, MessageKind, PlatformKind, SessionFrameDirection, SessionFrameKind,
    SessionHelloPayload, SessionIdentityBinding, SessionKeyMaterial, SessionReadyPayload,
    SessionTrafficFrameHeader, SignedSessionIdentityBinding, VerifiedSessionHandshake,
    SESSION_CIPHER_XCHACHA20POLY1305, SESSION_TRAFFIC_KEY_LEN,
};

use super::*;

fn unique_temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "nekodrop-{name}-{}-{:?}",
        std::process::id(),
        std::thread::current().id()
    ));
    fs::create_dir_all(&dir).unwrap();
    dir
}

mod control_frames;
mod encrypted_frames;
mod file_frames;
mod handshake;
mod session_control;
mod session_transfer;
