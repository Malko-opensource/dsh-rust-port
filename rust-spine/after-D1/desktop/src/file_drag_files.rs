use crate::file_drag_contract::{EXT_BYTES, MAX_BYTES, NAME_BYTES, PREFIX, RESERVED};
use std::{
    collections::HashMap,
    fs,
    io::{self, Write},
    path::{Component, Path, PathBuf},
    sync::LazyLock,
};

type MimeCatalog = HashMap<&'static str, Vec<&'static str>>;
static MIME: LazyLock<MimeCatalog> = LazyLock::new(|| {
    serde_json::from_str(include_str!("drag_mime.json")).expect("generated MIME table")
});
static DEVICE: LazyLock<regex::Regex> =
    LazyLock::new(|| regex::Regex::new(RESERVED).expect("generated device expression"));

fn truncate(value: &str, limit: usize) -> &str {
    let mut end = limit.min(value.len());
    while !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

pub(crate) fn file_name(name: Option<&str>, media_type: &str, explicit: Option<&str>) -> String {
    let name = name
        .unwrap_or("file")
        .replace(|c: char| c < ' ' || "<>:\"/\\|?*".contains(c), "_");
    let name = name.trim_matches(['.', ' ']);
    let mut clean = if name.is_empty() { "file" } else { name }.to_owned();
    let (stem, suffix) = clean.rsplit_once('.').unwrap_or((&clean, ""));
    // Match ECMAScript WhiteSpace and LineTerminator, which exclude U+0085.
    let declared = media_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim_matches(|c: char| (c.is_whitespace() && c != '\u{85}') || c == '\u{feff}')
        .to_lowercase();
    let known = MIME.get(declared.as_str());
    let requested: String = explicit
        .unwrap_or_default()
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | 'ſ' | 'K'))
        .collect();
    let extension = if !requested.is_empty() {
        &requested
    } else if let Some(options) = known {
        if options.contains(&suffix.to_lowercase().as_str()) {
            suffix
        } else {
            options[0]
        }
    } else {
        suffix
    };
    if !extension.is_empty() {
        clean = format!("{stem}.{extension}");
    }
    if DEVICE.is_match(&clean) {
        clean.insert(0, '_');
    }
    let (base, tail) = clean
        .rfind('.')
        .map_or((clean.as_str(), ""), |i| clean.split_at(i));
    let tail = truncate(tail, EXT_BYTES);
    format!("{}{tail}", truncate(base, NAME_BYTES - tail.len()))
}

pub(crate) struct Quota(std::sync::Arc<tokio::sync::Semaphore>);
type Reservation = tokio::sync::OwnedSemaphorePermit;
impl Default for Quota {
    fn default() -> Self {
        Self(std::sync::Arc::new(tokio::sync::Semaphore::new(MAX_BYTES)))
    }
}
impl Quota {
    pub(crate) fn reserve(&self, bytes: usize) -> Result<Reservation, String> {
        let size = u32::try_from(bytes).map_err(|_| "File drag temporary storage unavailable")?;
        self.0
            .clone()
            .try_acquire_many_owned(size)
            .map_err(|_| "File drag temporary storage unavailable".into())
    }
}

#[derive(PartialEq, Eq)]
enum Phase {
    Ready,
    InDrag,
    Delivered,
    Removing,
}
struct File {
    path: PathBuf,
    // Only private directories we created are subject to recursive removal.
    directory: Option<PathBuf>,
    _reservation: Option<Reservation>,
    phase: Phase,
}

#[derive(Default)]
pub(crate) struct DragFiles {
    entries: HashMap<String, File>,
    closed: bool,
}

