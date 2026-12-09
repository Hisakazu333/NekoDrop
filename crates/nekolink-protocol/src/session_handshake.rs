//! Session handshake: hello/ready payloads, verified handshake, cipher and key
//! agreement negotiation and their label validation.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionHelloPayload {
    pub session_id: String,
    pub identity: DeviceIdentity,
    pub key_agreement: String,
    pub ephemeral_public_key: String,
    pub supported_ciphers: Vec<String>,
}

impl SessionHelloPayload {
    pub fn new(
        session_id: impl Into<String>,
        identity: DeviceIdentity,
        key_agreement: impl Into<String>,
        ephemeral_public_key: impl Into<String>,
        supported_ciphers: Vec<String>,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            identity,
            key_agreement: key_agreement.into(),
            ephemeral_public_key: ephemeral_public_key.into(),
            supported_ciphers,
        }
    }

    pub fn default_crypto(
        session_id: impl Into<String>,
        identity: DeviceIdentity,
        ephemeral_public_key: impl Into<String>,
    ) -> Self {
        Self::new(
            session_id,
            identity,
            SESSION_KEY_AGREEMENT_X25519,
            ephemeral_public_key,
            default_session_cipher_preference(),
        )
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_session_id(&self.session_id)?;
        self.identity.validate()?;
        self.identity
            .require_capability(Capability::EncryptedSession)?;
        validate_session_key_agreement(&self.key_agreement)?;
        validate_session_crypto_label("ephemeral_public_key", &self.ephemeral_public_key)?;
        if self.supported_ciphers.is_empty() {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "supported_ciphers cannot be empty",
            ));
        }
        for cipher in &self.supported_ciphers {
            validate_session_cipher("supported_ciphers", cipher)?;
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionReadyPayload {
    pub session_id: String,
    pub identity: DeviceIdentity,
    pub key_agreement: String,
    pub ephemeral_public_key: String,
    pub cipher: String,
    pub handshake_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedSessionHandshake {
    pub session_id: String,
    pub key_agreement: String,
    pub cipher: String,
    pub handshake_hash: String,
    pub initiator_ephemeral_public_key: String,
    pub responder_ephemeral_public_key: String,
    pub initiator: DeviceIdentity,
    pub responder: DeviceIdentity,
}

impl VerifiedSessionHandshake {
    pub fn from_ready(
        hello: &SessionHelloPayload,
        ready: &SessionReadyPayload,
    ) -> Result<Self, ProtocolError> {
        ready.verify_for_hello(hello)?;
        Ok(Self {
            session_id: hello.session_id.clone(),
            key_agreement: hello.key_agreement.clone(),
            cipher: ready.cipher.clone(),
            handshake_hash: ready.handshake_hash.clone(),
            initiator_ephemeral_public_key: hello.ephemeral_public_key.clone(),
            responder_ephemeral_public_key: ready.ephemeral_public_key.clone(),
            initiator: hello.identity.clone(),
            responder: ready.identity.clone(),
        })
    }

    pub fn key_derivation_context(&self) -> SessionKeyDerivationContext {
        self.build_key_derivation_context(&self.initiator.device_id, &self.responder.device_id)
    }

    pub fn key_derivation_context_for_local_device(
        &self,
        local_device_id: &str,
    ) -> Result<SessionKeyDerivationContext, ProtocolError> {
        if local_device_id == self.initiator.device_id {
            return Ok(self.build_key_derivation_context(
                &self.initiator.device_id,
                &self.responder.device_id,
            ));
        }
        if local_device_id == self.responder.device_id {
            return Ok(self.build_key_derivation_context(
                &self.responder.device_id,
                &self.initiator.device_id,
            ));
        }

        Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("device {local_device_id} is not part of verified session"),
        ))
    }

    fn build_key_derivation_context(
        &self,
        local_device_id: &str,
        peer_device_id: &str,
    ) -> SessionKeyDerivationContext {
        SessionKeyDerivationContext {
            session_id: self.session_id.clone(),
            key_agreement: self.key_agreement.clone(),
            cipher: self.cipher.clone(),
            handshake_hash: self.handshake_hash.clone(),
            salt: self.handshake_hash.clone(),
            send_info: self.key_derivation_info(local_device_id, peer_device_id),
            receive_info: self.key_derivation_info(peer_device_id, local_device_id),
        }
    }

    fn key_derivation_info(&self, from_device_id: &str, to_device_id: &str) -> String {
        format!(
            "{}/{}/{}/{}/{}->{}",
            PROTOCOL_NAME,
            self.session_id,
            self.key_agreement,
            self.cipher,
            from_device_id,
            to_device_id
        )
    }
}

