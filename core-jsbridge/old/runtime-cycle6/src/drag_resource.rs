//! Host-owned session resolution and read authorization for exporting a file.
use crate::{
    digest,
    file_address::{parse_file_address, FileAddress},
    file_version::FileVersion,
    session_files::SessionReader,
    wire::WireText,
    workspaces::input_path,
};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{self, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    sync::Arc,
    time::{Duration, Instant},
};

#[path = "drag_resource_contract.rs"]
mod contract;
pub use contract::{CONTROL_TIMEOUT_MS, READ_TIMEOUT_MS};
pub(crate) use contract::{DIRECTORY_KEY, DIRECTORY_VERSION};
type Result<T> = std::result::Result<T, String>;
type Check<'a> = dyn Fn() -> Result<()> + 'a;

pub struct VerifiedFile {
    path: PathBuf,
    version: FileVersion,
}
impl VerifiedFile {
    pub fn path(&self) -> &Path {
        &self.path
    }
    pub fn still_current(&self) -> bool {
        FileVersion::at(&self.path).ok().flatten() == Some(self.version)
    }
}

pub struct AuthorizedFile {
    path: PathBuf,
    size: u64,
    hash: String,
}

/// Each read, including a zero-length file probe, goes through the mounted
/// filesystem. A backend without a native round-trip mapping cannot lend a path.
trait ReadFs {
    type Target;
    type Version: Eq;
    fn regular_entry(&self, cwd: &Path, requested: &Path) -> Result<bool>;
    fn resolve(&self, cwd: &Path, requested: &Path) -> Result<Self::Target>;
    fn mapped_path(&self, target: &Self::Target) -> Result<Option<PathBuf>>;
    fn matches_mapping(&self, target: &Self::Target, path: &Path) -> Result<bool>;
    fn stat(&self, target: &Self::Target) -> Result<Option<(Self::Version, u64)>>;
    fn read_range(&self, target: &Self::Target, offset: u64, length: usize) -> Result<Vec<u8>>;
}

pub(crate) struct LocalReadFs {
    pub(crate) home: PathBuf,
}
impl LocalReadFs {
    pub(crate) fn display(&self, cwd: &Path, requested: &Path) -> Result<PathBuf> {
        let text = crate::workspaces::path_units(requested)?;
        if String::from_utf16_lossy(&text)
            .trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
            .is_empty()
        {
            return Err("file_path must be a non-empty string".into());
        }
        if text.first() == Some(&126)
            && (text.len() == 1 || text[1] == 47 || (cfg!(windows) && text[1] == 92))
        {
            let mut expanded = self.home.as_os_str().to_os_string();
            expanded.push(input_path(&text[1..])?);
            return Ok(expanded.into());
        }
        #[cfg(windows)]
        {
            use std::path::{Component, Prefix};
            let mut parts = requested.components();
            // On the same drive C:name resolves from the supplied session cwd.
            if !requested.has_root() {
                if let Some(Component::Prefix(prefix)) = parts.next() {
                    if let Prefix::Disk(drive) = prefix.kind() {
                        if matches!(cwd.components().next(), Some(Component::Prefix(p)) if
                            matches!(p.kind(), Prefix::Disk(d) | Prefix::VerbatimDisk(d) if d.eq_ignore_ascii_case(&drive)))
                        {
                            return std::path::absolute(cwd.join(parts.as_path()))
                                .map_err(|e| e.to_string());
                        }
                    }
                }
            }
            std::path::absolute(cwd.join(requested)).map_err(|e| e.to_string())
        }
        #[cfg(not(windows))]
        {
            Ok(cwd.join(requested))
        }
    }
}
pub(crate) fn open_regular(path: &Path) -> Result<fs::File> {
    let mut open = fs::File::options();
    open.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        open.custom_flags(libc::O_NONBLOCK);
    }
    let file = open.open(path).map_err(|e| e.to_string())?;
    if !file.metadata().map_err(|e| e.to_string())?.is_file() {
        return Err("Not a regular file".into());
    }
    Ok(file)
}
impl ReadFs for LocalReadFs {
    type Target = PathBuf;
    type Version = FileVersion;
    fn regular_entry(&self, cwd: &Path, requested: &Path) -> Result<bool> {
        match fs::symlink_metadata(self.display(cwd, requested)?) {
            Ok(meta) => Ok(meta.is_file()),
            Err(e)
                if matches!(
                    e.kind(),
                    io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
                ) =>
            {
                Ok(false)
            }
            Err(e) => Err(e.to_string()),
        }
    }
    fn resolve(&self, cwd: &Path, requested: &Path) -> Result<PathBuf> {
        dunce::canonicalize(self.display(cwd, requested)?).map_err(|e| e.to_string())
    }
    fn mapped_path(&self, target: &PathBuf) -> Result<Option<PathBuf>> {
        Ok(target.is_absolute().then(|| target.clone()))
    }
    fn matches_mapping(&self, target: &PathBuf, path: &Path) -> Result<bool> {
        Ok(dunce::canonicalize(path)
            .map_err(|e| e.to_string())?
            .as_os_str()
            == target.as_os_str())
    }
    fn stat(&self, target: &PathBuf) -> Result<Option<(FileVersion, u64)>> {
        Ok(FileVersion::at(target)
            .map_err(|e| e.to_string())?
            .map(|v| (v, v.size)))
    }
    fn read_range(&self, target: &PathBuf, offset: u64, length: usize) -> Result<Vec<u8>> {
        let mut file = open_regular(target)?;
        file.seek(SeekFrom::Start(offset))
            .map_err(|e| e.to_string())?;
        let mut bytes = Vec::with_capacity(length);
        file.take(length as u64)
            .read_to_end(&mut bytes)
            .map_err(|e| e.to_string())?;
        Ok(bytes)
    }
}

