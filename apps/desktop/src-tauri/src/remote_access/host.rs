use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use nekolink_protocol::{DeviceIdentity, MessageKind, SignedSessionIdentityBinding};

use crate::device_identity::LocalDeviceIdentity;
use crate::trusted_devices::TrustedDeviceRecord;

use super::runtime::RemoteAccessRuntime;
use super::session::AuthenticatedSession;
use super::types::{RemoteAccessRequest, RemoteAccessResponse};
use super::REMOTE_ACCESS_PORT;

const MAX_REMOTE_ACCESS_CONNECTIONS: usize = 8;
const REMOTE_ACCESS_IO_TIMEOUT: Duration = Duration::from_secs(15);

pub fn start_remote_access_listener(
    runtime: Arc<Mutex<RemoteAccessRuntime>>,
    local_device_identity: LocalDeviceIdentity,
    trusted_devices: Arc<Mutex<Vec<TrustedDeviceRecord>>>,
) -> Result<(), String> {
    let listener = TcpListener::bind(("0.0.0.0", REMOTE_ACCESS_PORT))
        .map_err(|error| format!("无法启动远程工作区监听：{error}"))?;
    listener
        .set_nonblocking(true)
        .map_err(|error| format!("无法设置远程工作区监听状态：{error}"))?;
    thread::Builder::new()
        .name("nekodrop-remote-access".to_string())
        .spawn(move || {
            accept_remote_access_connections(
                listener,
                runtime,
                local_device_identity,
                trusted_devices,
            )
        })
        .map_err(|error| format!("无法启动远程工作区线程：{error}"))?;
    Ok(())
}

fn accept_remote_access_connections(
    listener: TcpListener,
    runtime: Arc<Mutex<RemoteAccessRuntime>>,
    local_device_identity: LocalDeviceIdentity,
    trusted_devices: Arc<Mutex<Vec<TrustedDeviceRecord>>>,
) {
    let active_connections = Arc::new(AtomicUsize::new(0));
    let mut last_trust_prune = Instant::now();
    loop {
        if last_trust_prune.elapsed() >= Duration::from_secs(2) {
            if let Ok(trusted_devices) = trusted_devices.lock() {
                let trusted_ids = trusted_devices
                    .iter()
                    .map(|record| record.device_id.clone())
                    .collect::<Vec<_>>();
                if let Ok(mut runtime) = runtime.lock() {
                    runtime.prune_untrusted_peers(&trusted_ids);
                }
            }
            last_trust_prune = Instant::now();
        }
        match listener.accept() {
            Ok((stream, _)) => {
                if active_connections.fetch_add(1, Ordering::AcqRel)
                    >= MAX_REMOTE_ACCESS_CONNECTIONS
                {
                    active_connections.fetch_sub(1, Ordering::AcqRel);
                    continue;
                }
                let runtime = runtime.clone();
                let local_device_identity = local_device_identity.clone();
                let trusted_devices = trusted_devices.clone();
                let failed_spawn_counter = active_connections.clone();
                let connection_counter = active_connections.clone();
                let spawn_result = thread::Builder::new()
                    .name("nekodrop-remote-request".to_string())
                    .spawn(move || {
                        let _connection = ActiveConnection(connection_counter);
                        let _ = handle_remote_access_request(
                            stream,
                            &runtime,
                            &local_device_identity,
                            &trusted_devices,
                        );
                    });
                if spawn_result.is_err() {
                    failed_spawn_counter.fetch_sub(1, Ordering::AcqRel);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                thread::sleep(Duration::from_millis(100));
            }
            Err(error) => {
                eprintln!("nekodrop: remote access listener failed: {error}");
                thread::sleep(Duration::from_millis(500));
            }
        }
    }
}

struct ActiveConnection(Arc<AtomicUsize>);

impl Drop for ActiveConnection {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::AcqRel);
    }
}

fn handle_remote_access_request(
    mut stream: TcpStream,
    runtime: &Arc<Mutex<RemoteAccessRuntime>>,
    local_device_identity: &LocalDeviceIdentity,
    trusted_devices: &Arc<Mutex<Vec<TrustedDeviceRecord>>>,
) -> Result<(), String> {
    stream
        .set_nodelay(true)
        .map_err(|error| error.to_string())?;
    stream
        .set_read_timeout(Some(REMOTE_ACCESS_IO_TIMEOUT))
        .map_err(|error| error.to_string())?;
    stream
        .set_write_timeout(Some(REMOTE_ACCESS_IO_TIMEOUT))
        .map_err(|error| error.to_string())?;
    let local_identity = local_device_identity.public_identity();
    let trusted_devices_for_handshake = trusted_devices.clone();
    let sign_identity = local_device_identity.clone();
    let (mut session, peer_identity) = AuthenticatedSession::accept_responder(
        &mut stream,
        &local_identity,
        move |binding| sign_identity.sign_session_identity_binding(binding),
        move |identity, binding| {
            let records = trusted_devices_for_handshake
                .lock()
                .map_err(|error| error.to_string())?;
            verify_trusted_peer(&records, identity, binding)
        },
    )?;
    let request: RemoteAccessRequest =
        session.read_payload_once(&mut stream, MessageKind::AgentCommand)?;
    verify_current_trust(&trusted_devices, &peer_identity)?;
    let response = runtime
        .lock()
        .map_err(|error| error.to_string())?
        .handle(&peer_identity.device_id, request);
    session.write_payload(&mut stream, MessageKind::AgentResult, &response)
}

fn verify_current_trust(
    trusted_devices: &Arc<Mutex<Vec<TrustedDeviceRecord>>>,
    identity: &DeviceIdentity,
) -> Result<(), String> {
    let records = trusted_devices.lock().map_err(|error| error.to_string())?;
    let record = records
        .iter()
        .find(|record| record.device_id == identity.device_id)
        .ok_or_else(|| "远程设备已从可信设备列表移除".to_string())?;
    if record.public_key_fingerprint != identity.public_key_fingerprint {
        return Err("远程设备的身份密钥与当前可信记录不一致".to_string());
    }
    Ok(())
}

fn verify_trusted_peer(
    records: &[TrustedDeviceRecord],
    identity: &DeviceIdentity,
    binding: &SignedSessionIdentityBinding,
) -> Result<(), String> {
    let record = records
        .iter()
        .find(|record| record.device_id == identity.device_id)
        .ok_or_else(|| "远程工作区只接受已配对的可信设备".to_string())?;
    if identity.public_key_fingerprint != record.public_key_fingerprint
        || binding.public_key != record.public_key
        || binding.public_key_fingerprint != record.public_key_fingerprint
    {
        return Err("远程设备的长期身份密钥与配对记录不一致".to_string());
    }
    binding
        .binding
        .verify_identity(identity)
        .map_err(|error| error.message)?;
    Ok(())
}