impl DragFiles {
    pub(crate) fn prepare(
        &mut self,
        bytes: &[u8],
        name: &str,
        reservation: Reservation,
    ) -> Result<String, String> {
        if self.closed || reservation.num_permits() != bytes.len() {
            return Err("File drag temporary storage unavailable".into());
        }
        let mut components = Path::new(name).components();
        if !matches!(components.next(), Some(Component::Normal(part)) if part == name)
            || components.next().is_some()
        {
            return Err("Invalid export filename".into());
        }
        let mut builder = tempfile::Builder::new();
        builder.prefix(PREFIX);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            builder.permissions(fs::Permissions::from_mode(0o700));
        }
        let dir = builder.tempdir().map_err(|e| e.to_string())?.keep();
        let path = dir.join(name);
        let handle = uuid::Uuid::new_v4().to_string();
        self.entries.insert(
            handle.clone(),
            File {
                path: path.clone(),
                directory: Some(dir),
                _reservation: Some(reservation),
                phase: Phase::Removing,
            },
        );
        let mut options = fs::OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.mode(0o600);
        }
        if let Err(e) = options
            .open(path)
            .and_then(|mut file| file.write_all(bytes))
        {
            self.remove(&handle)?;
            return Err(e.to_string());
        }
        self.entries.get_mut(&handle).unwrap().phase = Phase::Ready;
        Ok(handle)
    }

    /// Only the native Host resolver may supply this path.
    pub(crate) fn borrow(&mut self, authorized_path: PathBuf) -> Result<String, String> {
        if self.closed {
            return Err("File transfer closed".into());
        }
        let handle = uuid::Uuid::new_v4().to_string();
        self.entries.insert(
            handle.clone(),
            File {
                path: authorized_path,
                directory: None,
                _reservation: None,
                phase: Phase::Ready,
            },
        );
        Ok(handle)
    }

    pub(crate) fn ready_path(&self, handle: &str) -> Option<PathBuf> {
        self.entries
            .get(handle)
            .filter(|f| !self.closed && f.phase == Phase::Ready)
            .map(|f| f.path.clone())
    }

    pub(crate) fn begin_drag(&mut self, handle: &str) -> Option<PathBuf> {
        let entry = self.entries.get_mut(handle)?;
        if self.closed || entry.phase != Phase::Ready {
            return None;
        }
        entry.phase = Phase::InDrag;
        Some(entry.path.clone())
    }

    pub(crate) fn end_drag(&mut self, handle: &str, accepted: bool) -> Result<bool, String> {
        let Some(entry) = self.entries.get_mut(handle) else {
            return Ok(false);
        };
        if entry.phase != Phase::InDrag {
            return Ok(false);
        }
        if !accepted || self.closed {
            self.remove(handle)?;
            return Ok(false);
        }
        entry.phase = Phase::Delivered;
        Ok(true)
    }

    pub(crate) fn release(&mut self, handle: &str) -> Result<(), String> {
        if self
            .entries
            .get(handle)
            .is_some_and(|f| matches!(f.phase, Phase::Ready | Phase::Removing))
        {
            self.remove(handle)?;
        }
        Ok(())
    }

    pub(crate) fn expire(&mut self, handle: &str) -> Result<(), String> {
        if self
            .entries
            .get(handle)
            .is_some_and(|f| f.phase == Phase::Delivered)
        {
            self.remove(handle)?;
        }
        Ok(())
    }

    fn remove(&mut self, handle: &str) -> Result<(), String> {
        let Some(entry) = self.entries.get_mut(handle) else {
            return Ok(());
        };
        entry.phase = Phase::Removing;
        if let Some(dir) = &entry.directory {
            match fs::remove_dir_all(dir) {
                Ok(()) => (),
                Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                Err(e) => return Err(e.to_string()),
            }
        }
        self.entries.remove(handle);
        Ok(())
    }

    pub(crate) fn close(&mut self) -> Result<(), String> {
        self.closed = true;
        let mut error = None;
        for id in self.entries.keys().cloned().collect::<Vec<_>>() {
            if let Err(e) = self.remove(&id) {
                error.get_or_insert(e);
            }
        }
        error.map_or(Ok(()), Err)
    }
}

impl Drop for DragFiles {
    fn drop(&mut self) {
        if let Err(error) = self.close() {
            eprintln!("Temporary file cleanup: {error}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_follow_mime_and_windows_rules() {
        for (name, mime, extension, expected) in [
            (
                "photo.JPEG",
                "IMAGE/JPEG; charset=utf-8",
                None,
                "photo.JPEG",
            ),
            ("报告", "application/pdf", None, "报告.pdf"),
            ("report.png", "application/pdf", None, "report.pdf"),
            ("report.pdf", "application/pdf", Some(".bin"), "report.bin"),
            (
                "../../report.pdf",
                "application/pdf",
                None,
                "_.._report.pdf",
            ),
            ("COM².x", "application/x-unknown", None, "_COM².x"),
            ("  .. ", "", None, "file"),
            ("custom.asset", "application/x-custom", None, "custom.asset"),
        ] {
            assert_eq!(file_name(Some(name), mime, extension), expected);
        }
        let long = format!("{}.pdf", "😀".repeat(100));
        let name = file_name(Some(&long), "application/pdf", None);
        assert_eq!(name, format!("{}.pdf", "😀".repeat(62)));
    }

    #[test]
    fn a_delivered_copy_outlives_release_and_a_borrowed_file_outlives_cleanup() {
        let mut store = DragFiles::default();
        let quota = Quota::default();
        let h = store
            .prepare(
                b"snapshot",
                "x.bin",
                quota.reserve(b"snapshot".len()).unwrap(),
            )
            .unwrap();
        let path = store.begin_drag(&h).unwrap();
        assert!(store.begin_drag(&h).is_none());
        store.release(&h).unwrap();
        assert!(store.end_drag(&h, true).unwrap());
        store.release(&h).unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"snapshot");
        store.expire(&h).unwrap();
        assert!(!path.exists());
        assert_eq!(quota.0.available_permits(), MAX_BYTES);
        let original = tempfile::NamedTempFile::new().unwrap();
        let borrowed = store.borrow(original.path().into()).unwrap();
        assert!(store.begin_drag(&borrowed).is_some());
        store.close().unwrap();
        assert!(original.path().is_file());
        assert!(store.prepare(&[], "x", quota.reserve(0).unwrap()).is_err());
    }

    #[test]
    fn quota_and_failed_dispatch_keep_the_correct_disk_owner() {
        let mut store = DragFiles::default();
        let quota = Quota::default();
        let h = store
            .prepare(b"unused", "x", quota.reserve(b"unused".len()).unwrap())
            .unwrap();
        let path = store.entries[&h].path.clone();
        assert!(quota.reserve(MAX_BYTES).is_err());
        assert!(store
            .prepare(b"", "../escape", quota.reserve(b"".len()).unwrap())
            .is_err());
        store.release(&h).unwrap();
        assert!(!path.exists());
        let h = store
            .prepare(b"rejected", "x", quota.reserve(b"rejected".len()).unwrap())
            .unwrap();
        let path = store.begin_drag(&h).unwrap();
        assert!(!store.end_drag(&h, false).unwrap());
        assert!(!path.exists());
        assert_eq!(quota.0.available_permits(), MAX_BYTES);
    }
}