fn authorize<F: ReadFs>(
    fs: &F,
    cwd: &Path,
    requested: &Path,
    check: &Check<'_>,
) -> Result<Option<AuthorizedFile>> {
    check()?;
    if !fs.regular_entry(cwd, requested)? {
        return Ok(None);
    }
    check()?;
    let target = fs.resolve(cwd, requested)?;
    let Some(path) = fs.mapped_path(&target)? else {
        return Ok(None);
    };
    if !fs.matches_mapping(&target, &path)? {
        return Ok(None);
    }
    check()?;
    let Some((version, size)) = fs.stat(&target)? else {
        return Ok(None);
    };
    let mut hash = Sha256::new();
    let mut offset = 0;
    while offset < size {
        check()?;
        let amount = (size - offset).min(contract::READ_RANGE as u64) as usize;
        let data = fs.read_range(&target, offset, amount)?;
        if data.is_empty() || data.len() > amount {
            return Ok(None);
        }
        hash.update(&data);
        offset += data.len() as u64;
    }
    if size == 0 {
        fs.read_range(&target, 0, 1)?;
    }
    let after = fs.stat(&target)?;
    check()?;
    if after != Some((version, offset)) {
        return Ok(None);
    }
    Ok(Some(AuthorizedFile {
        path,
        size,
        hash: digest::hex(&hash.finalize()),
    }))
}

impl AuthorizedFile {
    /// The main process independently checks the physical file after Host authorization.
    pub fn verify(
        self,
        name: &str,
        size: Option<u64>,
        hash: Option<&str>,
        check: &Check<'_>,
    ) -> Result<Option<VerifiedFile>> {
        check()?;
        if self.path.file_name().is_none_or(|actual| actual != name)
            || size.is_some_and(|n| n != self.size)
            || hash.is_some_and(|s| s != self.hash)
        {
            return Ok(None);
        }
        let Some(version) = FileVersion::at(&self.path).map_err(|e| e.to_string())? else {
            return Ok(None);
        };
        if version.size != self.size {
            return Ok(None);
        }
        let mut file = open_regular(&self.path)?;
        if FileVersion::from_file(&file).map_err(|e| e.to_string())? != Some(version) {
            return Ok(None);
        }
        let mut actual = Sha256::new();
        let mut buf = vec![0; contract::READ_RANGE];
        loop {
            check()?;
            let count = file.read(&mut buf).map_err(|e| e.to_string())?;
            if count == 0 {
                break;
            }
            actual.update(&buf[..count]);
        }
        check()?;
        let verified = VerifiedFile {
            path: self.path,
            version,
        };
        Ok(
            (verified.still_current() && digest::hex(&actual.finalize()) == self.hash)
                .then_some(verified),
        )
    }
}

#[derive(Clone)]
pub struct DragHost {
    store: Option<Arc<dyn SessionReader>>,
    fallback: PathBuf,
    home: PathBuf,
    directory_projection: bool,
}
impl DragHost {
    pub(crate) fn new(
        store: Option<Arc<dyn SessionReader>>,
        fallback: PathBuf,
        home: PathBuf,
        directory_projection: bool,
    ) -> Self {
        Self {
            store,
            fallback,
            home,
            directory_projection,
        }
    }
    pub fn session_request(address: &[u16]) -> Result<(WireText, WireText)> {
        match parse_file_address(address) {
            Some(FileAddress::V0(resource)) => Ok((resource.f_sessionId, resource.f_path)),
            _ => Err("File drag requires a Session resource".into()),
        }
    }
    /// Resolve the persisted session's directory without taking a root from the client.
    pub fn workspace_file_scope(
        &self,
        session: &WireText,
    ) -> Result<Option<crate::office_preview::Scope>> {
        let Some(store) = &self.store else {
            return Ok(None);
        };
        let Some((header, projection)) =
            store.workspace_file_session(session, self.directory_projection)?
        else {
            return Ok(None);
        };
        if header.id != *session {
            return Ok(None);
        }
        let root = match projection.or(header.cwd) {
            Some(directory) => directory,
            None => WireText(crate::workspaces::path_units(&self.fallback)?),
        };
        Ok(Some(crate::office_preview::Scope {
            session_id: session.clone(),
            workspace_root: root,
        }))
    }

