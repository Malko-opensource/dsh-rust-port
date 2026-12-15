//! Disk identities of loaded module files (packages/boot/hmr/src/module-files.ts),
//! used to find modules whose files changed after loading.
//!
//! A module is stale when its file disappeared or its identity (inode, size,
//! modification time) differs from the recorded one. Change time is not
//! recorded: creating a hard link to a file, as pnpm does when it imports
//! from its store, changes it without changing content. A module first loaded
//! after the last observation has no record; it is stale when its file was
//! modified at or after that observation, less the timestamp resolution.
use std::collections::{HashMap, HashSet};

use super::urls::file_url_to_path;

/// Coarsest file timestamp resolution among supported filesystems (FAT
/// stores modification times in 2-second units).
const TIMESTAMP_RESOLUTION_MS: f64 = 2000.0;

struct FileIdentity {
    /// `ino:size:mtimeMs`, as the original's key.
    key: String,
    /// Modification time in epoch milliseconds.
    modified_at: f64,
}

/// Node's `stats.mtimeMs`: epoch milliseconds with a fractional part.
fn mtime_ms(metadata: &std::fs::Metadata) -> f64 {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        metadata.mtime() as f64 * 1000.0 + metadata.mtime_nsec() as f64 / 1_000_000.0
    }
    #[cfg(not(unix))]
    {
        metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(std::time::UNIX_EPOCH).ok())
            .map_or(0.0, |elapsed| elapsed.as_secs_f64() * 1000.0)
    }
}

/// `String(stats.ino)`. On Windows libuv reports the NTFS file index, a
/// JavaScript number there (a double above 2^53).
fn inode(path: &std::path::Path, metadata: &std::fs::Metadata) -> String {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let _ = path;
        metadata.ino().to_string()
    }
    #[cfg(windows)]
    {
        let _ = metadata;
        let index = crate::file_version::FileVersion::at(path).ok().flatten().map_or(0, |version| version.identity().1);
        js_integer(index as f64)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = (path, metadata);
        "0".to_owned()
    }
}

/// JavaScript's `String(number)` for the millisecond values a stat yields.
fn js_number(value: f64) -> String {
    if value.fract() == 0.0 && value.abs() < 1e21 {
        format!("{}", value as i64)
    } else {
        // Shortest round-trip text, as V8 prints doubles.
        let text = format!("{value}");
        text
    }
}

/// JavaScript's `String(n)` for an integral double below 1e21: the shortest
/// round-trip digits, padded with zeros (`2 ** 64` is `18446744073709552000`).
#[cfg_attr(not(windows), allow(dead_code))]
fn js_integer(value: f64) -> String {
    let shortest = format!("{value:e}");
    let (mantissa, exponent) = shortest.split_once('e').unwrap_or((&shortest, "0"));
    let digits: String = mantissa.chars().filter(char::is_ascii_digit).collect();
    let exponent: usize = exponent.parse().unwrap_or(0);
    format!("{digits:0<width$}", width = exponent + 1)
}

fn identity_of(url: &str) -> Option<FileIdentity> {
    let path = file_url_to_path(url)?;
    // A removed or unreadable file no longer provides the loaded module.
    let metadata = std::fs::metadata(&path).ok()?;
    let modified_at = mtime_ms(&metadata);
    Some(FileIdentity {
        key: format!("{}:{}:{}", inode(&path, &metadata), metadata.len(), js_number(modified_at)),
        modified_at,
    })
}

/// The result of [`ModuleFiles::compare`].
pub struct Comparison {
    pub stale: HashSet<String>,
    /// The identity read for each compared URL (`None` for a missing file).
    pub seen: HashMap<String, Option<String>>,
}

/// Records the identities of loaded `file:` modules.
pub struct ModuleFiles {
    /// Identity per recorded module; `None` marks a stale module, such as a
    /// pending one first loaded after the last observation.
    records: HashMap<String, Option<String>>,
    observed_at: f64,
}

