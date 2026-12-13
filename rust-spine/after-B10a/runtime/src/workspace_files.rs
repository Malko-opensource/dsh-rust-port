//! Native regular-file reads on an already admitted Session resource. The
//! deployment decides which filesystem owns it. The caller supplies a Session
//! id to the trusted lookup, never a filesystem base directory from the wire.
mod contract;
mod changes;
mod changes_contract;
pub use changes::ChangeStream;
pub use changes_contract::{Change,WatchFrame};
mod list;
pub use list::{DirectoryEntry, DirectoryListing};
mod native;
mod search;
pub use search::{SearchLimits, SearchRequest, SearchResult};
mod text;
pub use text::{TextPage, TextRange};
pub(crate) use contract::version;
#[cfg(test)]
mod tests;

use crate::{
    drag_resource::DragHost,
    office_preview::{
        CancelCheck, Failure, FileStat, ReadFailure, ResolvedFile, Result, Scope, WorkspaceFiles,
    },
    remote_details::{
        D_workspace_file_not_found, D_workspace_file_not_regular_file,
        D_workspace_file_not_regular_file_f_kind as Kind, D_workspace_file_too_large,
        RemoteDetails,
    },
    remote_failure::RemoteFailure,
    wire::{WireNumber, WireRecord, WireText},
    workspaces::input_path,
};
use serde::{Deserialize, Deserializer, Serialize};
use std::{
    io,
    path::{Path, PathBuf},
};

const MAX_SAFE: u64 = 9_007_199_254_740_991;

#[derive(Default, Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ByteReadOptions {
    #[serde(default, deserialize_with = "present")]
    pub base_file: Option<WireText>,
    #[serde(default, deserialize_with = "present_range")]
    pub range: Option<ByteRange>,
}
#[derive(Default, Debug, Deserialize)]
pub struct ByteRange {
    #[serde(default, deserialize_with = "present")]
    pub offset: Option<f64>,
    #[serde(default, deserialize_with = "present")]
    pub length: Option<f64>,
}

// Optional fields in the Remote codec admit omission, but not an explicit null.
fn present<'de, T: Deserialize<'de>, D: Deserializer<'de>>(
    input: D,
) -> std::result::Result<Option<T>, D::Error> {
    T::deserialize(input).map(Some)
}

fn present_range<'de, D: Deserializer<'de>>(
    input: D,
) -> std::result::Result<Option<ByteRange>, D::Error> {
    WireRecord::<ByteRange>::deserialize(input).map(|record| Some(record.0))
}

fn integer_at_least(value: f64, min: u64, field: &str) -> Result<u64> {
    if !value.is_finite() || value.fract() != 0.0 || value < min as f64 || value > MAX_SAFE as f64 {
        return Err(bad_request(contract::minimum(field, min)));
    }
    Ok(value as u64)
}
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WorkspaceStat {
    pub absolute_path: WireText,
    pub version: WireText,
    pub bytes: u64,
}
impl From<&FileStat> for WorkspaceStat {
    fn from(stat: &FileStat) -> Self {
        Self {
            absolute_path: stat.absolute_path.clone(),
            version: stat.version.clone(),
            bytes: stat.bytes.expect("native regular files supply their size"),
        }
    }
}
#[derive(Debug, Serialize)]
pub struct WorkspaceBytes {
    #[serde(flatten)]
    pub stat: WorkspaceStat,
    pub offset: u64,
    pub eof: bool,
    pub data: Vec<u8>,
}

#[derive(Clone)]
pub struct OfficeWorkspaceFiles {
    host: DragHost,
    observations: std::sync::Arc<crate::fs_observation::ObservationEvents>,
    max_bytes: u64,
    max_file_bytes: u64,
    max_lines: f64,
    max_entries: f64,
    search_limits: SearchLimits,
    search_executable: Option<PathBuf>,
}

fn active(cancelled: &CancelCheck<'_>) -> Result<()> {
    if cancelled() {
        Err(Failure::Cancelled)
    } else {
        Ok(())
    }
}

fn internal(message: impl std::fmt::Display) -> Failure {
    RemoteFailure::internal(&message.to_string()).into()
}

fn bad_request(message: impl Into<WireText>) -> Failure {
    RemoteFailure {
        message: message.into(),
        failure: RemoteDetails::gateway_bad_request(crate::remote_details::D_gateway_bad_request {
            f_issues: crate::wire::MaybeMissing::Missing,
        }),
    }
    .into()
}

fn too_large(path: &WireText, limit: u64, message: WireText) -> Failure {
    RemoteFailure {
        message,
        failure: RemoteDetails::workspace_file_too_large(D_workspace_file_too_large {
            f_path: path.clone(),
            f_limit: WireNumber::from_finite(limit as f64).unwrap(),
        }),
    }
    .into()
}

