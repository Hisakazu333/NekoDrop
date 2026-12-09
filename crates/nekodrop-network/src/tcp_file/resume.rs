//! Resume offset planning shared by plain and encrypted senders.

use super::*;

pub(super) fn resume_offsets_by_path(
    resume_files: &[TransferResumeFile],
) -> NekoDropResult<HashMap<&str, u64>> {
    let mut offsets = HashMap::new();
    for file in resume_files {
        if offsets
            .insert(file.manifest_path.as_str(), file.received_bytes)
            .is_some()
        {
            return Err(NekoDropError::Network(format!(
                "duplicate resume path: {}",
                file.manifest_path
            )));
        }
    }
    Ok(offsets)
}

pub(super) fn initial_resumed_bytes(
    files: &[OutgoingFileFrame],
    resume_offsets: &HashMap<&str, u64>,
) -> NekoDropResult<u64> {
    let mut total = 0_u64;
    for file in files {
        let Some(offset) = resume_offsets.get(file.manifest_path.as_str()).copied() else {
            continue;
        };
        let size = file
            .file_path
            .metadata()
            .map_err(|error| {
                NekoDropError::Network(format!(
                    "failed to read metadata for {}: {error}",
                    file.file_path.display()
                ))
            })?
            .len();
        if offset > size {
            return Err(NekoDropError::Network(format!(
                "resume offset is larger than file size for {}: {} > {}",
                file.manifest_path, offset, size
            )));
        }
        total = total.saturating_add(offset);
    }
    Ok(total)
}
