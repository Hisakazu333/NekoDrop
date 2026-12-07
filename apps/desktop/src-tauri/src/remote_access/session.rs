use std::io::{Read, Write};

use nekodrop_core::NekoDropError;
use nekodrop_network::{
    read_session_control_payload_kind_once, read_session_hello, read_session_identity_binding,
    read_verified_session_ready, write_session_control_payload, write_session_hello,
    write_session_identity_binding, write_session_ready,
};
use nekolink_protocol::{
    default_session_cipher_preference, Capability, DeviceIdentity, MessageKind,
    SessionEphemeralKeyPair, SessionFrameKind, SessionIdentityBinding, SessionKeyMaterial,
    SessionReadyPayload, SessionReplayWindow, SessionTrafficCounters, SignedSessionIdentityBinding,
    VerifiedSessionHandshake,
};

pub struct AuthenticatedSession {
    session_id: String,
    cipher: String,
    keys: SessionKeyMaterial,
    counters: SessionTrafficCounters,
    receive_window: SessionReplayWindow,
    message_counter: u64,
}

impl AuthenticatedSession {
    pub fn connect_initiator<S, V>(
        stream: &mut (impl Read + Write),
        local_identity: &DeviceIdentity,
        mut sign_binding: S,
        mut verify_peer: V,
    ) -> Result<Self, String>
    where
        S: FnMut(SessionIdentityBinding) -> Result<SignedSessionIdentityBinding, String>,
        V: FnMut(&DeviceIdentity, &SignedSessionIdentityBinding) -> Result<(), String>,
    {
        require_command_identity(local_identity)?;
        let key_pair = SessionEphemeralKeyPair::generate().map_err(protocol_error)?;
        let session_id = new_session_id()?;
        let hello = nekolink_protocol::SessionHelloPayload::default_crypto(
            session_id.clone(),
            local_identity.clone(),
            key_pair.public_key.clone(),
        );
        write_session_hello(stream, &hello).map_err(network_error)?;
        let ready = read_verified_session_ready(stream, &hello).map_err(network_error)?;
        require_host_identity(&ready.identity)?;
        let handshake =
            VerifiedSessionHandshake::from_ready(&hello, &ready).map_err(protocol_error)?;
        let local_binding =
            SessionIdentityBinding::for_initiator(&handshake).map_err(protocol_error)?;
        write_session_identity_binding(stream, &sign_binding(local_binding)?)
            .map_err(network_error)?;
        let peer_binding = read_session_identity_binding(stream).map_err(network_error)?;
        let expected_peer_binding =
            SessionIdentityBinding::for_responder(&handshake).map_err(protocol_error)?;
        peer_binding
            .verify(&expected_peer_binding)
            .map_err(protocol_error)?;
        verify_peer(&ready.identity, &peer_binding)?;
        let keys = derive_local_keys(
            &handshake,
            local_identity,
            &key_pair,
            &ready.ephemeral_public_key,
        )?;
        Ok(Self::new(session_id, ready.cipher, keys))
    }

