//! Incoming transfer entry points and first-frame dispatch for plain and session receivers.

use super::*;

pub fn accept_transfer(
    listener: &TcpListener,
    receive_dir: &Path,
) -> NekoDropResult<TransferReceiveReport> {
    accept_transfer_with_decision(listener, receive_dir, |_| true, |_| {})
}

pub fn accept_transfer_with_bundle_staging(
    listener: &TcpListener,
    receive_dir: &Path,
    bundle_staging_root: &Path,
) -> NekoDropResult<TransferReceiveReport> {
    accept_transfer_with_decision_and_bundle_staging(
        listener,
        receive_dir,
        bundle_staging_root,
        |_| true,
        |_| {},
    )
}

pub fn accept_transfer_with_decision<D, P>(
    listener: &TcpListener,
    receive_dir: &Path,
    decide: D,
    on_progress: P,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
{
    let (mut stream, _) = listener.accept().map_err(|error| {
        NekoDropError::Network(format!("failed to accept TCP connection: {error}"))
    })?;
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    accept_transfer_stream_with_decision(&mut stream, receive_dir, decide, on_progress)
}

pub fn accept_transfer_with_decision_and_bundle_staging<D, P>(
    listener: &TcpListener,
    receive_dir: &Path,
    bundle_staging_root: &Path,
    decide: D,
    on_progress: P,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
{
    let (mut stream, _) = listener.accept().map_err(|error| {
        NekoDropError::Network(format!("failed to accept TCP connection: {error}"))
    })?;
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    accept_transfer_stream_with_decision_and_bundle_staging(
        &mut stream,
        receive_dir,
        bundle_staging_root,
        decide,
        on_progress,
    )
}

pub fn accept_transfer_stream_with_decision<D, P>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    decide: D,
    on_progress: P,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
{
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    match read_incoming_control_frame(stream)? {
        IncomingControlFrame::FileOffer(offer) => accept_transfer_offer_stream_with_decision(
            stream,
            receive_dir,
            offer,
            decide,
            on_progress,
        ),
        IncomingControlFrame::SessionHello(_) => Err(NekoDropError::Network(
            "session hello requires encrypted control receive entry".into(),
        )),
        IncomingControlFrame::DeviceHello(_) => Err(NekoDropError::Network(
            "device hello is not a transfer offer".into(),
        )),
        IncomingControlFrame::PairingRequest(_) => Err(NekoDropError::Network(
            "pairing request is not a transfer offer".into(),
        )),
    }
}

pub fn accept_transfer_stream_with_decision_and_bundle_staging<D, P>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    _bundle_staging_root: &Path,
    decide: D,
    on_progress: P,
) -> NekoDropResult<TransferReceiveReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    P: FnMut(TransferProgressEvent),
{
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    match read_incoming_control_frame(stream)? {
        IncomingControlFrame::FileOffer(offer) => accept_transfer_offer_stream_with_decision(
            stream,
            receive_dir,
            offer,
            decide,
            on_progress,
        ),
        IncomingControlFrame::SessionHello(_) => Err(NekoDropError::Network(
            "session hello requires encrypted control receive entry".into(),
        )),
        IncomingControlFrame::DeviceHello(_) => Err(NekoDropError::Network(
            "device hello is not a transfer offer".into(),
        )),
        IncomingControlFrame::PairingRequest(_) => Err(NekoDropError::Network(
            "pairing request is not a transfer offer".into(),
        )),
    }
}

pub fn accept_incoming_stream<D, H, P>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    decide: D,
    handle_pairing: H,
    on_progress: P,
) -> NekoDropResult<IncomingSessionReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    H: FnOnce(&PairingRequestPayload) -> PairingDecisionPayload,
    P: FnMut(TransferProgressEvent),
{
    accept_incoming_stream_with_cancel(
        stream,
        receive_dir,
        decide,
        handle_pairing,
        on_progress,
        || false,
    )
}

pub fn accept_incoming_stream_with_cancel<D, H, P, C>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    decide: D,
    handle_pairing: H,
    on_progress: P,
    should_cancel: C,
) -> NekoDropResult<IncomingSessionReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    H: FnOnce(&PairingRequestPayload) -> PairingDecisionPayload,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    let frame = read_incoming_control_frame(stream)?;
    accept_plain_incoming_frame_with_cancel(
        stream,
        receive_dir,
        None,
        frame,
        decide,
        handle_pairing,
        on_progress,
        should_cancel,
    )
}