impl Default for ModuleFiles {
    fn default() -> Self {
        Self { records: HashMap::new(), observed_at: crate::plugins::now_ms() as f64 }
    }
}

impl ModuleFiles {
    /// The current time of the clock the operating system stamps local file
    /// writes with, read from a new marker file that is removed again; the
    /// system clock when no marker can be created.
    pub fn now(&self) -> f64 {
        self.now_in(&std::env::temp_dir())
    }

    pub(super) fn now_in(&self, temp: &std::path::Path) -> f64 {
        let directory = match tempfile::Builder::new().prefix("dsh-hmr-clock-").tempdir_in(temp) {
            Ok(directory) => directory,
            // An unwritable temporary directory leaves the less precise system clock.
            Err(_) => return crate::plugins::now_ms() as f64,
        };
        let marker = directory.path().join("now");
        let time = std::fs::write(&marker, b"")
            .and_then(|()| std::fs::metadata(&marker))
            .map(|metadata| mtime_ms(&metadata));
        let path = directory.path().to_path_buf();
        drop(directory);
        let _ = std::fs::remove_dir_all(path);
        // The original throws from writeFileSync/statSync after creating the
        // directory; the port falls back to the system clock instead.
        time.unwrap_or_else(|_| crate::plugins::now_ms() as f64)
    }

    /// Compare loaded file modules with disk.
    pub fn compare<'a>(&self, urls: impl IntoIterator<Item = &'a String>) -> Comparison {
        let mut stale = HashSet::new();
        let mut seen = HashMap::new();
        for url in urls {
            let identity = identity_of(url);
            seen.insert(url.clone(), identity.as_ref().map(|identity| identity.key.clone()));
            let Some(identity) = identity else {
                stale.insert(url.clone());
                continue;
            };
            let changed = match self.records.get(url) {
                Some(record) => record.as_deref() != Some(identity.key.as_str()),
                None => identity.modified_at >= self.observed_at - TIMESTAMP_RESOLUTION_MS,
            };
            if changed {
                stale.insert(url.clone());
            }
        }
        Comparison { stale, seen }
    }

    /// Replace every record with the identities of the given loaded modules.
    /// `seen` supplies identities read earlier, `retained` modules keep their
    /// record (or are stale without one), and `at` is the observation time
    /// for unrecorded modules (default [`ModuleFiles::now`]).
    pub fn observe<'a>(
        &mut self,
        urls: impl IntoIterator<Item = &'a String>,
        seen: Option<&HashMap<String, Option<String>>>,
        retained: Option<&HashSet<String>>,
        at: Option<f64>,
    ) {
        let at = at.unwrap_or_else(|| self.now());
        let mut records = HashMap::new();
        for url in urls {
            if retained.is_some_and(|retained| retained.contains(url)) {
                records.insert(url.clone(), self.records.get(url).cloned().flatten());
            } else if let Some(identity) = seen.and_then(|seen| seen.get(url)) {
                records.insert(url.clone(), identity.clone());
            } else {
                // A write in the same file clock tick as `at` counts as earlier.
                let identity = identity_of(url);
                records.insert(
                    url.clone(),
                    identity.filter(|identity| identity.modified_at <= at).map(|identity| identity.key),
                );
            }
        }
        self.records = records;
        self.observed_at = at;
    }

    /// Record the current identity of modules just evaluated again.
    pub fn refresh<'a>(&mut self, urls: impl IntoIterator<Item = &'a String>) {
        for url in urls {
            self.records.insert(url.clone(), identity_of(url).map(|identity| identity.key));
        }
    }
}

#[cfg(test)]
mod js_integer_tests {
    #[test]
    fn prints_integral_doubles_as_javascript_does() {
        assert_eq!(super::js_integer(0.0), "0");
        assert_eq!(super::js_integer(1_688_849_860_263_936.0), "1688849860263936");
        assert_eq!(super::js_integer(u64::MAX as f64), "18446744073709552000");
        assert_eq!(super::js_integer(9_007_199_254_740_993_u64 as f64), "9007199254740992");
    }
}