    pub fn accept_responder<S, V>(
        stream: &mut (impl Read + Write),
        local_identity: &DeviceIdentity,
        mut sign_binding: S,
        mut verify_peer: V,
    ) -> Result<(Self, DeviceIdentity), String>
    where
        S: FnMut(SessionIdentityBinding) -> Result<SignedSessionIdentityBinding, String>,
        V: FnMut(&DeviceIdentity, &SignedSessionIdentityBinding) -> Result<(), String>,
    {
        require_host_identity(local_identity)?;
        let hello = read_session_hello(stream).map_err(network_error)?;
        require_command_identity(&hello.identity)?;
        let key_pair = SessionEphemeralKeyPair::generate().map_err(protocol_error)?;
        let ready = SessionReadyPayload::for_hello_with_cipher_preference(
            &hello,
            local_identity.clone(),
            key_pair.public_key.clone(),
            &default_session_cipher_preference(),
        )
        .map_err(protocol_error)?;
        write_session_ready(stream, &ready).map_err(network_error)?;
        let handshake =
            VerifiedSessionHandshake::from_ready(&hello, &ready).map_err(protocol_error)?;
        let peer_binding = read_session_identity_binding(stream).map_err(network_error)?;
        let expected_peer_binding =
            SessionIdentityBinding::for_initiator(&handshake).map_err(protocol_error)?;
        peer_binding
            .verify(&expected_peer_binding)
            .map_err(protocol_error)?;
        verify_peer(&hello.identity, &peer_binding)?;
        let local_binding =
            SessionIdentityBinding::for_responder(&handshake).map_err(protocol_error)?;
        write_session_identity_binding(
            stream,
            &sign_binding(local_binding).map_err(|error| error.to_string())?,
        )
        .map_err(network_error)?;
        let keys = derive_local_keys(
            &handshake,
            local_identity,
            &key_pair,
            &hello.ephemeral_public_key,
        )?;
        Ok((
            Self::new(hello.session_id, ready.cipher, keys),
            hello.identity,
        ))
    }

    pub fn write_payload<T: serde::Serialize>(
        &mut self,
        stream: &mut (impl Write + Read),
        kind: MessageKind,
        payload: &T,
    ) -> Result<(), String> {
        let header = self
            .counters
            .next_send_header(&self.cipher, SessionFrameKind::Control)
            .map_err(protocol_error)?;
        let message_id = format!("{}:remote-{}", self.session_id, self.message_counter);
        self.message_counter = self.message_counter.saturating_add(1);
        write_session_control_payload(
            stream,
            self.session_id.clone(),
            message_id,
            &self.keys,
            header,
            kind,
            payload,
        )
        .map_err(network_error)
    }

    pub fn read_payload_once<T: for<'de> serde::Deserialize<'de>>(
        &mut self,
        stream: &mut (impl Read + Write),
        kind: MessageKind,
    ) -> Result<T, String> {
        read_session_control_payload_kind_once(stream, &self.keys, &mut self.receive_window, kind)
            .map_err(network_error)
    }

    fn new(session_id: String, cipher: String, keys: SessionKeyMaterial) -> Self {
        Self {
            session_id,
            cipher,
            keys,
            counters: SessionTrafficCounters::default(),
            receive_window: SessionReplayWindow::default(),
            message_counter: 0,
        }
    }
}

fn derive_local_keys(
    handshake: &VerifiedSessionHandshake,
    local_identity: &DeviceIdentity,
    key_pair: &SessionEphemeralKeyPair,
    peer_public_key: &str,
) -> Result<SessionKeyMaterial, String> {
    let shared_secret = key_pair
        .shared_secret_from_peer_public_key(peer_public_key)
        .map_err(protocol_error)?;
    handshake
        .key_derivation_context_for_local_device(&local_identity.device_id)
        .map_err(protocol_error)?
        .derive_key_material(&shared_secret)
        .map_err(protocol_error)
}

fn require_command_identity(identity: &DeviceIdentity) -> Result<(), String> {
    identity
        .require_capability(Capability::EncryptedSession)
        .map_err(protocol_error)?;
    identity
        .require_capability(Capability::AgentCommand)
        .map_err(protocol_error)
}

fn require_host_identity(identity: &DeviceIdentity) -> Result<(), String> {
    require_command_identity(identity)?;
    identity
        .require_capability(Capability::DesktopAgentHost)
        .map_err(protocol_error)
}

fn new_session_id() -> Result<String, String> {
    let mut random = [0_u8; 16];
    getrandom::fill(&mut random).map_err(|error| error.to_string())?;
    Ok(format!("remote-{}", hex::encode(random)))
}

fn protocol_error(error: nekolink_protocol::ProtocolError) -> String {
    error.message
}

fn network_error(error: NekoDropError) -> String {
    error.to_string()
}
