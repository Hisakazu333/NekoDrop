//! Plain control frames: transfer offer/decision, pairing and incoming first-frame dispatch.

use super::*;

pub fn write_transfer_offer(stream: &mut impl Write, offer: &TransferOffer) -> NekoDropResult<()> {
    offer.validate().map_err(protocol_error_to_network)?;
    let envelope = Envelope::new(
        offer.transfer_id.clone(),
        format!("{}:offer", offer.transfer_id),
        MessageKind::FileOffer,
        offer.clone(),
    )
    .with_capabilities([Capability::FileTransfer, Capability::FileSha256]);
    write_json_frame(stream, &envelope)
}

pub fn read_transfer_offer(stream: &mut impl Read) -> NekoDropResult<TransferOffer> {
    let envelope: Envelope<TransferOffer> = read_json_frame(stream)?;
    envelope
        .validate_kind(MessageKind::FileOffer)
        .map_err(protocol_error_to_network)?;
    let offer = envelope.payload;
    offer.validate().map_err(protocol_error_to_network)?;
    Ok(offer)
}

pub fn write_pairing_request(
    stream: &mut impl Write,
    request: &PairingRequestPayload,
) -> NekoDropResult<()> {
    request.validate().map_err(protocol_error_to_network)?;
    let envelope = Envelope::new(
        request.request_id.clone(),
        format!("{}:pairing-request", request.request_id),
        MessageKind::PairingRequest,
        request.clone(),
    )
    .with_capabilities([Capability::DevicePairing]);
    write_json_frame(stream, &envelope)
}

pub fn read_incoming_control_frame(stream: &mut impl Read) -> NekoDropResult<IncomingControlFrame> {
    let envelope: Envelope<serde_json::Value> = read_json_frame(stream)?;
    envelope.validate().map_err(protocol_error_to_network)?;
    match envelope.kind {
        MessageKind::DeviceHello => {
            let hello =
                serde_json::from_value::<DeviceHello>(envelope.payload).map_err(|error| {
                    NekoDropError::Network(format!("failed to decode device hello: {error}"))
                })?;
            hello.validate().map_err(protocol_error_to_network)?;
            Ok(IncomingControlFrame::DeviceHello(hello))
        }
        MessageKind::SessionHello => {
            let hello = serde_json::from_value::<SessionHelloPayload>(envelope.payload).map_err(
                |error| NekoDropError::Network(format!("failed to decode session hello: {error}")),
            )?;
            hello.validate().map_err(protocol_error_to_network)?;
            Ok(IncomingControlFrame::SessionHello(hello))
        }
        MessageKind::FileOffer => {
            let offer =
                serde_json::from_value::<TransferOffer>(envelope.payload).map_err(|error| {
                    NekoDropError::Network(format!("failed to decode transfer offer: {error}"))
                })?;
            offer.validate().map_err(protocol_error_to_network)?;
            Ok(IncomingControlFrame::FileOffer(offer))
        }
        MessageKind::PairingRequest => {
            let request = serde_json::from_value::<PairingRequestPayload>(envelope.payload)
                .map_err(|error| {
                    NekoDropError::Network(format!("failed to decode pairing request: {error}"))
                })?;
            request.validate().map_err(protocol_error_to_network)?;
            Ok(IncomingControlFrame::PairingRequest(request))
        }
        _ => Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::UnexpectedMessageKind,
            format!("unexpected first frame kind: {}", envelope.kind.as_str()),
        ))),
    }
}

pub fn write_pairing_decision(
    stream: &mut impl Write,
    request_id: &str,
    decision: &PairingDecisionPayload,
) -> NekoDropResult<()> {
    let kind = if decision.accepted {
        MessageKind::PairingAccept
    } else {
        MessageKind::PairingReject
    };
    let envelope = Envelope::new(
        request_id,
        format!("{request_id}:pairing-decision"),
        kind,
        decision.clone(),
    )
    .with_capabilities([Capability::DevicePairing]);
    write_json_frame(stream, &envelope)
}

pub fn read_pairing_decision(stream: &mut impl Read) -> NekoDropResult<PairingDecisionPayload> {
    let envelope: Envelope<PairingDecisionPayload> = read_json_frame(stream)?;
    envelope.validate().map_err(protocol_error_to_network)?;
    if !matches!(
        envelope.kind,
        MessageKind::PairingAccept | MessageKind::PairingReject
    ) {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::UnexpectedMessageKind,
            format!(
                "unexpected pairing decision kind: {}",
                envelope.kind.as_str()
            ),
        )));
    }
    let decision = envelope.payload;
    if decision.accepted && envelope.kind != MessageKind::PairingAccept {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "accepted pairing decision must use pairing.accept",
        )));
    }
    if !decision.accepted && envelope.kind != MessageKind::PairingReject {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "rejected pairing decision must use pairing.reject",
        )));
    }
    Ok(decision)
}

pub fn write_transfer_decision(
    stream: &mut impl Write,
    decision: &TransferDecision,
) -> NekoDropResult<()> {
    write_transfer_decision_for_transfer(stream, "transfer-decision", decision)
}

pub fn write_transfer_decision_for_transfer(
    stream: &mut impl Write,
    transfer_id: &str,
    decision: &TransferDecision,
) -> NekoDropResult<()> {
    decision.validate().map_err(protocol_error_to_network)?;
    let kind = if decision.accepted {
        MessageKind::FileAccept
    } else {
        MessageKind::FileDecline
    };
    let envelope = Envelope::new(
        transfer_id,
        format!("{transfer_id}:decision"),
        kind,
        decision.clone(),
    )
    .with_capabilities([Capability::FileTransfer]);
    write_json_frame(stream, &envelope)
}

pub fn read_transfer_decision(stream: &mut impl Read) -> NekoDropResult<TransferDecision> {
    let envelope: Envelope<TransferDecision> = read_json_frame(stream)?;
    envelope.validate().map_err(protocol_error_to_network)?;
    if !matches!(
        envelope.kind,
        MessageKind::FileAccept | MessageKind::FileDecline
    ) {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::UnexpectedMessageKind,
            format!("unexpected decision kind: {}", envelope.kind.as_str()),
        )));
    }
    let decision = envelope.payload;
    decision.validate().map_err(protocol_error_to_network)?;
    if decision.accepted && envelope.kind != MessageKind::FileAccept {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "accepted decision must use file.accept",
        )));
    }
    if !decision.accepted && envelope.kind != MessageKind::FileDecline {
        return Err(protocol_error_to_network(ProtocolError::new(
            ErrorCode::InvalidPayload,
            "declined decision must use file.decline",
        )));
    }
    Ok(decision)
}
