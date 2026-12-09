//! Authenticated encrypted file frame sending over session traffic keys.

use super::*;

#[allow(clippy::too_many_arguments)] // 帧读取参数组
pub fn send_encrypted_file_frames_with_resume_and_cancel<W, F, C>(
    stream: &mut W,
    transfer_id: &str,
    files: &[OutgoingFileFrame],
    total_bytes: u64,
    resume_files: &[TransferResumeFile],
    keys: &SessionKeyMaterial,
    counters: &mut SessionTrafficCounters,
    cipher: &str,
    mut on_progress: F,
    mut should_cancel: C,
) -> NekoDropResult<Vec<SentFileFrame>>
where
    W: Write,
    F: FnMut(TransferProgress),
    C: FnMut() -> bool,
{
    let count = u32::try_from(files.len())
        .map_err(|_| NekoDropError::Network("too many files in one transfer".into()))?;
    stream
        .write_all(&count.to_be_bytes())
        .map_err(|error| NekoDropError::Network(format!("failed to write file count: {error}")))?;

    let resolved_total_bytes = if total_bytes == 0 {
        files
            .iter()
            .filter_map(|file| {
                file.file_path
                    .metadata()
                    .ok()
                    .map(|metadata| metadata.len())
            })
            .sum()
    } else {
        total_bytes
    };
    let resume_offsets = resume_offsets_by_path(resume_files)?;
    let mut bytes_transferred = initial_resumed_bytes(files, &resume_offsets)?;
    let mut sent = Vec::with_capacity(files.len());

    for (index, file) in files.iter().enumerate() {
        if should_cancel() {
            return Err(NekoDropError::TransferCancelled);
        }

        let file_size = file
            .file_path
            .metadata()
            .map_err(|error| {
                NekoDropError::Network(format!(
                    "failed to read metadata for {}: {error}",
                    file.file_path.display()
                ))
            })?
            .len();
        let offset = resume_offsets
            .get(file.manifest_path.as_str())
            .copied()
            .unwrap_or(0);
        if offset > file_size {
            return Err(NekoDropError::Network(format!(
                "resume offset is larger than file size for {}: {} > {}",
                file.manifest_path, offset, file_size
            )));
        }
        let mut last_file_bytes = offset;
        let sent_frame = send_single_encrypted_file_frame_from_offset_with_progress_and_cancel(
            stream,
            transfer_id,
            file.manifest_path.clone(),
            &file.file_path,
            file.sha256.clone(),
            offset,
            keys,
            counters,
            cipher,
            |file_bytes| {
                let delta = file_bytes.saturating_sub(last_file_bytes);
                last_file_bytes = file_bytes;
                bytes_transferred = bytes_transferred.saturating_add(delta);
                on_progress(TransferProgress {
                    manifest_path: file.manifest_path.clone(),
                    file_index: index + 1,
                    file_count: files.len(),
                    file_bytes_transferred: file_bytes,
                    file_size,
                    bytes_transferred,
                    total_bytes: resolved_total_bytes,
                });
            },
            &mut should_cancel,
        )?;
        if offset == file_size {
            on_progress(TransferProgress {
                manifest_path: file.manifest_path.clone(),
                file_index: index + 1,
                file_count: files.len(),
                file_bytes_transferred: file_size,
                file_size,
                bytes_transferred,
                total_bytes: resolved_total_bytes,
            });
        }
        sent.push(sent_frame);
    }

    Ok(sent)
}

