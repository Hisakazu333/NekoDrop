//! Ed25519 device identity signing and public keys, signature and fingerprint decoding.

use super::*;

#[derive(Clone)]
pub struct DeviceIdentitySigningKey {
    signing_key: SigningKey,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeviceIdentityPublicKey {
    pub algorithm: String,
    pub public_key: String,
    pub fingerprint: String,
}

impl DeviceIdentitySigningKey {
    pub fn generate() -> Result<Self, ProtocolError> {
        let mut seed = [0_u8; DEVICE_IDENTITY_SIGNING_KEY_LEN];
        getrandom::fill(&mut seed).map_err(|error| {
            ProtocolError::new(
                ErrorCode::InvalidPayload,
                format!("failed to generate device identity signing key: {error}"),
            )
        })?;
        Ok(Self::from_seed(seed))
    }

    pub fn from_seed(seed: [u8; DEVICE_IDENTITY_SIGNING_KEY_LEN]) -> Self {
        Self {
            signing_key: SigningKey::from_bytes(&seed),
        }
    }

    pub fn seed_bytes(&self) -> [u8; DEVICE_IDENTITY_SIGNING_KEY_LEN] {
        self.signing_key.to_bytes()
    }

    pub fn public_key(&self) -> DeviceIdentityPublicKey {
        let public_key = self.signing_key.verifying_key();
        DeviceIdentityPublicKey::from_verifying_key(public_key)
    }

    pub fn public_key_fingerprint(&self) -> String {
        self.public_key().fingerprint
    }

    pub(super) fn sign_binding(
        &self,
        binding: &SessionIdentityBinding,
    ) -> Result<String, ProtocolError> {
        let payload_hash = binding.canonical_payload_hash()?;
        let signature = self.signing_key.sign(payload_hash.as_bytes());
        Ok(URL_SAFE_NO_PAD.encode(signature.to_bytes()))
    }
}

impl std::fmt::Debug for DeviceIdentitySigningKey {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("DeviceIdentitySigningKey")
            .field("public_key", &self.public_key().public_key)
            .field("fingerprint", &self.public_key_fingerprint())
            .finish_non_exhaustive()
    }
}

impl DeviceIdentityPublicKey {
    pub fn from_encoded(public_key: impl Into<String>) -> Result<Self, ProtocolError> {
        let public_key = public_key.into();
        let verifying_key = decode_device_identity_public_key(&public_key)?;
        Ok(Self::from_verifying_key(verifying_key))
    }

    fn from_verifying_key(verifying_key: VerifyingKey) -> Self {
        let bytes = verifying_key.to_bytes();
        Self {
            algorithm: DEVICE_IDENTITY_SIGNATURE_ED25519.to_string(),
            public_key: URL_SAFE_NO_PAD.encode(bytes),
            fingerprint: device_identity_public_key_fingerprint(&bytes),
        }
    }

    pub fn validate(&self) -> Result<(), ProtocolError> {
        validate_device_identity_signature_algorithm(&self.algorithm)?;
        let verifying_key = decode_device_identity_public_key(&self.public_key)?;
        let expected = device_identity_public_key_fingerprint(&verifying_key.to_bytes());
        if self.fingerprint != expected {
            return Err(ProtocolError::new(
                ErrorCode::InvalidPayload,
                "device identity public key fingerprint mismatch",
            ));
        }
        Ok(())
    }
}

pub(super) fn validate_device_identity_signature_algorithm(
    value: &str,
) -> Result<(), ProtocolError> {
    if value != DEVICE_IDENTITY_SIGNATURE_ED25519 {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("unsupported device identity signature algorithm: {value}"),
        ));
    }
    Ok(())
}

pub(super) fn decode_device_identity_public_key(
    value: &str,
) -> Result<VerifyingKey, ProtocolError> {
    validate_session_crypto_label("device identity public_key", value)?;
    let decoded = URL_SAFE_NO_PAD.decode(value).map_err(|_| {
        ProtocolError::new(
            ErrorCode::InvalidPayload,
            "device identity public_key must be base64url without padding",
        )
    })?;
    let bytes: [u8; DEVICE_IDENTITY_PUBLIC_KEY_LEN] = decoded.try_into().map_err(|_| {
        ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!(
                "device identity public_key must decode to {DEVICE_IDENTITY_PUBLIC_KEY_LEN} bytes"
            ),
        )
    })?;
    VerifyingKey::from_bytes(&bytes).map_err(|_| {
        ProtocolError::new(
            ErrorCode::InvalidPayload,
            "device identity public_key is not a valid ed25519 key",
        )
    })
}

pub(super) fn decode_device_identity_signature(value: &str) -> Result<Signature, ProtocolError> {
    validate_session_crypto_label("device identity signature", value)?;
    let decoded = URL_SAFE_NO_PAD.decode(value).map_err(|_| {
        ProtocolError::new(
            ErrorCode::InvalidPayload,
            "device identity signature must be base64url without padding",
        )
    })?;
    let bytes: [u8; DEVICE_IDENTITY_SIGNATURE_LEN] = decoded.try_into().map_err(|_| {
        ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!(
                "device identity signature must decode to {DEVICE_IDENTITY_SIGNATURE_LEN} bytes"
            ),
        )
    })?;
    Ok(Signature::from_bytes(&bytes))
}

fn device_identity_public_key_fingerprint(
    public_key: &[u8; DEVICE_IDENTITY_PUBLIC_KEY_LEN],
) -> String {
    let mut hasher = Sha256::new();
    hash_field(&mut hasher, "kind", "device.identity.ed25519");
    hasher.update(public_key);
    format!("sha256:{}", hex::encode(hasher.finalize()))
}
