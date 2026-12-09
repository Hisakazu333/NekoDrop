//! Framed file streaming and control IO shared by the TCP and iroh transports.
//! The public `nekodrop_network::tcp_file::*` surface is re-exported unchanged from
//! the submodules below; frame codecs and limits stay centralized in `codec`.

mod codec;
mod control;
mod encrypted_receive;
mod encrypted_send;
mod handshake;
mod receive;
mod resume;
mod send;
mod session_control;

use codec::*;
pub use control::*;
pub use encrypted_receive::*;
pub use encrypted_send::*;
pub use handshake::*;
pub use receive::*;
use resume::*;
pub use send::*;
pub use session_control::*;

use std::collections::HashMap;
use std::fs::File;
use std::io::{ErrorKind, Read, Seek, SeekFrom, Write};
use std::net::{TcpListener, TcpStream};
use std::path::Path;

pub use nekolink_protocol::{
    DeviceHello, EncryptedFileFrame, EncryptedFileFrameHeader, EncryptedSessionPayload,
    PairingDecisionPayload, PairingRequestPayload, SessionHelloPayload, SessionReadyPayload,
    SignedSessionIdentityBinding, TransferCompletePayload, TransferDecision, TransferOffer,
    TransferOfferFile, TransferResumeFile, VerifiedSessionHandshake,
};

use nekodrop_core::{NekoDropError, NekoDropResult};
use nekolink_protocol::{
    Capability, Envelope, ErrorCode, MessageKind, ProtocolError, SessionFrameKind,
    SessionKeyMaterial, SessionTrafficCounters,
};
use serde::{Deserialize, Serialize};

const COPY_BUFFER_SIZE: usize = 64 * 1024;
const MAX_JSON_FRAME_SIZE: usize = 8 * 1024 * 1024;
const MAX_FILE_FRAME_COUNT: u32 = 10_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileFrameHeader {
    pub manifest_path: String,
    pub size: u64,
    pub sha256: String,
    #[serde(default, skip_serializing_if = "is_zero")]
    pub offset: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferProgress {
    pub manifest_path: String,
    pub file_index: usize,
    pub file_count: usize,
    pub file_bytes_transferred: u64,
    pub file_size: u64,
    pub bytes_transferred: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SentFileFrame {
    pub manifest_path: String,
    pub bytes_sent: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutgoingFileFrame {
    pub manifest_path: String,
    pub file_path: std::path::PathBuf,
    pub sha256: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncomingControlFrame {
    DeviceHello(DeviceHello),
    SessionHello(SessionHelloPayload),
    FileOffer(TransferOffer),
    PairingRequest(PairingRequestPayload),
}

impl OutgoingFileFrame {
    pub fn new(
        manifest_path: impl Into<String>,
        file_path: impl Into<std::path::PathBuf>,
        sha256: impl Into<String>,
    ) -> Self {
        Self {
            manifest_path: manifest_path.into(),
            file_path: file_path.into(),
            sha256: sha256.into(),
        }
    }
}

fn is_zero(value: &u64) -> bool {
    *value == 0
}

#[cfg(test)]
mod tests;