enum Located {
    File(native::NativeFile),
    Missing,
    NonRegular(Kind),
}
impl Located {
    fn require(self, path: &WireText) -> Result<native::NativeFile> {
        let error = match self {
            Self::File(file) => return Ok(file),
            Self::Missing => RemoteFailure {
                message: contract::missing(path),
                failure: RemoteDetails::workspace_file_not_found(D_workspace_file_not_found {
                    f_path: path.clone(),
                }),
            },
            Self::NonRegular(kind) => {
                let label = match kind {
                    Kind::V0 => "directory",
                    Kind::V1 => "symlink",
                    Kind::V2 => "other",
                };
                RemoteFailure {
                    message: contract::not_regular(path, label),
                    failure: RemoteDetails::workspace_file_not_regular_file(
                        D_workspace_file_not_regular_file {
                            f_path: path.clone(),
                            f_kind: kind,
                        },
                    ),
                }
            }
        };
        Err(error.into())
    }
}

fn relative_reference(name: &WireText) -> Result<Vec<u16>> {
    let units: Vec<u16> = name
        .0
        .iter()
        .map(|&c| if c == 92 { 47 } else { c })
        .collect();
    let colon = units.iter().position(|&c| c == 58);
    let scheme = colon.is_some_and(|i| {
        i > 0
            && units[0] <= 127
            && (units[0] as u8).is_ascii_alphabetic()
            && units[..i].iter().all(|&c| {
                c <= 127 && ((c as u8).is_ascii_alphanumeric() || b"+.-".contains(&(c as u8)))
            })
    });
    if units.is_empty() || units[0] == 47 || units.contains(&0) || scheme {
        return Err(bad_request(contract::RELATIVE_REQUIRED));
    }
    Ok(units)
}

fn relative_to_file(parent: &Path, units: &[u16]) -> Result<PathBuf> {
    // Node path.resolve normalizes dots before the child is looked up.
    let mut target = parent.to_owned();
    for component in units.split(|&c| c == 47) {
        match component {
            [] | [46] => (),
            [46, 46] => {
                target.pop();
            }
            name => {
                let child = input_path(name).map_err(internal)?;
                if !matches!(
                    child.components().next(),
                    Some(std::path::Component::Normal(_))
                ) {
                    return Err(bad_request(contract::RELATIVE_REQUIRED));
                }
                target.push(child);
            }
        }
    }
    Ok(target)
}

impl OfficeWorkspaceFiles {
    pub fn new(
        host: DragHost,
        max_bytes: u64,
        max_file_bytes: u64,
    ) -> std::result::Result<Self, String> {
        if !(1..=MAX_SAFE).contains(&max_bytes) || !(1..MAX_SAFE).contains(&max_file_bytes) {
            return Err("Invalid workspace file read limits".into());
        }
        Ok(Self {
            host,
            observations: Default::default(),
            max_bytes,
            max_file_bytes,
            max_lines: contract::DEFAULT_MAX_LINES,
            max_entries: list::DEFAULT_MAX_ENTRIES,
            search_limits: SearchLimits::default(),
            search_executable: None,
        })
    }

    pub fn with_max_entries(mut self, max_entries: f64) -> std::result::Result<Self, String> {
        if !max_entries.is_finite() || max_entries.fract() != 0.0 || max_entries < 1.0 {
            return Err("Invalid workspace directory entry limit".into());
        }
        self.max_entries = max_entries;
        Ok(self)
    }

    pub fn with_search(mut self, limits: SearchLimits, executable: Option<PathBuf>) -> std::result::Result<Self, String> {
        limits.validate()?;
        if executable.as_ref().is_some_and(|path| !path.is_absolute()) {
            return Err("Packaged search executable must be an absolute path".into());
        }
        self.search_limits = limits;
        self.search_executable = executable;
        Ok(self)
    }

    /// The caller must first admit the resource for its requesting client.
    pub fn scope_of(&self, session_id: &WireText) -> std::result::Result<Option<Scope>, String> {
        let scope = self.host.workspace_file_scope(session_id)?;
        if let Some(scope) = &scope {
            if scope.session_id != *session_id
                || scope.workspace_root.0.contains(&0)
                || !input_path(&scope.workspace_root.0)?.is_absolute()
            {
                return Err("Invalid workspace file scope".into());
            }
        }
        Ok(scope)
    }

    fn current_root(&self, scope: &Scope, cancelled: &CancelCheck<'_>) -> Result<PathBuf> {
        active(cancelled)?;
        let current = self
            .scope_of(&scope.session_id)
            .map_err(internal)?
            .filter(|s| {
                s.session_id == scope.session_id && s.workspace_root == scope.workspace_root
            })
            .ok_or_else(|| internal("Workspace file scope unavailable"))?;
        input_path(&current.workspace_root.0).map_err(internal)
    }

    fn open(
        &self,
        scope: &Scope,
        path: &WireText,
        read: bool,
        cancelled: &CancelCheck<'_>,
    ) -> Result<Located> {
        let cwd = self.current_root(scope, cancelled)?;
        if path.0.is_empty() {
            return Err(bad_request(contract::PATH_REQUIRED));
        }
        let requested = input_path(&path.0).map_err(internal)?;
        let display = self
            .host
            .workspace_display_path(&cwd, &requested)
            .map_err(internal)?;
        active(cancelled)?;
        native::locate(&display, read)
    }

