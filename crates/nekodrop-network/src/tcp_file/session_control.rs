//! Encrypted session control envelopes and session transfer offer/decision/complete IO.

use super::*;

pub fn write_session_control_envelope(
    stream: &mut impl Write,
    envelope: &Envelope<EncryptedSessionPayload>,
) -> NekoDropResult<()> {
    envelope
        .validate_kind(MessageKind::SessionControl)
        .map_err(protocol_error_to_network)?;
    write_json_frame(stream, envelope)
}

pub fn write_session_control_payload<T: Serialize>(
    stream: &mut impl Write,
    session_id: impl Into<String>,
    message_id: impl Into<String>,
    keys: &nekolink_protocol::SessionKeyMaterial,
    header: nekolink_protocol::SessionTrafficFrameHeader,
    inner_kind: MessageKind,
    payload: &T,
) -> NekoDropResult<()> {
    let envelope = EncryptedSessionPayload::seal_control(
        session_id, message_id, keys, header, inner_kind, payload,
    )
    .map_err(protocol_error_to_network)?;
    write_session_control_envelope(stream, &envelope)
}

pub fn read_session_control_envelope(
    stream: &mut impl Read,
) -> NekoDropResult<Envelope<EncryptedSessionPayload>> {
    let envelope: Envelope<EncryptedSessionPayload> = read_json_frame(stream)?;
    envelope
        .validate_kind(MessageKind::SessionControl)
        .map_err(protocol_error_to_network)?;
    Ok(envelope)
}

pub fn read_session_control_payload<T: for<'de> Deserialize<'de>>(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
) -> NekoDropResult<T> {
    let envelope = read_session_control_envelope(stream)?;
    EncryptedSessionPayload::open_control(&envelope, keys).map_err(protocol_error_to_network)
}

pub fn read_session_control_payload_once<T: for<'de> Deserialize<'de>>(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
    replay_window: &mut nekolink_protocol::SessionReplayWindow,
) -> NekoDropResult<T> {
    let envelope = read_session_control_envelope(stream)?;
    EncryptedSessionPayload::open_control_once(&envelope, keys, replay_window)
        .map_err(protocol_error_to_network)
}

pub fn read_session_control_payload_kind_once<T: for<'de> Deserialize<'de>>(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
    replay_window: &mut nekolink_protocol::SessionReplayWindow,
    expected_inner_kind: MessageKind,
) -> NekoDropResult<T> {
    let envelope = read_session_control_envelope(stream)?;
    if envelope.payload.inner_kind != expected_inner_kind {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::UnexpectedMessageKind,
            format!(
                "unexpected encrypted control kind: expected {}, got {}",
                expected_inner_kind.as_str(),
                envelope.payload.inner_kind.as_str()
            ),
        )));
    }
    EncryptedSessionPayload::open_control_once(&envelope, keys, replay_window)
        .map_err(protocol_error_to_network)
}

pub fn read_session_control_payload_kind<T: for<'de> Deserialize<'de>>(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
    expected_inner_kind: MessageKind,
) -> NekoDropResult<T> {
    let envelope = read_session_control_envelope(stream)?;
    if envelope.payload.inner_kind != expected_inner_kind {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::UnexpectedMessageKind,
            format!(
                "unexpected encrypted control kind: expected {}, got {}",
                expected_inner_kind.as_str(),
                envelope.payload.inner_kind.as_str()
            ),
        )));
    }
    EncryptedSessionPayload::open_control(&envelope, keys).map_err(protocol_error_to_network)
}

pub fn write_session_transfer_offer(
    stream: &mut impl Write,
    session_id: impl Into<String>,
    message_id: impl Into<String>,
    keys: &nekolink_protocol::SessionKeyMaterial,
    header: nekolink_protocol::SessionTrafficFrameHeader,
    offer: &TransferOffer,
) -> NekoDropResult<()> {
    offer.validate().map_err(protocol_error_to_network)?;
    write_session_control_payload(
        stream,
        session_id,
        message_id,
        keys,
        header,
        MessageKind::FileOffer,
        offer,
    )
}

pub fn read_session_transfer_offer(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
) -> NekoDropResult<TransferOffer> {
    let offer: TransferOffer =
        read_session_control_payload_kind(stream, keys, MessageKind::FileOffer)?;
    offer.validate().map_err(protocol_error_to_network)?;
    Ok(offer)
}

