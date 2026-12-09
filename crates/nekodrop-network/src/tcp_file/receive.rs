//! Plain file frame receiving and frame count checks.

use super::*;

pub fn receive_single_file_frame<R, F, T>(stream: &mut R, receive_file: F) -> NekoDropResult<T>
where
    R: Read,
    F: FnOnce(&FileFrameHeader, &mut R) -> NekoDropResult<T>,
{
    let header = read_header(stream)?;
    receive_file(&header, stream)
}

pub fn accept_file_frames<F, T>(
    listener: &TcpListener,
    mut receive_file: F,
) -> NekoDropResult<Vec<T>>
where
    F: FnMut(&FileFrameHeader, &mut TcpStream) -> NekoDropResult<T>,
{
    let (mut stream, _) = listener.accept().map_err(|error| {
        NekoDropError::Network(format!("failed to accept TCP connection: {error}"))
    })?;
    receive_file_frames(&mut stream, &mut receive_file)
}

pub fn receive_file_frames<R, F, T>(stream: &mut R, mut receive_file: F) -> NekoDropResult<Vec<T>>
where
    R: Read,
    F: FnMut(&FileFrameHeader, &mut R) -> NekoDropResult<T>,
{
    receive_file_frames_checked(stream, None, &mut receive_file)
}

pub fn receive_file_frames_with_expected_count<R, F, T>(
    stream: &mut R,
    expected_count: usize,
    mut receive_file: F,
) -> NekoDropResult<Vec<T>>
where
    R: Read,
    F: FnMut(&FileFrameHeader, &mut R) -> NekoDropResult<T>,
{
    let expected_count = u32::try_from(expected_count).map_err(|_| {
        NekoDropError::Network(format!(
            "expected file frame count exceeds maximum: {expected_count}"
        ))
    })?;
    receive_file_frames_checked(stream, Some(expected_count), &mut receive_file)
}

fn receive_file_frames_checked<R, F, T>(
    stream: &mut R,
    expected_count: Option<u32>,
    receive_file: &mut F,
) -> NekoDropResult<Vec<T>>
where
    R: Read,
    F: FnMut(&FileFrameHeader, &mut R) -> NekoDropResult<T>,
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
        received.push(receive_file(&header, stream)?);
    }

    Ok(received)
}

pub fn accept_one_file_frame<F, T>(listener: &TcpListener, receive_file: F) -> NekoDropResult<T>
where
    F: FnOnce(&FileFrameHeader, &mut TcpStream) -> NekoDropResult<T>,
{
    let (mut stream, _) = listener.accept().map_err(|error| {
        NekoDropError::Network(format!("failed to accept TCP connection: {error}"))
    })?;
    let header = read_header(&mut stream)?;
    receive_file(&header, &mut stream)
}
