//! Authenticated encrypted file frame receiving and the streaming payload reader.

use super::*;

pub fn receive_encrypted_file_frames_with_expected_count<R, F, T>(
    stream: &mut R,
    expected_count: usize,
    keys: &SessionKeyMaterial,
    mut receive_file: F,
) -> NekoDropResult<Vec<T>>
where
    R: Read,
    F: FnMut(&FileFrameHeader, &mut dyn Read) -> NekoDropResult<T>,
{
    let expected_count = u32::try_from(expected_count).map_err(|_| {
        NekoDropError::Network(format!(
            "expected file frame count exceeds maximum: {expected_count}"
        ))
    })?;
    receive_encrypted_file_frames_checked(stream, Some(expected_count), keys, &mut receive_file)
}

fn receive_encrypted_file_frames_checked<R, F, T>(
    stream: &mut R,
    expected_count: Option<u32>,
    keys: &SessionKeyMaterial,
    receive_file: &mut F,
) -> NekoDropResult<Vec<T>>
where
    R: Read,
    F: FnMut(&FileFrameHeader, &mut dyn Read) -> NekoDropResult<T>,
{
    let count = read_file_count(stream)?;
    if let Some(expected_count) = expected_count {
        if count != expected_count {
            return Err(NekoDropError::Network(format!(
                "file frame count mismatch: {count} != {expected_count}"
            )));
        }
    }
    let mut received = Vec::with_capacity(count as usize);

    for _ in 0..count {
        let header = read_header(stream)?;
        let mut reader = EncryptedFilePayloadReader::new(stream, keys, &header);
        let received_file = receive_file(&header, &mut reader)?;
        reader.finish()?;
        received.push(received_file);
    }

    Ok(received)
}

fn read_encrypted_file_frame(stream: &mut impl Read) -> NekoDropResult<EncryptedFileFrame> {
    let mut header_len_bytes = [0_u8; 4];
    stream.read_exact(&mut header_len_bytes).map_err(|error| {
        NekoDropError::Network(format!(
            "failed to read encrypted file frame header length: {error}"
        ))
    })?;
    let header_len = u32::from_be_bytes(header_len_bytes) as usize;
    if header_len == 0 || header_len > 64 * 1024 {
        return Err(NekoDropError::Network(format!(
            "invalid encrypted file frame header length: {header_len}"
        )));
    }
    let mut header_payload = vec![0_u8; header_len];
    stream.read_exact(&mut header_payload).map_err(|error| {
        NekoDropError::Network(format!(
            "failed to read encrypted file frame header: {error}"
        ))
    })?;
    let header: EncryptedFileFrameHeader =
        serde_json::from_slice(&header_payload).map_err(|error| {
            NekoDropError::Network(format!(
                "failed to decode encrypted file frame header: {error}"
            ))
        })?;
    header.validate().map_err(protocol_error_to_network)?;

    let mut ciphertext_len_bytes = [0_u8; 4];
    stream
        .read_exact(&mut ciphertext_len_bytes)
        .map_err(|error| {
            NekoDropError::Network(format!(
                "failed to read encrypted file frame ciphertext length: {error}"
            ))
        })?;
    let ciphertext_len = u32::from_be_bytes(ciphertext_len_bytes) as usize;
    if ciphertext_len == 0 || ciphertext_len > COPY_BUFFER_SIZE + 32 {
        return Err(NekoDropError::Network(format!(
            "invalid encrypted file frame ciphertext length: {ciphertext_len}"
        )));
    }
    let mut ciphertext = vec![0_u8; ciphertext_len];
    stream.read_exact(&mut ciphertext).map_err(|error| {
        NekoDropError::Network(format!(
            "failed to read encrypted file frame ciphertext: {error}"
        ))
    })?;

    Ok(EncryptedFileFrame { header, ciphertext })
}

struct EncryptedFilePayloadReader<'a, R>
where
    R: Read,
{
    stream: &'a mut R,
    keys: &'a SessionKeyMaterial,
    file_header: &'a FileFrameHeader,
    next_frame_offset: u64,
    plaintext: Vec<u8>,
    plaintext_offset: usize,
}

impl<'a, R> EncryptedFilePayloadReader<'a, R>
where
    R: Read,
{
    fn new(
        stream: &'a mut R,
        keys: &'a SessionKeyMaterial,
        file_header: &'a FileFrameHeader,
    ) -> Self {
        Self {
            stream,
            keys,
            file_header,
            next_frame_offset: file_header.offset,
            plaintext: Vec::new(),
            plaintext_offset: 0,
        }
    }

    fn finish(&mut self) -> NekoDropResult<()> {
        let mut buffer = [0_u8; COPY_BUFFER_SIZE];
        loop {
            let read = self.read(&mut buffer).map_err(|error| {
                NekoDropError::Network(format!(
                    "failed to drain encrypted file payload for {}: {error}",
                    self.file_header.manifest_path
                ))
            })?;
            if read == 0 {
                break;
            }
        }
        if self.next_frame_offset != self.file_header.size {
            return Err(NekoDropError::Network(format!(
                "encrypted file payload size mismatch for {}: {} != {}",
                self.file_header.manifest_path, self.next_frame_offset, self.file_header.size
            )));
        }
        Ok(())
    }

    fn load_next_plaintext_chunk(&mut self) -> std::io::Result<bool> {
        if self.next_frame_offset >= self.file_header.size {
            return Ok(false);
        }

        let frame = read_encrypted_file_frame(self.stream).map_err(network_error_to_io)?;
        if frame.header.manifest_path != self.file_header.manifest_path {
            return Err(network_error_to_io(NekoDropError::Network(format!(
                "encrypted file frame path mismatch: {} != {}",
                frame.header.manifest_path, self.file_header.manifest_path
            ))));
        }
        if frame.header.offset != self.next_frame_offset {
            return Err(network_error_to_io(NekoDropError::Network(format!(
                "encrypted file frame offset mismatch for {}: {} != {}",
                self.file_header.manifest_path, frame.header.offset, self.next_frame_offset
            ))));
        }

        let chunk = frame
            .open(self.keys)
            .map_err(protocol_error_to_network)
            .map_err(network_error_to_io)?;
        let next_offset = self.next_frame_offset.saturating_add(chunk.len() as u64);
        if next_offset > self.file_header.size {
            return Err(network_error_to_io(NekoDropError::Network(format!(
                "encrypted file payload exceeds declared size for {}: {} > {}",
                self.file_header.manifest_path, next_offset, self.file_header.size
            ))));
        }

        self.next_frame_offset = next_offset;
        self.plaintext = chunk;
        self.plaintext_offset = 0;
        Ok(true)
    }
}

impl<R> Read for EncryptedFilePayloadReader<'_, R>
where
    R: Read,
{
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }

        if self.plaintext_offset >= self.plaintext.len() {
            self.plaintext.clear();
            self.plaintext_offset = 0;
            if !self.load_next_plaintext_chunk()? {
                return Ok(0);
            }
        }

        let available = &self.plaintext[self.plaintext_offset..];
        let to_copy = available.len().min(buf.len());
        buf[..to_copy].copy_from_slice(&available[..to_copy]);
        self.plaintext_offset += to_copy;
        Ok(to_copy)
    }
}

fn network_error_to_io(error: NekoDropError) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::InvalidData, error.to_string())
}