pub fn accept_incoming_stream_with_encrypted_control_and_cancel<D, H, P, C>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    receiver_identity: &DeviceIdentity,
    decide: D,
    handle_pairing: H,
    on_progress: P,
    mut should_cancel: C,
) -> NekoDropResult<IncomingSessionReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    H: FnOnce(&PairingRequestPayload) -> PairingDecisionPayload,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    match read_incoming_control_frame(stream)? {
        IncomingControlFrame::SessionHello(hello) => {
            let mut session = accept_responder_session(stream, receiver_identity, hello)?;
            let offer = session.read_transfer_offer(stream)?;
            accept_transfer_offer_stream_with_encrypted_decision_and_cancel(
                stream,
                receive_dir,
                None,
                offer,
                TransferSecurityMode::EncryptedSession,
                session,
                decide,
                on_progress,
                &mut should_cancel,
            )
            .map(IncomingSessionReport::Transfer)
        }
        frame => accept_plain_incoming_frame_with_cancel(
            stream,
            receive_dir,
            None,
            frame,
            decide,
            handle_pairing,
            on_progress,
            should_cancel,
        ),
    }
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
pub fn accept_incoming_stream_with_encrypted_control_bundle_staging_and_cancel<D, H, P, C>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: &Path,
    receiver_identity: &DeviceIdentity,
    decide: D,
    handle_pairing: H,
    on_progress: P,
    mut should_cancel: C,
) -> NekoDropResult<IncomingSessionReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    H: FnOnce(&PairingRequestPayload) -> PairingDecisionPayload,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    match read_incoming_control_frame(stream)? {
        IncomingControlFrame::SessionHello(hello) => {
            let mut session = accept_responder_session(stream, receiver_identity, hello)?;
            let offer = session.read_transfer_offer(stream)?;
            accept_transfer_offer_stream_with_encrypted_decision_and_cancel(
                stream,
                receive_dir,
                Some(bundle_staging_root),
                offer,
                TransferSecurityMode::EncryptedSession,
                session,
                decide,
                on_progress,
                &mut should_cancel,
            )
            .map(IncomingSessionReport::Transfer)
        }
        frame => accept_plain_incoming_frame_with_cancel(
            stream,
            receive_dir,
            None,
            frame,
            decide,
            handle_pairing,
            on_progress,
            should_cancel,
        ),
    }
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
pub fn accept_incoming_stream_with_authenticated_control_bundle_staging_and_cancel<D, H, P, S, C>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: &Path,
    receiver_identity: &DeviceIdentity,
    sign_identity_binding: S,
    decide: D,
    handle_pairing: H,
    on_progress: P,
    should_cancel: C,
) -> NekoDropResult<IncomingSessionReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    H: FnOnce(&PairingRequestPayload) -> PairingDecisionPayload,
    P: FnMut(TransferProgressEvent),
    S: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
    C: FnMut() -> bool,
{
    accept_incoming_stream_with_authenticated_control_bundle_staging_peer_verifier_and_cancel(
        stream,
        receive_dir,
        bundle_staging_root,
        receiver_identity,
        sign_identity_binding,
        |_, _| Ok(()),
        decide,
        handle_pairing,
        on_progress,
        should_cancel,
    )
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
pub fn accept_incoming_stream_with_authenticated_control_bundle_staging_peer_verifier_and_cancel<
    D,
    H,
    P,
    S,
    V,
    C,
>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: &Path,
    receiver_identity: &DeviceIdentity,
    sign_identity_binding: S,
    verify_peer_identity: V,
    decide: D,
    handle_pairing: H,
    on_progress: P,
    mut should_cancel: C,
) -> NekoDropResult<IncomingSessionReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    H: FnOnce(&PairingRequestPayload) -> PairingDecisionPayload,
    P: FnMut(TransferProgressEvent),
    S: FnMut(SessionIdentityBinding) -> NekoDropResult<SignedSessionIdentityBinding>,
    V: FnMut(&DeviceIdentity, &SignedSessionIdentityBinding) -> NekoDropResult<()>,
    C: FnMut() -> bool,
{
    stream.set_io_timeout(TCP_IO_STALL_TIMEOUT)?;
    match read_incoming_control_frame(stream)? {
        IncomingControlFrame::SessionHello(hello) => {
            let mut session = accept_authenticated_responder_session_with_peer_verifier(
                stream,
                receiver_identity,
                hello,
                sign_identity_binding,
                verify_peer_identity,
            )?;
            let offer = session.read_transfer_offer(stream)?;
            accept_transfer_offer_stream_with_encrypted_decision_and_cancel(
                stream,
                receive_dir,
                Some(bundle_staging_root),
                offer,
                TransferSecurityMode::AuthenticatedEncryptedSession,
                session,
                decide,
                on_progress,
                &mut should_cancel,
            )
            .map(IncomingSessionReport::Transfer)
        }
        frame => accept_plain_incoming_frame_with_cancel(
            stream,
            receive_dir,
            None,
            frame,
            decide,
            handle_pairing,
            on_progress,
            should_cancel,
        ),
    }
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
fn accept_plain_incoming_frame_with_cancel<D, H, P, C>(
    stream: &mut TcpStream,
    receive_dir: &Path,
    bundle_staging_root: Option<&Path>,
    frame: IncomingControlFrame,
    decide: D,
    handle_pairing: H,
    on_progress: P,
    should_cancel: C,
) -> NekoDropResult<IncomingSessionReport>
where
    D: FnOnce(&TransferOffer) -> bool,
    H: FnOnce(&PairingRequestPayload) -> PairingDecisionPayload,
    P: FnMut(TransferProgressEvent),
    C: FnMut() -> bool,
{
    match frame {
        IncomingControlFrame::DeviceHello(_) => Err(NekoDropError::Network(
            "device hello is not a transfer or pairing request".into(),
        )),
        IncomingControlFrame::SessionHello(_) => Err(NekoDropError::Network(
            "session hello requires encrypted control handling".into(),
        )),
        IncomingControlFrame::FileOffer(offer) => {
            accept_transfer_offer_stream_with_decision_and_cancel(
                stream,
                receive_dir,
                bundle_staging_root,
                offer,
                decide,
                on_progress,
                should_cancel,
            )
            .map(IncomingSessionReport::Transfer)
        }
        IncomingControlFrame::PairingRequest(request) => {
            let decision = handle_pairing(&request);
            write_pairing_decision(stream, &request.request_id, &decision)?;
            Ok(IncomingSessionReport::Pairing(decision))
        }
    }
}
