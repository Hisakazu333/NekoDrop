//! Encrypted session payloads and file frames: AAD construction, nonce checks,
//! seal and open for the negotiated cipher.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedSessionPayload {
    pub inner_kind: MessageKind,
    pub header: SessionTrafficFrameHeader,
    pub ciphertext: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedFileFrameHeader {
    pub transfer_id: String,
    pub manifest_path: String,
    pub offset: u64,
    pub plain_size: u64,
    pub traffic: SessionTrafficFrameHeader,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EncryptedFileFrame {
    pub header: EncryptedFileFrameHeader,
    pub ciphertext: Vec<u8>,
}

impl EncryptedSessionPayload {
    pub fn seal_control<T: Serialize>(
        session_id: impl Into<String>,
        message_id: impl Into<String>,
        keys: &SessionKeyMaterial,
        header: SessionTrafficFrameHeader,
        inner_kind: MessageKind,
        payload: &T,
    ) -> Result<Envelope<Self>, ProtocolError> {
        if header.kind != SessionFrameKind::Control {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "encrypted control payload requires a control frame header",
            ));
        }
        let session_id = session_id.into();
        let message_id = message_id.into();
        let plaintext = serde_json::to_vec(payload).map_err(|error| {
            ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!("failed to serialize session control payload: {error}"),
            )
        })?;
        let associated_data = session_control_associated_data(&session_id, &message_id, inner_kind);
        let ciphertext = keys.seal_send_payload(&header, &associated_data, &plaintext)?;
        Ok(Envelope::new(
            session_id,
            message_id,
            MessageKind::SessionControl,
            Self {
                inner_kind,
                header,
                ciphertext,
            },
        ))
    }

    pub fn open_control<T: for<'de> Deserialize<'de>>(
        envelope: &Envelope<Self>,
        keys: &SessionKeyMaterial,
    ) -> Result<T, ProtocolError> {
        Self::open_control_inner(envelope, keys)
    }

    pub fn open_control_once<T: for<'de> Deserialize<'de>>(
        envelope: &Envelope<Self>,
        keys: &SessionKeyMaterial,
        replay_window: &mut SessionReplayWindow,
    ) -> Result<T, ProtocolError> {
        let payload = Self::open_control_inner(envelope, keys)?;
        replay_window.accept(&envelope.payload.header)?;
        Ok(payload)
    }

    fn open_control_inner<T: for<'de> Deserialize<'de>>(
        envelope: &Envelope<Self>,
        keys: &SessionKeyMaterial,
    ) -> Result<T, ProtocolError> {
        envelope.validate_kind(MessageKind::SessionControl)?;
        if envelope.payload.header.kind != SessionFrameKind::Control {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "encrypted control payload requires a control frame header",
            ));
        }
        let associated_data = session_control_associated_data(
            &envelope.session_id,
            &envelope.message_id,
            envelope.payload.inner_kind,
        );
        let plaintext = keys.open_receive_payload(
            &envelope.payload.header,
            &associated_data,
            &envelope.payload.ciphertext,
        )?;
        serde_json::from_slice(&plaintext).map_err(|error| {
            ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!("failed to deserialize session control payload: {error}"),
            )
        })
    }
}

impl EncryptedFileFrameHeader {
    pub fn new(
        transfer_id: impl Into<String>,
        manifest_path: impl Into<String>,
        offset: u64,
        plain_size: u64,
        traffic: SessionTrafficFrameHeader,
    ) -> Result<Self, ProtocolError> {
        let header = Self {
            transfer_id: transfer_id.into(),
            manifest_path: manifest_path.into(),
            offset,
            plain_size,
            traffic,
        };
        header.validate()?;
        Ok(header)
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_non_empty("transfer_id", &self.transfer_id)?;
        validate_transfer_manifest_path(&self.manifest_path)?;
        if self.plain_size == 0 {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "encrypted file frame plain_size cannot be zero",
            ));
        }
        if self.plain_size > SESSION_FILE_FRAME_MAX_PLAINTEXT_LEN {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!(
                    "encrypted file frame plain_size exceeds maximum: {} > {}",
                    self.plain_size, SESSION_FILE_FRAME_MAX_PLAINTEXT_LEN
                ),
            ));
        }
        if self.traffic.kind != SessionFrameKind::File {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "encrypted file frame requires a file traffic header",
            ));
        }
        Ok(())
    }

    pub fn associated_data(&self) -> Result<Vec<u8>, ProtocolError> {
        self.validate()?;
        let mut data = Vec::new();
        append_aad_field(&mut data, "transfer_id", &self.transfer_id);
        append_aad_field(&mut data, "manifest_path", &self.manifest_path);
        append_aad_field(&mut data, "offset", &self.offset.to_string());
        append_aad_field(&mut data, "plain_size", &self.plain_size.to_string());
        append_aad_field(&mut data, "frame_kind", "file");
        append_aad_field(&mut data, "traffic.cipher", &self.traffic.cipher);
        append_aad_field(&mut data, "traffic.kind", "file");
        append_aad_field(
            &mut data,
            "traffic.direction",
            self.traffic.direction.as_str(),
        );
        append_aad_field(
            &mut data,
            "traffic.counter",
            &self.traffic.counter.to_string(),
        );
        append_aad_field(
            &mut data,
            "traffic.nonce",
            &hex::encode(&self.traffic.nonce),
        );
        Ok(data)
    }
}

