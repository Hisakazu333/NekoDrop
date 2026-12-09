//! Session identity bindings: participant roles, binding hashes and signed bindings.

use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SessionParticipantRole {
    Initiator,
    Responder,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionIdentityBinding {
    pub role: SessionParticipantRole,
    pub session_id: String,
    pub device_id: String,
    pub public_key_fingerprint: String,
    pub session_ephemeral_public_key: String,
    pub handshake_hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignedSessionIdentityBinding {
    pub binding: SessionIdentityBinding,
    pub algorithm: String,
    pub public_key: String,
    pub public_key_fingerprint: String,
    pub signature: String,
}

impl SessionIdentityBinding {
    pub fn for_initiator(handshake: &VerifiedSessionHandshake) -> Result<Self, ProtocolError> {
        Self::new(
            SessionParticipantRole::Initiator,
            &handshake.session_id,
            &handshake.initiator,
            &handshake.initiator_ephemeral_public_key,
            &handshake.handshake_hash,
        )
    }

    pub fn for_responder(handshake: &VerifiedSessionHandshake) -> Result<Self, ProtocolError> {
        Self::new(
            SessionParticipantRole::Responder,
            &handshake.session_id,
            &handshake.responder,
            &handshake.responder_ephemeral_public_key,
            &handshake.handshake_hash,
        )
    }

    pub fn new(
        role: SessionParticipantRole,
        session_id: impl Into<String>,
        identity: &DeviceIdentity,
        session_ephemeral_public_key: impl Into<String>,
        handshake_hash: impl Into<String>,
    ) -> Result<Self, ProtocolError> {
        identity.validate()?;
        identity.require_capability(Capability::EncryptedSession)?;
        let binding = Self {
            role,
            session_id: session_id.into(),
            device_id: identity.device_id.clone(),
            public_key_fingerprint: identity.public_key_fingerprint.clone(),
            session_ephemeral_public_key: session_ephemeral_public_key.into(),
            handshake_hash: handshake_hash.into(),
        };
        binding.validate()?;
        Ok(binding)
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_session_id(&self.session_id)?;
        validate_non_empty("device_id", &self.device_id)?;
        validate_non_empty("public_key_fingerprint", &self.public_key_fingerprint)?;
        validate_session_crypto_label(
            "session_ephemeral_public_key",
            &self.session_ephemeral_public_key,
        )?;
        validate_sha256_digest_label("handshake_hash", &self.handshake_hash)?;
        Ok(())
    }

    pub fn verify_identity(&self, identity: &DeviceIdentity) -> Result<(), ProtocolError> {
        self.validate()?;
        identity.validate()?;
        if self.device_id != identity.device_id
            || self.public_key_fingerprint != identity.public_key_fingerprint
        {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "session identity binding does not match device identity",
            ));
        }
        Ok(())
    }

    pub fn canonical_payload_hash(&self) -> Result<String, ProtocolError> {
        self.validate()?;
        let mut hasher = Sha256::new();
        hash_field(&mut hasher, "protocol", PROTOCOL_NAME);
        hash_field(&mut hasher, "version", &PROTOCOL_VERSION.to_string());
        hash_field(&mut hasher, "kind", "session.identity_binding");
        hash_field(&mut hasher, "role", self.role.as_str());
        hash_field(&mut hasher, "session_id", &self.session_id);
        hash_field(&mut hasher, "device_id", &self.device_id);
        hash_field(
            &mut hasher,
            "public_key_fingerprint",
            &self.public_key_fingerprint,
        );
        hash_field(
            &mut hasher,
            "session_ephemeral_public_key",
            &self.session_ephemeral_public_key,
        );
        hash_field(&mut hasher, "handshake_hash", &self.handshake_hash);
        Ok(format!("sha256:{}", hex::encode(hasher.finalize())))
    }
}

impl SignedSessionIdentityBinding {
    pub fn sign(
        binding: SessionIdentityBinding,
        signing_key: &DeviceIdentitySigningKey,
    ) -> Result<Self, ProtocolError> {
        binding.validate()?;
        let public_key = signing_key.public_key();
        Ok(Self {
            binding: binding.clone(),
            algorithm: DEVICE_IDENTITY_SIGNATURE_ED25519.to_string(),
            public_key: public_key.public_key,
            public_key_fingerprint: public_key.fingerprint,
            signature: signing_key.sign_binding(&binding)?,
        })
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        self.binding.validate()?;
        validate_device_identity_signature_algorithm(&self.algorithm)?;
        let public_key = DeviceIdentityPublicKey {
            algorithm: self.algorithm.clone(),
            public_key: self.public_key.clone(),
            fingerprint: self.public_key_fingerprint.clone(),
        };
        public_key.validate()?;
        decode_device_identity_signature(&self.signature)?;
        Ok(())
    }

    pub fn verify(&self, expected_binding: &SessionIdentityBinding) -> Result<(), ProtocolError> {
        let public_key = DeviceIdentityPublicKey {
            algorithm: self.algorithm.clone(),
            public_key: self.public_key.clone(),
            fingerprint: self.public_key_fingerprint.clone(),
        };
        self.verify_with_public_key(expected_binding, &public_key)
    }

    pub fn verify_with_public_key(
        &self,
        expected_binding: &SessionIdentityBinding,
        public_key: &DeviceIdentityPublicKey,
    ) -> Result<(), ProtocolError> {
        self.validate()?;
        expected_binding.validate()?;
        public_key.validate()?;
        if self.public_key != public_key.public_key
            || self.public_key_fingerprint != public_key.fingerprint
        {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "session identity signature public key mismatch",
            ));
        }
        if &self.binding != expected_binding {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "session identity signature binding mismatch",
            ));
        }

        let verifying_key = decode_device_identity_public_key(&self.public_key)?;
        let signature = decode_device_identity_signature(&self.signature)?;
        let payload_hash = expected_binding.canonical_payload_hash()?;
        verifying_key
            .verify(payload_hash.as_bytes(), &signature)
            .map_err(|_| {
                ProtocolError::new(
                    ErrorCode::InvalidPayload,
                    "session identity signature verification failed",
                )
            })
    }
}

impl SessionParticipantRole {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Initiator => "initiator",
            Self::Responder => "responder",
        }
    }
}
