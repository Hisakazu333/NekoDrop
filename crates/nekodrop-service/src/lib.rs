//! Transfer orchestration: planning, sending, receiving, session setup, bundle
//! staging, pacing and text snippet staging. The public API is re-exported from
//! the workflow modules below and is unchanged.

mod bundle_staging;
mod offer_acceptance;
mod pacing;
mod receive;
mod send;
mod session;
mod text_snippet;
mod transfer_plan;

pub use bundle_staging::*;
use offer_acceptance::*;
pub use pacing::*;
pub use receive::*;
pub use send::*;
use session::*;
pub use text_snippet::*;
pub use transfer_plan::*;

use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use nekodrop_core::{NekoDropError, NekoDropResult};
use nekodrop_network::{
    connect_endpoint, read_incoming_control_frame, read_pairing_decision,
    read_session_identity_binding, read_session_transfer_complete_once,
    read_session_transfer_decision_once, read_session_transfer_offer_once, read_transfer_decision,
    read_verified_session_ready, receive_encrypted_file_frames_with_expected_count,
    receive_file_frames_with_expected_count, send_encrypted_file_frames_with_resume_and_cancel,
    send_file_frames_with_resume_and_cancel, write_pairing_decision, write_pairing_request,
    write_session_hello, write_session_identity_binding, write_session_ready,
    write_session_transfer_complete, write_session_transfer_decision, write_session_transfer_offer,
    write_transfer_decision_for_transfer, write_transfer_offer, ConnectionTicket, Endpoint,
    IncomingControlFrame, OutgoingFileFrame, PairingDecisionPayload, PairingRequestPayload,
    SentFileFrame, SignedSessionIdentityBinding, TransferCompletePayload, TransferDecision,
    TransferOffer, TransferOfferFile, TransferProgress, TransferResumeFile, TransportStream,
    TCP_IO_DECISION_TIMEOUT, TCP_IO_STALL_TIMEOUT,
};
use nekodrop_storage::{
    build_resume_plan_for_files, check_receive_space, create_source_plan_from_paths,
    create_source_plan_from_paths_with_progress, safe_join_receive_path, stage_bundle_directory,
    write_received_file_with_resume_and_cancel, BundleImportPolicy, ReceivedFile,
    ResumeExpectedFile, ResumePlan, StagedBundle,
};
use nekolink_protocol::{
    default_session_cipher_preference, BundleType, Capability, DeviceIdentity, ProtocolError,
    SessionEphemeralKeyPair, SessionFrameKind, SessionHelloPayload, SessionIdentityBinding,
    SessionKeyMaterial, SessionReadyPayload, SessionReplayWindow, SessionTrafficCounters,
    SessionTrafficFrameHeader, VerifiedSessionHandshake,
};

pub use nekodrop_storage::{
    TransferPlanScanPhase, TransferPlanScanProgress, TransferSourceFile, TransferSourcePlan,
};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferSendReport {
    pub plan: TransferSourcePlan,
    pub sent_files: Vec<SentFileFrame>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransferReceiveReport {
    pub transfer_id: String,
    pub root_name: String,
    pub security_mode: TransferSecurityMode,
    pub sender_device_id: Option<String>,
    pub sender_device_name: Option<String>,
    pub sender_public_key_fingerprint: Option<String>,
    pub files: Vec<ReceivedFile>,
    pub bundle: Option<ReceivedBundleReport>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferSecurityMode {
    LegacyPlain,
    EncryptedSession,
    AuthenticatedEncryptedSession,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReceivedBundleStagingBlockReason {
    LegacyPlain,
    SensitiveBundleRequiresAuthenticatedSession,
}

impl ReceivedBundleStagingBlockReason {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::LegacyPlain => "legacy_plain",
            Self::SensitiveBundleRequiresAuthenticatedSession => {
                "sensitive_bundle_requires_authenticated_session"
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReceivedBundleReport {
    pub bundle_id: String,
    pub bundle_type: BundleType,
    pub display_name: String,
    pub source_app: String,
    pub file_count: usize,
    pub total_bytes: u64,
    pub staging_path: PathBuf,
    pub import_allowed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferProgressEvent {
    AwaitingApproval {
        root_name: String,
        file_count: usize,
        total_bytes: u64,
    },
    Sending(TransferProgress),
    Receiving(TransferProgress),
    Verifying {
        manifest_path: String,
        bytes_transferred: u64,
        total_bytes: u64,
    },
}

// 会话报告为瞬态值，直接内联负载避免 Box 分配；变体大小差异可接受。
#[allow(clippy::large_enum_variant)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IncomingSessionReport {
    Transfer(TransferReceiveReport),
    Pairing(PairingDecisionPayload),
}

#[cfg(test)]
mod tests;
