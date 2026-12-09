//! Encrypted session orchestration shared by senders and receivers: handshake,
//! identity binding verification and the active session control channel.

use super::*;

pub(super) fn validate_offer_sender_identity_matches_session(
    offer: &TransferOffer,
    expected_identity: &DeviceIdentity,
) -> NekoDropResult<()> {
    let sender_device_id = offer.sender_device_id.as_deref();
    let sender_device_name = offer.sender_device_name.as_deref();
    let sender_public_key_fingerprint = offer.sender_public_key_fingerprint.as_deref();

    if sender_device_id != Some(expected_identity.device_id.as_str())
        || sender_device_name != Some(expected_identity.device_name.as_str())
        || sender_public_key_fingerprint != Some(expected_identity.public_key_fingerprint.as_str())
    {
        return Err(NekoDropError::Network(
            "offer sender identity does not match encrypted session".into(),
        ));
    }

    Ok(())
}

#[derive(Debug)]
pub(super) struct ActiveSessionControl {
    pub(super) session_id: String,
    pub(super) cipher: String,
    pub(super) keys: SessionKeyMaterial,
    pub(super) counters: SessionTrafficCounters,
    pub(super) receive_window: SessionReplayWindow,
    pub(super) message_counter: u64,
    pub(super) peer_identity: DeviceIdentity,
}

pub(super) fn verify_receiver_transfer_complete<S>(
    stream: &mut S,
    session: &mut ActiveSessionControl,
    expected_transfer_id: &str,
) -> NekoDropResult<()>
where
    S: Read,
{
    let complete = session.read_transfer_complete(stream)?;
    if complete.transfer_id != expected_transfer_id {
        return Err(NekoDropError::Network(format!(
            "receiver completion transfer_id mismatch: {} != {}",
            complete.transfer_id, expected_transfer_id
        )));
    }
    if !complete.verified {
        return Err(NekoDropError::Network(format!(
            "receiver verification failed: {}",
            complete
                .error
                .unwrap_or_else(|| "unknown receiver verification error".to_string())
        )));
    }
    Ok(())
}

impl ActiveSessionControl {
    pub(super) fn next_message_id(&mut self, label: &str) -> String {
        let counter = self.message_counter;
        self.message_counter = self.message_counter.saturating_add(1);
        format!("{}:{label}-{counter}", self.session_id)
    }

    pub(super) fn next_send_control_header(&mut self) -> NekoDropResult<SessionTrafficFrameHeader> {
        self.counters
            .next_send_header(&self.cipher, SessionFrameKind::Control)
            .map_err(protocol_error_to_service)
    }

    pub(super) fn read_transfer_decision<S>(
        &mut self,
        stream: &mut S,
    ) -> NekoDropResult<TransferDecision>
    where
        S: Read,
    {
        read_session_transfer_decision_once(stream, &self.keys, &mut self.receive_window)
    }

    pub(super) fn read_transfer_offer<S>(&mut self, stream: &mut S) -> NekoDropResult<TransferOffer>
    where
        S: Read,
    {
        read_session_transfer_offer_once(stream, &self.keys, &mut self.receive_window)
    }

    pub(super) fn write_transfer_complete<S>(
        &mut self,
        stream: &mut S,
        complete: &TransferCompletePayload,
    ) -> NekoDropResult<()>
    where
        S: Write,
    {
        let message_id = self.next_message_id("complete");
        let header = self.next_send_control_header()?;
        write_session_transfer_complete(
            stream,
            self.session_id.clone(),
            message_id,
            &self.keys,
            header,
            complete,
        )
    }

    fn read_transfer_complete<S>(
        &mut self,
        stream: &mut S,
    ) -> NekoDropResult<TransferCompletePayload>
    where
        S: Read,
    {
        read_session_transfer_complete_once(stream, &self.keys, &mut self.receive_window)
    }
}

pub(super) fn start_initiator_session<S>(
    stream: &mut S,
    sender_identity: &DeviceIdentity,
    transfer_id: &str,
) -> NekoDropResult<ActiveSessionControl>
where
    S: Read + Write,
{
    require_encrypted_session_identity(sender_identity)?;
    let key_pair = SessionEphemeralKeyPair::generate().map_err(protocol_error_to_service)?;
    let hello = SessionHelloPayload::default_crypto(
        format!("session-{transfer_id}"),
        sender_identity.clone(),
        key_pair.public_key.clone(),
    );
    write_session_hello(stream, &hello)?;
    let ready = read_verified_session_ready(stream, &hello)?;
    active_session_from_handshake(
        &hello,
        &ready,
        sender_identity,
        &key_pair,
        &ready.ephemeral_public_key,
        ready.identity.clone(),
    )
}

