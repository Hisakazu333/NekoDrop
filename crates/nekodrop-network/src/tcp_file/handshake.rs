//! Device hello, session hello/ready and session identity binding frame IO.

use super::*;

pub fn write_device_hello(stream: &mut impl Write, hello: &DeviceHello) -> NekoDropResult<()> {
    hello.validate().map_err(protocol_error_to_network)?;
    let envelope = Envelope::new(
        hello.identity.device_id.clone(),
        format!("{}:hello", hello.identity.device_id),
        MessageKind::DeviceHello,
        hello.clone(),
    )
    .with_capabilities(hello.identity.capabilities.clone());
    write_json_frame(stream, &envelope)
}

pub fn read_device_hello(stream: &mut impl Read) -> NekoDropResult<DeviceHello> {
    let envelope: Envelope<DeviceHello> = read_json_frame(stream)?;
    envelope
        .validate_kind(MessageKind::DeviceHello)
        .map_err(protocol_error_to_network)?;
    let hello = envelope.payload;
    hello.validate().map_err(protocol_error_to_network)?;
    Ok(hello)
}

pub fn write_session_hello(
    stream: &mut impl Write,
    hello: &SessionHelloPayload,
) -> NekoDropResult<()> {
    hello.validate().map_err(protocol_error_to_network)?;
    let envelope = Envelope::new(
        hello.session_id.clone(),
        format!("{}:session-hello", hello.session_id),
        MessageKind::SessionHello,
        hello.clone(),
    )
    .with_capabilities([Capability::EncryptedSession]);
    write_json_frame(stream, &envelope)
}

pub fn read_session_hello(stream: &mut impl Read) -> NekoDropResult<SessionHelloPayload> {
    let envelope: Envelope<SessionHelloPayload> = read_json_frame(stream)?;
    envelope
        .validate_kind(MessageKind::SessionHello)
        .map_err(protocol_error_to_network)?;
    let hello = envelope.payload;
    hello.validate().map_err(protocol_error_to_network)?;
    Ok(hello)
}

pub fn write_session_ready(
    stream: &mut impl Write,
    ready: &SessionReadyPayload,
) -> NekoDropResult<()> {
    ready.validate().map_err(protocol_error_to_network)?;
    let envelope = Envelope::new(
        ready.session_id.clone(),
        format!("{}:session-ready", ready.session_id),
        MessageKind::SessionReady,
        ready.clone(),
    )
    .with_capabilities([Capability::EncryptedSession]);
    write_json_frame(stream, &envelope)
}

pub fn read_session_ready(stream: &mut impl Read) -> NekoDropResult<SessionReadyPayload> {
    let envelope: Envelope<SessionReadyPayload> = read_json_frame(stream)?;
    envelope
        .validate_kind(MessageKind::SessionReady)
        .map_err(protocol_error_to_network)?;
    let ready = envelope.payload;
    ready.validate().map_err(protocol_error_to_network)?;
    Ok(ready)
}

pub fn read_verified_session_ready(
    stream: &mut impl Read,
    hello: &SessionHelloPayload,
) -> NekoDropResult<SessionReadyPayload> {
    let ready = read_session_ready(stream)?;
    ready
        .verify_for_hello(hello)
        .map_err(protocol_error_to_network)?;
    Ok(ready)
}

pub fn write_session_identity_binding(
    stream: &mut impl Write,
    signed_binding: &SignedSessionIdentityBinding,
) -> NekoDropResult<()> {
    signed_binding
        .validate()
        .map_err(protocol_error_to_network)?;
    let session_id = signed_binding.binding.session_id.clone();
    let message_id = format!(
        "{}:session-identity-{}",
        session_id,
        signed_binding.binding.role.as_str()
    );
    let envelope = Envelope::new(
        session_id,
        message_id,
        MessageKind::SessionIdentity,
        signed_binding.clone(),
    )
    .with_capabilities([Capability::EncryptedSession]);
    write_json_frame(stream, &envelope)
}

pub fn read_session_identity_binding(
    stream: &mut impl Read,
) -> NekoDropResult<SignedSessionIdentityBinding> {
    let envelope: Envelope<SignedSessionIdentityBinding> = read_json_frame(stream)?;
    envelope
        .validate_kind(MessageKind::SessionIdentity)
        .map_err(protocol_error_to_network)?;
    let signed_binding = envelope.payload;
    signed_binding
        .validate()
        .map_err(protocol_error_to_network)?;
    Ok(signed_binding)
}