    pub fn stat_file(
        &self,
        scope: &Scope,
        path: &WireText,
        cancelled: &CancelCheck<'_>,
    ) -> Result<WorkspaceStat> {
        let file = self.open(scope, path, false, cancelled)?.require(path)?;
        self.current_root(scope, cancelled)?;
        Ok(file.stat().into())
    }

    fn window(&self, path: &WireText, range: &ByteRange) -> Result<(u64, u64)> {
        // The Remote accepts JavaScript numbers. The service, not the codec,
        // rejects fractions, negatives and unsafe integers as gateway/bad-request.
        let offset = integer_at_least(range.offset.unwrap_or(0.0), 0, "offset")?;
        let length = integer_at_least(range.length.unwrap_or(self.max_bytes as f64), 1, "length")?;
        if offset + length > MAX_SAFE {
            return Err(bad_request(contract::UNSAFE_END));
        }
        if length > self.max_bytes {
            return Err(too_large(
                path,
                self.max_bytes,
                contract::range_cap(length, path, self.max_bytes),
            ));
        }
        Ok((offset, length))
    }

    pub fn read_bytes(
        &self,
        scope: &Scope,
        path: &WireText,
        options: &ByteReadOptions,
        cancelled: &CancelCheck<'_>,
    ) -> Result<WorkspaceBytes> {
        active(cancelled)?;
        let window = options
            .range
            .as_ref()
            .map(|range| self.window(path, range))
            .transpose()?;
        let resolved;
        let target = if let Some(base) = &options.base_file {
            // Validate the supplied relative reference before consulting the base.
            let relative = relative_reference(path)?;
            let base = self.open(scope, base, false, cancelled)?.require(base)?;
            let absolute = input_path(&base.stat().absolute_path.0).map_err(internal)?;
            let parent = absolute
                .parent()
                .ok_or_else(|| internal("Missing parent directory"))?;
            resolved = WireText(
                crate::workspaces::path_units(&relative_to_file(parent, &relative)?)
                    .map_err(internal)?,
            );
            &resolved
        } else {
            path
        };
        let file = self.open(scope, target, true, cancelled)?.require(target)?;
        let stat = WorkspaceStat::from(file.stat());
        let (offset, eof, data) = if let Some((offset, length)) = window {
            let data = file.read_at(offset, length, cancelled)?;
            (offset, offset + data.len() as u64 >= stat.bytes, data)
        } else {
            let data = file
                .read(self.max_file_bytes, cancelled)
                .map_err(|error| match error {
                    ReadFailure::TooLarge => too_large(
                        path,
                        self.max_file_bytes,
                        contract::file_cap(path, self.max_file_bytes),
                    ),
                    ReadFailure::Other(failure) => failure,
                })?;
            (0, true, data)
        };
        self.current_root(scope, cancelled)?;
        Ok(WorkspaceBytes {
            stat,
            offset,
            eof,
            data,
        })
    }
}

impl WorkspaceFiles for OfficeWorkspaceFiles {
    fn read_range(
        &self,
        scope: &Scope,
        path: &WireText,
        offset: u64,
        length: usize,
        cancelled: &CancelCheck<'_>,
    ) -> Result<FileStat> {
        let (offset, length) = self.window(
            path,
            &ByteRange {
                offset: Some(offset as f64),
                length: Some(length as f64),
            },
        )?;
        let file = self.open(scope, path, true, cancelled)?.require(path)?;
        file.read_at(offset, length, cancelled)?;
        self.current_root(scope, cancelled)?;
        Ok(file.stat().clone())
    }
    fn stat(
        &self,
        scope: &Scope,
        path: &WireText,
        cancelled: &CancelCheck<'_>,
    ) -> Result<FileStat> {
        let file = self.open(scope, path, false, cancelled)?.require(path)?;
        self.current_root(scope, cancelled)?;
        Ok(file.stat().clone())
    }
    fn resolve_file(
        &self,
        scope: &Scope,
        path: &WireText,
        cancelled: &CancelCheck<'_>,
    ) -> Result<Option<Box<dyn ResolvedFile>>> {
        match self.open(scope, path, true, cancelled)? {
            Located::File(file) => Ok(Some(Box::new(SessionFile {
                files: self.clone(),
                scope: scope.clone(),
                file,
            }))),
            Located::Missing | Located::NonRegular(_) => Ok(None),
        }
    }
}

// Holding a handle pins the file identity, not the session's continued access.
struct SessionFile {
    files: OfficeWorkspaceFiles,
    scope: Scope,
    file: native::NativeFile,
}
impl ResolvedFile for SessionFile {
    fn stat(&self) -> &FileStat {
        self.file.stat()
    }
    fn read(
        &self,
        limit: u64,
        cancelled: &CancelCheck<'_>,
    ) -> std::result::Result<Vec<u8>, ReadFailure> {
        self.files
            .current_root(&self.scope, cancelled)
            .map_err(ReadFailure::Other)?;
        let bytes = self.file.read(limit, cancelled)?;
        self.files
            .current_root(&self.scope, cancelled)
            .map_err(ReadFailure::Other)?;
        Ok(bytes)
    }
}

fn absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}