pub fn read_session_transfer_offer_once(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
    replay_window: &mut nekolink_protocol::SessionReplayWindow,
) -> NekoDropResult<TransferOffer> {
    let offer: TransferOffer = read_session_control_payload_kind_once(
        stream,
        keys,
        replay_window,
        MessageKind::FileOffer,
    )?;
    offer.validate().map_err(protocol_error_to_network)?;
    Ok(offer)
}

pub fn write_session_transfer_decision(
    stream: &mut impl Write,
    session_id: impl Into<String>,
    message_id: impl Into<String>,
    keys: &nekolink_protocol::SessionKeyMaterial,
    header: nekolink_protocol::SessionTrafficFrameHeader,
    decision: &TransferDecision,
) -> NekoDropResult<()> {
    decision.validate().map_err(protocol_error_to_network)?;
    let kind = if decision.accepted {
        MessageKind::FileAccept
    } else {
        MessageKind::FileDecline
    };
    write_session_control_payload(stream, session_id, message_id, keys, header, kind, decision)
}

pub fn read_session_transfer_decision(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
) -> NekoDropResult<TransferDecision> {
    let envelope = read_session_control_envelope(stream)?;
    if !matches!(
        envelope.payload.inner_kind,
        MessageKind::FileAccept | MessageKind::FileDecline
    ) {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::UnexpectedMessageKind,
            format!(
                "unexpected encrypted transfer decision kind: {}",
                envelope.payload.inner_kind.as_str()
            ),
        )));
    }
    let decision: TransferDecision = EncryptedSessionPayload::open_control(&envelope, keys)
        .map_err(protocol_error_to_network)?;
    decision.validate().map_err(protocol_error_to_network)?;
    if decision.accepted && envelope.payload.inner_kind != MessageKind::FileAccept {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "accepted encrypted transfer decision must use file.accept",
        )));
    }
    if !decision.accepted && envelope.payload.inner_kind != MessageKind::FileDecline {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "declined encrypted transfer decision must use file.decline",
        )));
    }
    Ok(decision)
}

pub fn read_session_transfer_decision_once(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
    replay_window: &mut nekolink_protocol::SessionReplayWindow,
) -> NekoDropResult<TransferDecision> {
    let envelope = read_session_control_envelope(stream)?;
    if !matches!(
        envelope.payload.inner_kind,
        MessageKind::FileAccept | MessageKind::FileDecline
    ) {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::UnexpectedMessageKind,
            format!(
                "unexpected encrypted transfer decision kind: {}",
                envelope.payload.inner_kind.as_str()
            ),
        )));
    }
    let decision: TransferDecision =
        EncryptedSessionPayload::open_control_once(&envelope, keys, replay_window)
            .map_err(protocol_error_to_network)?;
    decision.validate().map_err(protocol_error_to_network)?;
    if decision.accepted && envelope.payload.inner_kind != MessageKind::FileAccept {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "accepted encrypted transfer decision must use file.accept",
        )));
    }
    if !decision.accepted && envelope.payload.inner_kind != MessageKind::FileDecline {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "declined encrypted transfer decision must use file.decline",
        )));
    }
    Ok(decision)
}

pub fn write_session_transfer_complete(
    stream: &mut impl Write,
    session_id: impl Into<String>,
    message_id: impl Into<String>,
    keys: &nekolink_protocol::SessionKeyMaterial,
    header: nekolink_protocol::SessionTrafficFrameHeader,
    complete: &TransferCompletePayload,
) -> NekoDropResult<()> {
    complete.validate().map_err(protocol_error_to_network)?;
    write_session_control_payload(
        stream,
        session_id,
        message_id,
        keys,
        header,
        MessageKind::TransferComplete,
        complete,
    )
}

pub fn read_session_transfer_complete_once(
    stream: &mut impl Read,
    keys: &nekolink_protocol::SessionKeyMaterial,
    replay_window: &mut nekolink_protocol::SessionReplayWindow,
) -> NekoDropResult<TransferCompletePayload> {
    let complete: TransferCompletePayload = read_session_control_payload_kind_once(
        stream,
        keys,
        replay_window,
        MessageKind::TransferComplete,
    )?;
    complete.validate().map_err(protocol_error_to_network)?;
    Ok(complete)
}