impl EncryptedFileFrame {
    pub fn seal(
        keys: &SessionKeyMaterial,
        header: EncryptedFileFrameHeader,
        plaintext: &[u8],
    ) -> Result<Self, ProtocolError> {
        header.validate()?;
        if plaintext.len() as u64 != header.plain_size {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!(
                    "encrypted file frame plaintext length mismatch: {} != {}",
                    plaintext.len(),
                    header.plain_size
                ),
            ));
        }
        let associated_data = header.associated_data()?;
        let ciphertext = keys.seal_send_payload(&header.traffic, &associated_data, plaintext)?;
        Ok(Self { header, ciphertext })
    }

    pub fn open(&self, keys: &SessionKeyMaterial) -> Result<Vec<u8>, ProtocolError> {
        self.header.validate()?;
        let associated_data = self.header.associated_data()?;
        let plaintext =
            keys.open_receive_payload(&self.header.traffic, &associated_data, &self.ciphertext)?;
        if plaintext.len() as u64 != self.header.plain_size {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!(
                    "encrypted file frame plaintext length mismatch: {} != {}",
                    plaintext.len(),
                    self.header.plain_size
                ),
            ));
        }
        Ok(plaintext)
    }
}

fn session_control_associated_data(
    session_id: &str,
    message_id: &str,
    inner_kind: MessageKind,
) -> Vec<u8> {
    let mut data = Vec::new();
    append_aad_field(&mut data, "protocol", PROTOCOL_NAME);
    append_aad_field(&mut data, "version", &PROTOCOL_VERSION.to_string());
    append_aad_field(&mut data, "session_id", session_id);
    append_aad_field(&mut data, "message_id", message_id);
    append_aad_field(
        &mut data,
        "kind.outer",
        MessageKind::SessionControl.as_str(),
    );
    append_aad_field(&mut data, "kind.inner", inner_kind.as_str());
    data
}

fn append_aad_field(data: &mut Vec<u8>, name: &str, value: &str) {
    data.extend_from_slice(name.as_bytes());
    data.push(0);
    data.extend_from_slice(value.as_bytes());
    data.push(0xff);
}

pub(super) fn seal_session_payload(
    cipher: &str,
    key: &[u8; SESSION_TRAFFIC_KEY_LEN],
    nonce: &[u8],
    associated_data: &[u8],
    plaintext: &[u8],
) -> Result<Vec<u8>, ProtocolError> {
    validate_session_cipher("cipher", cipher)?;
    match cipher {
        SESSION_CIPHER_XCHACHA20POLY1305 => {
            let nonce = XNonce::from_slice(validate_session_nonce(
                cipher,
                nonce,
                SESSION_XCHACHA20POLY1305_NONCE_LEN,
            )?);
            XChaCha20Poly1305::new(key.into())
                .encrypt(
                    nonce,
                    Payload {
                        msg: plaintext,
                        aad: associated_data,
                    },
                )
                .map_err(|_| session_payload_seal_error())
        }
        SESSION_CIPHER_AES256GCM => {
            let nonce = AesGcmNonce::from_slice(validate_session_nonce(
                cipher,
                nonce,
                SESSION_AES256GCM_NONCE_LEN,
            )?);
            Aes256Gcm::new(key.into())
                .encrypt(
                    nonce,
                    Payload {
                        msg: plaintext,
                        aad: associated_data,
                    },
                )
                .map_err(|_| session_payload_seal_error())
        }
        _ => unreachable!("validate_session_cipher rejects unsupported ciphers"),
    }
}

pub(super) fn open_session_payload(
    cipher: &str,
    key: &[u8; SESSION_TRAFFIC_KEY_LEN],
    nonce: &[u8],
    associated_data: &[u8],
    ciphertext: &[u8],
) -> Result<Vec<u8>, ProtocolError> {
    validate_session_cipher("cipher", cipher)?;
    match cipher {
        SESSION_CIPHER_XCHACHA20POLY1305 => {
            let nonce = XNonce::from_slice(validate_session_nonce(
                cipher,
                nonce,
                SESSION_XCHACHA20POLY1305_NONCE_LEN,
            )?);
            XChaCha20Poly1305::new(key.into())
                .decrypt(
                    nonce,
                    Payload {
                        msg: ciphertext,
                        aad: associated_data,
                    },
                )
                .map_err(|_| session_payload_open_error())
        }
        SESSION_CIPHER_AES256GCM => {
            let nonce = AesGcmNonce::from_slice(validate_session_nonce(
                cipher,
                nonce,
                SESSION_AES256GCM_NONCE_LEN,
            )?);
            Aes256Gcm::new(key.into())
                .decrypt(
                    nonce,
                    Payload {
                        msg: ciphertext,
                        aad: associated_data,
                    },
                )
                .map_err(|_| session_payload_open_error())
        }
        _ => unreachable!("validate_session_cipher rejects unsupported ciphers"),
    }
}

fn validate_session_nonce<'a>(
    cipher: &str,
    nonce: &'a [u8],
    expected_len: usize,
) -> Result<&'a [u8], ProtocolError> {
    if nonce.len() != expected_len {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{cipher} nonce must be {expected_len} bytes"),
        ));
    }
    Ok(nonce)
}

fn session_payload_seal_error() -> ProtocolError {
    ProtocolError::new(ErrorCode::InvalidPayload, "failed to seal session payload")
}

fn session_payload_open_error() -> ProtocolError {
    ProtocolError::new(ErrorCode::InvalidPayload, "failed to open session payload")
}