#[allow(clippy::too_many_arguments)] // _at 参数化测试辅助的既有签名风格
pub fn send_single_encrypted_file_frame_from_offset_with_progress_and_cancel<W, F, C>(
    stream: &mut W,
    transfer_id: &str,
    manifest_path: impl Into<String>,
    file_path: &Path,
    sha256: impl Into<String>,
    offset: u64,
    keys: &SessionKeyMaterial,
    counters: &mut SessionTrafficCounters,
    cipher: &str,
    mut on_progress: F,
    mut should_cancel: C,
) -> NekoDropResult<SentFileFrame>
where
    W: Write,
    F: FnMut(u64),
    C: FnMut() -> bool,
{
    let manifest_path = manifest_path.into();
    let metadata = file_path.metadata().map_err(|error| {
        NekoDropError::Network(format!(
            "failed to read metadata for {}: {error}",
            file_path.display()
        ))
    })?;
    if !metadata.is_file() {
        return Err(NekoDropError::Network(format!(
            "path is not a file: {}",
            file_path.display()
        )));
    }
    if offset > metadata.len() {
        return Err(NekoDropError::Network(format!(
            "resume offset is larger than file size for {}: {} > {}",
            file_path.display(),
            offset,
            metadata.len()
        )));
    }

    let header = FileFrameHeader {
        manifest_path: manifest_path.clone(),
        size: metadata.len(),
        sha256: sha256.into(),
        offset,
    };
    write_header(stream, &header)?;

    let mut file = File::open(file_path).map_err(|error| {
        NekoDropError::Network(format!("failed to open {}: {error}", file_path.display()))
    })?;
    if offset > 0 {
        file.seek(SeekFrom::Start(offset)).map_err(|error| {
            NekoDropError::Network(format!(
                "failed to seek {} to resume offset {offset}: {error}",
                file_path.display()
            ))
        })?;
        on_progress(offset);
    }

    let mut buffer = [0_u8; COPY_BUFFER_SIZE];
    let mut file_bytes_transferred = offset;
    let mut bytes_sent = 0_u64;
    loop {
        if should_cancel() {
            return Err(NekoDropError::TransferCancelled);
        }

        let read = file.read(&mut buffer).map_err(|error| {
            NekoDropError::Network(format!(
                "failed to read {} while sending: {error}",
                file_path.display()
            ))
        })?;
        if read == 0 {
            break;
        }

        let traffic_header = counters
            .next_send_header(cipher, SessionFrameKind::File)
            .map_err(protocol_error_to_network)?;
        let frame_header = EncryptedFileFrameHeader::new(
            transfer_id,
            manifest_path.clone(),
            file_bytes_transferred,
            read as u64,
            traffic_header,
        )
        .map_err(protocol_error_to_network)?;
        let frame = EncryptedFileFrame::seal(keys, frame_header, &buffer[..read])
            .map_err(protocol_error_to_network)?;
        write_encrypted_file_frame(stream, &frame)?;

        bytes_sent += read as u64;
        file_bytes_transferred += read as u64;
        on_progress(file_bytes_transferred);
    }
    stream.flush().map_err(|error| {
        NekoDropError::Network(format!(
            "failed to flush TCP stream after encrypted file send: {error}"
        ))
    })?;

    Ok(SentFileFrame {
        manifest_path,
        bytes_sent,
    })
}

pub(super) fn write_encrypted_file_frame(
    stream: &mut impl Write,
    frame: &EncryptedFileFrame,
) -> NekoDropResult<()> {
    let header = serde_json::to_vec(&frame.header).map_err(|error| {
        NekoDropError::Network(format!(
            "failed to encode encrypted file frame header: {error}"
        ))
    })?;
    let header_len = u32::try_from(header.len())
        .map_err(|_| NekoDropError::Network("encrypted file frame header is too large".into()))?;
    let ciphertext_len = u32::try_from(frame.ciphertext.len()).map_err(|_| {
        NekoDropError::Network("encrypted file frame ciphertext is too large".into())
    })?;
    stream
        .write_all(&header_len.to_be_bytes())
        .map_err(|error| {
            NekoDropError::Network(format!(
                "failed to write encrypted file frame header length: {error}"
            ))
        })?;
    stream.write_all(&header).map_err(|error| {
        NekoDropError::Network(format!(
            "failed to write encrypted file frame header: {error}"
        ))
    })?;
    stream
        .write_all(&ciphertext_len.to_be_bytes())
        .map_err(|error| {
            NekoDropError::Network(format!(
                "failed to write encrypted file frame ciphertext length: {error}"
            ))
        })?;
    stream.write_all(&frame.ciphertext).map_err(|error| {
        NekoDropError::Network(format!(
            "failed to write encrypted file frame ciphertext: {error}"
        ))
    })?;
    Ok(())
}
