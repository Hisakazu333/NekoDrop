//! Session key agreement: X25519 ephemeral keys, key derivation context and
//! directional traffic key material.

use super::*;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionKeyDerivationContext {
    pub session_id: String,
    pub key_agreement: String,
    pub cipher: String,
    pub handshake_hash: String,
    pub salt: String,
    pub send_info: String,
    pub receive_info: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionKeyMaterial {
    pub send_key: [u8; SESSION_TRAFFIC_KEY_LEN],
    pub receive_key: [u8; SESSION_TRAFFIC_KEY_LEN],
}

impl SessionKeyMaterial {
    pub fn seal_send_payload(
        &self,
        header: &SessionTrafficFrameHeader,
        associated_data: &[u8],
        plaintext: &[u8],
    ) -> Result<Vec<u8>, ProtocolError> {
        seal_session_payload(
            &header.cipher,
            &self.send_key,
            &header.nonce,
            associated_data,
            plaintext,
        )
    }

    pub fn open_receive_payload(
        &self,
        header: &SessionTrafficFrameHeader,
        associated_data: &[u8],
        ciphertext: &[u8],
    ) -> Result<Vec<u8>, ProtocolError> {
        open_session_payload(
            &header.cipher,
            &self.receive_key,
            &header.nonce,
            associated_data,
            ciphertext,
        )
    }
}

#[derive(Clone)]
pub struct SessionEphemeralKeyPair {
    secret: [u8; SESSION_SHARED_SECRET_LEN],
    pub public_key: String,
}

impl std::fmt::Debug for SessionEphemeralKeyPair {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("SessionEphemeralKeyPair")
            .field("public_key", &self.public_key)
            .finish_non_exhaustive()
    }
}

impl SessionEphemeralKeyPair {
    pub fn generate() -> Result<Self, ProtocolError> {
        let mut secret = [0_u8; SESSION_SHARED_SECRET_LEN];
        getrandom::fill(&mut secret).map_err(|_| {
            ProtocolError::new(ErrorCode::InternalError, "failed to generate session key")
        })?;
        Self::from_secret(secret)
    }

    pub fn from_secret(secret: [u8; SESSION_SHARED_SECRET_LEN]) -> Result<Self, ProtocolError> {
        if secret == [0_u8; SESSION_SHARED_SECRET_LEN] {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "session secret cannot be all zero",
            ));
        }
        let public_key = session_public_key_from_secret(secret);
        Ok(Self { secret, public_key })
    }

    pub fn shared_secret_from_peer_public_key(
        &self,
        peer_public_key: &str,
    ) -> Result<[u8; SESSION_SHARED_SECRET_LEN], ProtocolError> {
        let peer_public_key = decode_session_public_key(peer_public_key)?;
        let secret = X25519StaticSecret::from(self.secret);
        let shared_secret = secret.diffie_hellman(&X25519PublicKey::from(peer_public_key));
        let shared_secret = shared_secret.to_bytes();
        if shared_secret == [0_u8; SESSION_SHARED_SECRET_LEN] {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "x25519 shared secret cannot be all zero",
            ));
        }
        Ok(shared_secret)
    }
}

impl SessionKeyDerivationContext {
    pub fn derive_key_material(
        &self,
        shared_secret: &[u8; SESSION_SHARED_SECRET_LEN],
    ) -> Result<SessionKeyMaterial, ProtocolError> {
        let salt = session_hash_bytes("salt", &self.salt)?;
        let hkdf = Hkdf::<Sha256>::new(Some(&salt), shared_secret);
        let mut send_key = [0_u8; SESSION_TRAFFIC_KEY_LEN];
        let mut receive_key = [0_u8; SESSION_TRAFFIC_KEY_LEN];
        hkdf.expand(self.send_info.as_bytes(), &mut send_key)
            .map_err(|_| session_key_derivation_error("send"))?;
        hkdf.expand(self.receive_info.as_bytes(), &mut receive_key)
            .map_err(|_| session_key_derivation_error("receive"))?;
        Ok(SessionKeyMaterial {
            send_key,
            receive_key,
        })
    }
}

fn session_public_key_from_secret(secret: [u8; SESSION_SHARED_SECRET_LEN]) -> String {
    let secret = X25519StaticSecret::from(secret);
    let public_key = X25519PublicKey::from(&secret);
    URL_SAFE_NO_PAD.encode(public_key.as_bytes())
}

fn decode_session_public_key(
    value: &str,
) -> Result<[u8; SESSION_SHARED_SECRET_LEN], ProtocolError> {
    validate_session_crypto_label("ephemeral_public_key", value)?;
    let decoded = URL_SAFE_NO_PAD.decode(value).map_err(|_| {
        ProtocolError::new(
            ErrorCode::InvalidPayload,
            "ephemeral_public_key must be base64url without padding",
        )
    })?;
    if decoded.len() != SESSION_SHARED_SECRET_LEN {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("ephemeral_public_key must decode to {SESSION_SHARED_SECRET_LEN} bytes"),
        ));
    }
    let mut public_key = [0_u8; SESSION_SHARED_SECRET_LEN];
    public_key.copy_from_slice(&decoded);
    Ok(public_key)
}

fn session_key_derivation_error(direction: &str) -> ProtocolError {
    ProtocolError::new(
        ErrorCode::InvalidPayload,
        format!("failed to derive {direction} session key"),
    )
}