    pub(crate) fn workspace_display_path(&self, root: &Path, path: &Path) -> Result<PathBuf> {
        LocalReadFs { home: self.home.clone() }.display(root, path)
    }
    pub fn authorize_session(
        &self,
        resource: (WireText, WireText),
        check: &Check<'_>,
    ) -> Result<Option<AuthorizedFile>> {
        let deadline = Instant::now() + Duration::from_millis(READ_TIMEOUT_MS);
        let host_check = || {
            check()?;
            if Instant::now() >= deadline {
                return Err("File authorization timed out".into());
            }
            Ok(())
        };
        host_check()?;
        let (session, requested) = resource;
        let scope = self.workspace_file_scope(&session)?.ok_or("File drag Session unavailable")?;
        let fs = LocalReadFs {
            home: self.home.clone(),
        };
        let authorized = authorize(
            &fs,
            &input_path(&scope.workspace_root.0)?,
            &input_path(&requested.0)?,
            &host_check,
        )?;
        host_check()?;
        Ok(authorized)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    #[derive(Default)]
    struct Provider {
        content: Vec<u8>,
        deny: bool,
        no_mapping: bool,
        different_target: bool,
        changes: bool,
        short: bool,
        stats: Cell<u8>,
        reads: RefCell<Vec<(u64, usize)>>,
    }
    impl ReadFs for Provider {
        type Target = ();
        type Version = u8;
        fn regular_entry(&self, _: &Path, _: &Path) -> Result<bool> {
            Ok(true)
        }
        fn resolve(&self, _: &Path, _: &Path) -> Result<()> {
            Ok(())
        }
        fn mapped_path(&self, _: &()) -> Result<Option<PathBuf>> {
            Ok((!self.no_mapping).then(|| PathBuf::from("resolved.txt")))
        }
        fn matches_mapping(&self, _: &(), _: &Path) -> Result<bool> {
            Ok(!self.different_target)
        }
        fn stat(&self, _: &()) -> Result<Option<(u8, u64)>> {
            let n = self.stats.get();
            self.stats.set(n + 1);
            Ok(Some((
                if self.changes { n } else { 0 },
                self.content.len() as u64,
            )))
        }
        fn read_range(&self, _: &(), offset: u64, length: usize) -> Result<Vec<u8>> {
            self.reads.borrow_mut().push((offset, length));
            if self.deny {
                return Err("read denied".into());
            }
            if self.short {
                return Ok(Vec::new());
            }
            let bytes = &self.content[offset as usize..];
            Ok(bytes[..bytes.len().min(length)].to_vec())
        }
    }
    #[test]
    fn host_authorizes_each_range_and_rechecks_the_version() {
        fn read(p: &Provider) -> Result<Option<AuthorizedFile>> {
            authorize(p, Path::new("root"), Path::new("resolved.txt"), &|| Ok(()))
        }
        let r = contract::READ_RANGE;
        let fs = Provider {
            content: vec![0xfa; r + 1],
            ..Default::default()
        };
        let file = read(&fs).unwrap().unwrap();
        assert_eq!(file.hash, digest::hex_sha256(&fs.content));
        assert_eq!(fs.reads.into_inner(), [(0, r), (r as u64, 1)]);
        let denied = Provider {
            deny: true,
            ..Default::default()
        };
        assert!(matches!(read(&denied), Err(e) if e=="read denied"));
        assert_eq!(denied.reads.into_inner(), [(0, 1)]);
        for provider in [
            Provider {
                different_target: true,
                ..Default::default()
            },
            Provider {
                no_mapping: true,
                ..Default::default()
            },
        ] {
            assert!(read(&provider).unwrap().is_none());
            assert!(provider.reads.into_inner().is_empty());
        }
        assert!(read(&Provider {
            changes: true,
            ..Default::default()
        })
        .unwrap()
        .is_none());
        assert!(read(&Provider {
            content: vec![0],
            short: true,
            ..Default::default()
        })
        .unwrap()
        .is_none());
    }
    #[test]
    fn cancelled_read_never_authorizes_the_first_range_that_follows_it() {
        let fs = Provider {
            content: vec![1; contract::READ_RANGE + 1],
            ..Default::default()
        };
        let result = authorize(&fs, Path::new("."), Path::new("f"), &|| {
            if fs.reads.borrow().len() == 1 {
                return Err("cancelled".into());
            }
            Ok(())
        });
        assert!(matches!(result, Err(e) if e=="cancelled"));
        assert_eq!(fs.reads.borrow().as_slice(), [(0, contract::READ_RANGE)]);
    }
}
