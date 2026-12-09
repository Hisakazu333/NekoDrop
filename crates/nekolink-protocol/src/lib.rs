//! NekoLink protocol: v1 wire envelope, device identity, pairing, encrypted session
//! handshake and traffic, transfer, bundle and Local Bridge contracts. Every public
//! item is re-exported from the crate root, so `nekolink_protocol::X` paths are stable.

mod session_traffic;

pub use session_traffic::{
    SessionFrameDirection, SessionFrameKind, SessionReplayWindow, SessionTrafficCounters,
    SessionTrafficFrameHeader, SESSION_REPLAY_WINDOW_SIZE,
};

use std::{
    collections::BTreeMap,
    time::{SystemTime, UNIX_EPOCH},
};

use aes_gcm::{Aes256Gcm, Nonce as AesGcmNonce};
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine as _};
use chacha20poly1305::{
    aead::{Aead, Payload},
    KeyInit, XChaCha20Poly1305, XNonce,
};
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use hkdf::Hkdf;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use x25519_dalek::{PublicKey as X25519PublicKey, StaticSecret as X25519StaticSecret};

pub const PROTOCOL_NAME: &str = "nekolink";
pub const PROTOCOL_VERSION: u16 = 1;
pub const SESSION_KEY_AGREEMENT_X25519: &str = "x25519";
pub const SESSION_CIPHER_XCHACHA20POLY1305: &str = "xchacha20poly1305";
pub const SESSION_CIPHER_AES256GCM: &str = "aes256gcm";
pub const SESSION_SHARED_SECRET_LEN: usize = 32;
pub const SESSION_TRAFFIC_KEY_LEN: usize = 32;
pub const SESSION_PUBLIC_KEY_BASE64_LEN: usize = 43;
pub const SESSION_AES256GCM_NONCE_LEN: usize = 12;
pub const SESSION_XCHACHA20POLY1305_NONCE_LEN: usize = 24;
pub const SESSION_FILE_FRAME_MAX_PLAINTEXT_LEN: u64 = 64 * 1024;
pub const DEVICE_IDENTITY_SIGNATURE_ED25519: &str = "ed25519";
pub const DEVICE_IDENTITY_SIGNING_KEY_LEN: usize = 32;
pub const DEVICE_IDENTITY_PUBLIC_KEY_LEN: usize = 32;
pub const DEVICE_IDENTITY_SIGNATURE_LEN: usize = 64;
pub const BUNDLE_SCHEMA_V1: &str = "nekolink.bundle.v1";
pub const BUNDLE_CHECKSUM_SHA256: &str = "sha256";

mod bridge_event;
mod bridge_request;
mod bundle;
mod device_keys;
mod envelope;
mod errors;
mod identity;
mod pairing;
mod session_handshake;
mod session_identity;
mod session_keys;
mod session_payload;
mod session_transcript;
mod transfer;

pub use bridge_event::*;
pub use bridge_request::*;
pub use bundle::*;
pub use device_keys::*;
pub use envelope::*;
pub use errors::*;
pub use identity::*;
pub use pairing::*;
pub use session_handshake::*;
pub use session_identity::*;
pub use session_keys::*;
pub use session_payload::*;
pub use session_transcript::*;
pub use transfer::*;

#[cfg(test)]
mod tests;