impl SessionReadyPayload {
    pub fn new(
        session_id: impl Into<String>,
        identity: DeviceIdentity,
        key_agreement: impl Into<String>,
        ephemeral_public_key: impl Into<String>,
        cipher: impl Into<String>,
        handshake_hash: impl Into<String>,
    ) -> Self {
        Self {
            session_id: session_id.into(),
            identity,
            key_agreement: key_agreement.into(),
            ephemeral_public_key: ephemeral_public_key.into(),
            cipher: cipher.into(),
            handshake_hash: handshake_hash.into(),
        }
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_session_id(&self.session_id)?;
        self.identity.validate()?;
        self.identity
            .require_capability(Capability::EncryptedSession)?;
        validate_session_key_agreement(&self.key_agreement)?;
        validate_session_crypto_label("ephemeral_public_key", &self.ephemeral_public_key)?;
        validate_session_cipher("cipher", &self.cipher)?;
        validate_session_crypto_label("handshake_hash", &self.handshake_hash)?;
        Ok(())
    }

    pub fn for_hello(
        hello: &SessionHelloPayload,
        identity: DeviceIdentity,
        ephemeral_public_key: impl Into<String>,
        cipher: impl Into<String>,
    ) -> Result<Self, ProtocolError> {
        let mut ready = Self::new(
            hello.session_id.clone(),
            identity,
            hello.key_agreement.clone(),
            ephemeral_public_key,
            cipher,
            "sha256:pending",
        );
        ready.handshake_hash = session_handshake_hash(hello, &ready)?;
        Ok(ready)
    }

    pub fn for_hello_with_cipher_preference(
        hello: &SessionHelloPayload,
        identity: DeviceIdentity,
        ephemeral_public_key: impl Into<String>,
        local_cipher_preference: &[String],
    ) -> Result<Self, ProtocolError> {
        let cipher = select_session_cipher(local_cipher_preference, &hello.supported_ciphers)?;
        Self::for_hello(hello, identity, ephemeral_public_key, cipher)
    }

    pub fn verify_for_hello(&self, hello: &SessionHelloPayload) -> Result<(), ProtocolError> {
        validate_sha256_digest_label("handshake_hash", &self.handshake_hash)?;
        let expected_hash = session_handshake_hash(hello, self)?;
        if self.handshake_hash != expected_hash {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "session ready handshake_hash mismatch",
            ));
        }
        Ok(())
    }
}

pub fn default_session_cipher_preference() -> Vec<String> {
    vec![
        SESSION_CIPHER_XCHACHA20POLY1305.to_string(),
        SESSION_CIPHER_AES256GCM.to_string(),
    ]
}

pub fn is_supported_session_key_agreement(value: &str) -> bool {
    value == SESSION_KEY_AGREEMENT_X25519
}

pub fn is_supported_session_cipher(value: &str) -> bool {
    matches!(
        value,
        SESSION_CIPHER_XCHACHA20POLY1305 | SESSION_CIPHER_AES256GCM
    )
}

pub fn select_session_cipher(
    local_preference: &[String],
    peer_supported: &[String],
) -> Result<String, ProtocolError> {
    if local_preference.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "local session cipher list cannot be empty",
        ));
    }
    if peer_supported.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "peer session cipher list cannot be empty",
        ));
    }
    for cipher in local_preference {
        validate_session_cipher("local session cipher", cipher)?;
    }
    for cipher in peer_supported {
        validate_session_cipher("peer session cipher", cipher)?;
    }

    local_preference
        .iter()
        .find(|cipher| peer_supported.contains(*cipher))
        .cloned()
        .ok_or_else(|| {
            ProtocolError::new(
                ErrorCode::InvalidPayload,
                "no mutually supported session cipher",
            )
        })
}

pub(super) fn validate_session_id(session_id: &str) -> Result<(), ProtocolError> {
    let trimmed = session_id.trim();
    if trimmed.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "session_id cannot be empty",
        ));
    }
    if trimmed.len() > 128 {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "session_id cannot exceed 128 bytes",
        ));
    }
    Ok(())
}

pub(super) fn validate_session_crypto_label(name: &str, value: &str) -> Result<(), ProtocolError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{name} cannot be empty"),
        ));
    }
    if trimmed.len() > 512 {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{name} cannot exceed 512 bytes"),
        ));
    }
    Ok(())
}

fn validate_session_key_agreement(value: &str) -> Result<(), ProtocolError> {
    validate_session_crypto_label("key_agreement", value)?;
    if !is_supported_session_key_agreement(value) {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("unsupported session key_agreement: {value}"),
        ));
    }
    Ok(())
}

pub(super) fn validate_session_cipher(name: &str, value: &str) -> Result<(), ProtocolError> {
    validate_session_crypto_label(name, value)?;
    if !is_supported_session_cipher(value) {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("unsupported session cipher: {value}"),
        ));
    }
    Ok(())
}
