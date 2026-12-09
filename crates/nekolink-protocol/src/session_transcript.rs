//! Session handshake transcript hash and its field hashing helpers.

use super::*;

pub fn session_handshake_hash(
    hello: &SessionHelloPayload,
    ready: &SessionReadyPayload,
) -> Result<String, ProtocolError> {
    hello.validate()?;
    ready.validate()?;
    if hello.session_id != ready.session_id {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "session handshake hash requires matching session_id",
        ));
    }
    if hello.key_agreement != ready.key_agreement {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "session handshake hash requires matching key_agreement",
        ));
    }
    if !hello.supported_ciphers.contains(&ready.cipher) {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "session ready cipher must be offered by session hello",
        ));
    }

    let mut hasher = Sha256::new();
    hash_field(&mut hasher, "protocol", PROTOCOL_NAME);
    hash_field(&mut hasher, "version", &PROTOCOL_VERSION.to_string());
    hash_field(
        &mut hasher,
        "kind.hello",
        MessageKind::SessionHello.as_str(),
    );
    hash_field(
        &mut hasher,
        "kind.ready",
        MessageKind::SessionReady.as_str(),
    );
    hash_field(&mut hasher, "session_id", &hello.session_id);
    hash_identity(&mut hasher, "hello.identity", &hello.identity);
    hash_identity(&mut hasher, "ready.identity", &ready.identity);
    hash_field(&mut hasher, "key_agreement", &hello.key_agreement);
    hash_field(
        &mut hasher,
        "hello.ephemeral_public_key",
        &hello.ephemeral_public_key,
    );
    hash_field(
        &mut hasher,
        "ready.ephemeral_public_key",
        &ready.ephemeral_public_key,
    );
    for cipher in &hello.supported_ciphers {
        hash_field(&mut hasher, "hello.supported_cipher", cipher);
    }
    hash_field(&mut hasher, "ready.cipher", &ready.cipher);

    Ok(format!("sha256:{}", hex::encode(hasher.finalize())))
}

pub(super) fn validate_sha256_digest_label(name: &str, value: &str) -> Result<(), ProtocolError> {
    let Some(hex) = value.strip_prefix("sha256:") else {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{name} must be sha256:<64 hex chars>"),
        ));
    };
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{name} must be sha256:<64 hex chars>"),
        ));
    }
    Ok(())
}

pub(super) fn session_hash_bytes(name: &str, value: &str) -> Result<[u8; 32], ProtocolError> {
    validate_sha256_digest_label(name, value)?;
    let hex = value.strip_prefix("sha256:").unwrap_or_default();
    let mut bytes = [0_u8; 32];
    hex::decode_to_slice(hex, &mut bytes).map_err(|_| {
        ProtocolError::new(
            ErrorCode::InvalidPayload,
            format!("{name} must be sha256:<64 hex chars>"),
        )
    })?;
    Ok(bytes)
}

fn hash_identity(hasher: &mut Sha256, prefix: &str, identity: &DeviceIdentity) {
    hash_field(hasher, &format!("{prefix}.device_id"), &identity.device_id);
    hash_field(
        hasher,
        &format!("{prefix}.device_name"),
        &identity.device_name,
    );
    hash_field(
        hasher,
        &format!("{prefix}.device_kind"),
        identity.device_kind.as_str(),
    );
    hash_field(
        hasher,
        &format!("{prefix}.platform"),
        identity.platform.as_str(),
    );
    hash_field(
        hasher,
        &format!("{prefix}.public_key_fingerprint"),
        &identity.public_key_fingerprint,
    );
    for capability in &identity.capabilities {
        hash_field(hasher, &format!("{prefix}.capability"), capability.as_str());
    }
}

pub(super) fn hash_field(hasher: &mut Sha256, name: &str, value: &str) {
    hasher.update(name.as_bytes());
    hasher.update([0]);
    hasher.update(value.as_bytes());
    hasher.update([0xff]);
}