pub(super) fn start_authenticated_initiator_session_with_peer_verifier<S, F, V>(
    stream: &mut S,
    sender_identity: &DeviceIdentity,
    transfer_id: &str,
    sign_identity_binding: F,
    verify_peer_identity: V,
) -> NekoDropResult<ActiveSessionControl>
where
    S: Read + Write,
    F: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
    V: FnMut(&DeviceIdentity, &SignedSessionIdentityBinding) -> NekoDropResult<()>,
{
    require_encrypted_session_identity(sender_identity)?;
    let key_pair = SessionEphemeralKeyPair::generate().map_err(protocol_error_to_service)?;
    let hello = SessionHelloPayload::default_crypto(
        format!("session-{transfer_id}"),
        sender_identity.clone(),
        key_pair.public_key.clone(),
    );
    write_session_hello(stream, &hello)?;
    let ready = read_verified_session_ready(stream, &hello)?;
    let handshake =
        VerifiedSessionHandshake::from_ready(&hello, &ready).map_err(protocol_error_to_service)?;
    exchange_initiator_identity_binding(
        stream,
        &handshake,
        sign_identity_binding,
        verify_peer_identity,
    )?;
    active_session_from_verified_handshake(
        handshake,
        sender_identity,
        &key_pair,
        &ready.ephemeral_public_key,
        ready.identity.clone(),
    )
}

pub(super) fn accept_responder_session(
    stream: &mut TcpStream,
    receiver_identity: &DeviceIdentity,
    hello: SessionHelloPayload,
) -> NekoDropResult<ActiveSessionControl> {
    require_encrypted_session_identity(receiver_identity)?;
    let key_pair = SessionEphemeralKeyPair::generate().map_err(protocol_error_to_service)?;
    let ready = SessionReadyPayload::for_hello_with_cipher_preference(
        &hello,
        receiver_identity.clone(),
        key_pair.public_key.clone(),
        &default_session_cipher_preference(),
    )
    .map_err(protocol_error_to_service)?;
    write_session_ready(stream, &ready)?;
    active_session_from_handshake(
        &hello,
        &ready,
        receiver_identity,
        &key_pair,
        &hello.ephemeral_public_key,
        hello.identity.clone(),
    )
}

pub(super) fn accept_authenticated_responder_session_with_peer_verifier<F, V>(
    stream: &mut TcpStream,
    receiver_identity: &DeviceIdentity,
    hello: SessionHelloPayload,
    sign_identity_binding: F,
    verify_peer_identity: V,
) -> NekoDropResult<ActiveSessionControl>
where
    F: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
    V: FnMut(&DeviceIdentity, &SignedSessionIdentityBinding) -> NekoDropResult<()>,
{
    require_encrypted_session_identity(receiver_identity)?;
    let key_pair = SessionEphemeralKeyPair::generate().map_err(protocol_error_to_service)?;
    let ready = SessionReadyPayload::for_hello_with_cipher_preference(
        &hello,
        receiver_identity.clone(),
        key_pair.public_key.clone(),
        &default_session_cipher_preference(),
    )
    .map_err(protocol_error_to_service)?;
    write_session_ready(stream, &ready)?;
    let handshake =
        VerifiedSessionHandshake::from_ready(&hello, &ready).map_err(protocol_error_to_service)?;
    exchange_responder_identity_binding(
        stream,
        &handshake,
        sign_identity_binding,
        verify_peer_identity,
    )?;
    active_session_from_verified_handshake(
        handshake,
        receiver_identity,
        &key_pair,
        &hello.ephemeral_public_key,
        hello.identity.clone(),
    )
}

fn active_session_from_handshake(
    hello: &SessionHelloPayload,
    ready: &SessionReadyPayload,
    local_identity: &DeviceIdentity,
    key_pair: &SessionEphemeralKeyPair,
    peer_ephemeral_public_key: &str,
    peer_identity: DeviceIdentity,
) -> NekoDropResult<ActiveSessionControl> {
    let handshake =
        VerifiedSessionHandshake::from_ready(hello, ready).map_err(protocol_error_to_service)?;
    active_session_from_verified_handshake(
        handshake,
        local_identity,
        key_pair,
        peer_ephemeral_public_key,
        peer_identity,
    )
}

