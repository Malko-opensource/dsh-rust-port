use super::{active, contract, CancelCheck, Extension, Failure, KitRenderer, Reason, Result};
use crate::wire::WireText;
use std::{
    fs,
    io::{self, Read, Write},
    path::Path,
};

#[derive(Debug)]
pub enum OutputError {
    Io(io::Error),
    Rejected {
        reason: Reason,
        message: &'static str,
    },
    Cancelled,
}
impl std::fmt::Display for OutputError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Io(error) => error.fmt(formatter),
            Self::Rejected { message, .. } => formatter.write_str(message),
            Self::Cancelled => formatter.write_str(contract::CANCELLED),
        }
    }
}
impl std::error::Error for OutputError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            _ => None,
        }
    }
}
impl From<io::Error> for OutputError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}
impl OutputError {
    fn invalid(message: &'static str) -> Self {
        Self::Rejected {
            reason: Reason::V_invalid_output,
            message,
        }
    }
    fn too_large() -> Self {
        Self::Rejected {
            reason: Reason::V_output_too_large,
            message: contract::TOO_LARGE,
        }
    }
    fn provider_failure(self) -> Failure {
        match self {
            Self::Io(_) => Reason::V_invalid_output.into(),
            Self::Rejected { reason, .. } => reason.into(),
            Self::Cancelled => Failure::Cancelled,
        }
    }
}
type OutputResult = std::result::Result<Vec<u8>, OutputError>;
fn check_output(cancelled: &CancelCheck<'_>) -> std::result::Result<(), OutputError> {
    if cancelled() {
        Err(OutputError::Cancelled)
    } else {
        Ok(())
    }
}
pub fn read_output(path: &Path, limit: u64, cancelled: &CancelCheck<'_>) -> OutputResult {
    check_output(cancelled)?;
    if !fs::symlink_metadata(path)?.is_file() {
        return Err(OutputError::invalid(contract::NONREGULAR));
    }
    let mut options = fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.custom_flags(windows_sys::Win32::Storage::FileSystem::FILE_FLAG_OPEN_REPARSE_POINT);
    }
    let mut file = options.open(path)?;
    let result = read_opened(&mut file, limit, cancelled);
    crate::file_version::close_file(file)?;
    result
}

fn read_opened(file: &mut fs::File, limit: u64, cancelled: &CancelCheck<'_>) -> OutputResult {
    let info = file.metadata()?;
    if !info.is_file() {
        return Err(OutputError::invalid(contract::NONREGULAR));
    }
    if info.len() > limit {
        return Err(OutputError::too_large());
    }
    let mut data = Vec::new();
    let mut buf = [0u8; 32 * 1024];
    let mut remaining = info.len().saturating_add(1);
    while remaining != 0 {
        check_output(cancelled)?;
        let amount = remaining.min(buf.len() as u64) as usize;
        let read = file.read(&mut buf[..amount])?;
        if read == 0 {
            break;
        }
        data.extend_from_slice(&buf[..read]);
        remaining -= read as u64;
    }
    check_output(cancelled)?;
    if data.len() as u64 > limit {
        return Err(OutputError::too_large());
    }
    if data.len() as u64 != info.len() {
        return Err(OutputError::invalid(contract::CHANGED));
    }
    Ok(data)
}

pub fn read_pdf(path: &Path, limit: u64, cancelled: &CancelCheck<'_>) -> OutputResult {
    let data = read_output(path, limit, cancelled)?;
    // Buffer.toString('ascii') masks the high bit; trimEnd includes vertical tab.
    let head: Vec<_> = data.iter().take(8).map(|byte| byte & 0x7f).collect();
    let mut tail: Vec<_> = data[data.len().saturating_sub(contract::PDF_TAIL)..]
        .iter()
        .map(|byte| byte & 0x7f)
        .collect();
    while tail.last().is_some_and(|byte| matches!(byte, 9..=13 | 32)) {
        tail.pop();
    }
    if head.len() != 8
        || !head.starts_with(b"%PDF-")
        || !head[5].is_ascii_digit()
        || head[6] != b'.'
        || !head[7].is_ascii_digit()
        || !tail.ends_with(contract::PDF_END)
    {
        return Err(OutputError::invalid(contract::MALFORMED_PDF));
    }
    Ok(data)
}

pub fn read_png(path: &Path, limit: u64, cancelled: &CancelCheck<'_>) -> OutputResult {
    let data = read_output(path, limit, cancelled)?;
    if !data.starts_with(contract::PNG_SIGNATURE) {
        return Err(OutputError::invalid(contract::MALFORMED_PNG));
    }
    Ok(data)
}

pub(super) struct Pdf {
    pub data: Vec<u8>,
    pub fonts: Vec<WireText>,
}
pub(super) fn render(
    renderer: &dyn KitRenderer,
    bytes: &[u8],
    extension: Extension,
    limit: u64,
    cancelled: &CancelCheck<'_>,
) -> Result<Pdf> {
    active(cancelled)?;
    let failed = |_| Failure::from(Reason::V_failed);
    let mut scratch = tempfile::Builder::new();
    scratch.prefix(contract::SCRATCH_PREFIX);
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        scratch.permissions(fs::Permissions::from_mode(0o700));
    }
    let directory = scratch.tempdir().map_err(failed)?;
    let result = (|| {
        let input = directory
            .path()
            .join(format!("source.{}", extension.as_str()));
        let output = directory.path().join(contract::PDF_FILENAME);
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        let mut file = options.open(&input).map_err(failed)?;
        file.write_all(bytes).map_err(failed)?;
        drop(file);
        active(cancelled)?;
        let fonts = renderer.render(&input, &output, cancelled)?;
        let data = read_pdf(&output, limit, cancelled).map_err(OutputError::provider_failure)?;
        Ok(Pdf { data, fonts })
    })();
    // Errors from the provider's finally block propagate through the ordinary gateway carrier.
    directory
        .close()
        .map_err(|error| crate::remote_failure::RemoteFailure::internal(&error.to_string()))?;
    result
}