fn active_session_from_verified_handshake(
    handshake: VerifiedSessionHandshake,
    local_identity: &DeviceIdentity,
    key_pair: &SessionEphemeralKeyPair,
    peer_ephemeral_public_key: &str,
    peer_identity: DeviceIdentity,
) -> NekoDropResult<ActiveSessionControl> {
    let shared_secret = key_pair
        .shared_secret_from_peer_public_key(peer_ephemeral_public_key)
        .map_err(protocol_error_to_service)?;
    let key_context = handshake
        .key_derivation_context_for_local_device(&local_identity.device_id)
        .map_err(protocol_error_to_service)?;
    let keys = key_context
        .derive_key_material(&shared_secret)
        .map_err(protocol_error_to_service)?;

    Ok(ActiveSessionControl {
        session_id: handshake.session_id,
        cipher: handshake.cipher,
        keys,
        counters: SessionTrafficCounters::default(),
        receive_window: SessionReplayWindow::default(),
        message_counter: 0,
        peer_identity,
    })
}

fn exchange_initiator_identity_binding<S, F>(
    stream: &mut S,
    handshake: &VerifiedSessionHandshake,
    mut sign_identity_binding: F,
    mut verify_peer_identity: impl FnMut(
        &DeviceIdentity,
        &SignedSessionIdentityBinding,
    ) -> NekoDropResult<()>,
) -> NekoDropResult<()>
where
    S: Read + Write,
    F: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
{
    let local_binding =
        SessionIdentityBinding::for_initiator(handshake).map_err(protocol_error_to_service)?;
    let signed_local = sign_identity_binding(local_binding)?;
    write_session_identity_binding(stream, &signed_local)?;

    let signed_peer = read_session_identity_binding(stream)?;
    let expected_peer =
        SessionIdentityBinding::for_responder(handshake).map_err(protocol_error_to_service)?;
    verify_signed_session_identity_binding(&signed_peer, &expected_peer, &handshake.responder)?;
    verify_peer_identity(&handshake.responder, &signed_peer)
}

fn exchange_responder_identity_binding<F>(
    stream: &mut TcpStream,
    handshake: &VerifiedSessionHandshake,
    mut sign_identity_binding: F,
    mut verify_peer_identity: impl FnMut(
        &DeviceIdentity,
        &SignedSessionIdentityBinding,
    ) -> NekoDropResult<()>,
) -> NekoDropResult<()>
where
    F: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
{
    let signed_peer = read_session_identity_binding(stream)?;
    let expected_peer =
        SessionIdentityBinding::for_initiator(handshake).map_err(protocol_error_to_service)?;
    verify_signed_session_identity_binding(&signed_peer, &expected_peer, &handshake.initiator)?;
    verify_peer_identity(&handshake.initiator, &signed_peer)?;

    let local_binding =
        SessionIdentityBinding::for_responder(handshake).map_err(protocol_error_to_service)?;
    let signed_local = sign_identity_binding(local_binding)?;
    write_session_identity_binding(stream, &signed_local)
}

fn verify_signed_session_identity_binding(
    signed_binding: &SignedSessionIdentityBinding,
    expected_binding: &SessionIdentityBinding,
    expected_identity: &DeviceIdentity,
) -> NekoDropResult<()> {
    expected_binding
        .verify_identity(expected_identity)
        .map_err(protocol_error_to_service)?;
    if signed_binding.public_key_fingerprint != expected_identity.public_key_fingerprint {
        return Err(protocol_error_to_service(ProtocolError::new(
            nekolink_protocol::ErrorCode::InvalidPayload,
            "session identity signature public key mismatch",
        )));
    }
    signed_binding
        .verify(expected_binding)
        .map_err(protocol_error_to_service)
}

fn require_encrypted_session_identity(identity: &DeviceIdentity) -> NekoDropResult<()> {
    identity
        .require_capability(Capability::EncryptedSession)
        .map_err(protocol_error_to_service)
}

pub(super) fn protocol_error_to_service(error: ProtocolError) -> NekoDropError {
    NekoDropError::Network(format!("{:?}: {}", error.code, error.message))
}
