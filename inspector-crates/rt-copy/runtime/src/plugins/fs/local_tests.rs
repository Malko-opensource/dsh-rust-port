//! Cases from packages/fs/fs-local/tests/filesystem.spec.ts and
//! fsio.spec.ts, against the provider directly.
use super::*;
use serde_json::json;

struct Dir {
    _temp: tempfile::TempDir,
    path: String,
    fs: LocalFileSystem,
}

fn dir() -> Dir {
    let temp = tempfile::Builder::new()
        .prefix("fs-local-")
        .tempdir_in(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../core-fs"))
        .unwrap();
    let path = dunce::canonicalize(temp.path()).unwrap().to_string_lossy().into_owned();
    let fs = LocalFileSystem::new(LocalConfig::parse(&json!({"cwd": path})).unwrap());
    Dir { _temp: temp, path, fs }
}

impl Dir {
    fn file(&self, name: &str) -> String {
        format!("{}/{name}", self.path)
    }
    fn put(&self, name: &str, bytes: &[u8]) {
        std::fs::write(self.file(name), bytes).unwrap();
    }
    fn get(&self, name: &str) -> String {
        std::fs::read_to_string(self.file(name)).unwrap()
    }
    fn target(&self, name: &str) -> FsTarget {
        self.fs.resolve(name, None, None).unwrap()
    }
    fn version(&self, name: &str) -> FsVersion {
        self.fs.stat(&self.target(name), None).unwrap().unwrap().version
    }
}

fn code<T: std::fmt::Debug>(result: Result<T, FsError>) -> &'static str {
    result.unwrap_err().code.as_str()
}

#[test]
fn config_rejects_an_invalid_diff_basis() {
    let max = 536_870_888u64;
    assert_eq!(LocalConfig::parse(&json!({"diffBasisMaxBytes": max})).unwrap().diff_basis_max_bytes, max as f64);
    for bad in [json!(0), json!(-1), json!(1.5), json!(max + 1), json!(9_007_199_254_740_992u64)] {
        assert_eq!(
            LocalConfig::parse(&json!({"diffBasisMaxBytes": bad})).err().unwrap(),
            format!("fs-local: diffBasisMaxBytes must be a positive safe integer no greater than {max}")
        );
    }
    assert_eq!(LocalConfig::parse(&json!({"cwd": 5})).err().unwrap(), "$.cwd expected string but got 5");
    assert_eq!(
        LocalConfig::parse(&json!({"diffBasisMaxBytes": "x"})).err().unwrap(),
        "$.diffBasisMaxBytes expected number but got x"
    );
}

#[test]
fn resolves_against_the_call_cwd_and_ignores_it_for_absolute_paths() {
    let d = dir();
    let other = tempfile::Builder::new().prefix("fs-other-").tempdir_in(concat!(env!("CARGO_MANIFEST_DIR"), "/../../../core-fs")).unwrap();
    let other_path = dunce::canonicalize(other.path()).unwrap().to_string_lossy().into_owned();
    std::fs::write(format!("{other_path}/x.txt"), "in other").unwrap();
    let via = d.fs.resolve("x.txt", Some(&other_path), None).unwrap();
    assert_eq!(d.fs.read_text(&via, None).unwrap(), "in other");
    assert_eq!(code(d.fs.read_text(&d.target("x.txt"), None)), "FS_NOT_FOUND");
    d.put("abs.txt", b"absolute");
    let abs = d.fs.resolve(&d.file("abs.txt"), Some("/nonexistent-base"), None).unwrap();
    assert_eq!(d.fs.read_text(&abs, None).unwrap(), "absolute");
    assert_eq!(code(d.fs.resolve("   ", None, None)), "FS_NOT_FOUND");
}

#[test]
fn read_text_rejects_missing_directory_binary_and_invalid_utf8() {
    let d = dir();
    assert_eq!(code(d.fs.read_text(&d.target("nope"), None)), "FS_NOT_FOUND");
    assert_eq!(code(d.fs.read_text(&d.target("."), None)), "FS_NOT_REGULAR_FILE");
    d.put("bin", &[0x68, 0x00, 0x69]);
    assert_eq!(code(d.fs.read_text(&d.target("bin"), None)), "FS_NOT_TEXT");
    d.put("bad", &[0x68, 0xff, 0x69]);
    assert_eq!(code(d.fs.read_text(&d.target("bad"), None)), "FS_NOT_TEXT");
    d.put("bom", b"\xef\xbb\xbfhi");
    assert_eq!(d.fs.read_text(&d.target("bom"), None).unwrap(), "hi");
    d.put("s", b"one\ntwo\nthree");
    let streamed: String = d.fs.stream_text(&d.target("s"), None).unwrap().map(Result::unwrap).collect();
    assert_eq!(streamed, "one\ntwo\nthree");
}

#[test]
fn guarded_writes_follow_their_intent() {
    let d = dir();
    let created = d.fs.write_text(&d.target("new.txt"), "fresh", Some(&FsWriteIntent::CreateIfAbsent), None, None).unwrap();
    assert_eq!(created.operation, WriteOperation::Create);
    assert_eq!(d.get("new.txt"), "fresh");

    d.put("a.txt", b"old");
    assert_eq!(
        code(d.fs.write_text(&d.target("a.txt"), "new", Some(&FsWriteIntent::CreateIfAbsent), None, None)),
        "FS_NOT_OBSERVED"
    );
    assert_eq!(d.get("a.txt"), "old");

    let version = d.version("a.txt");
    let updated = d.fs.write_text(&d.target("a.txt"), "new", Some(&FsWriteIntent::ReplaceIfVersion(version.clone())), None, None).unwrap();
    assert_eq!(updated.operation, WriteOperation::Update);
    assert_eq!(updated.before.as_deref(), Some("old"));
    assert_eq!(d.get("a.txt"), "new");
    assert_eq!(
        code(d.fs.write_text(&d.target("a.txt"), "v2", Some(&FsWriteIntent::ReplaceIfVersion(version)), None, None)),
        "FS_STALE_VERSION"
    );

    let gone = d.version("a.txt");
    std::fs::remove_file(d.file("a.txt")).unwrap();
    assert_eq!(
        code(d.fs.write_text(&d.target("a.txt"), "v2", Some(&FsWriteIntent::ReplaceIfVersion(gone)), None, None)),
        "FS_STALE_VERSION"
    );
    assert!(!std::path::Path::new(&d.file("a.txt")).exists());
    assert_eq!(
        code(d.fs.write_text(&d.target("."), "x", Some(&FsWriteIntent::CreateIfAbsent), None, None)),
        "FS_NOT_REGULAR_FILE"
    );
    let leftovers: Vec<_> = std::fs::read_dir(&d.path).unwrap().filter_map(Result::ok)
        .filter(|e| e.file_name().to_string_lossy().ends_with(".tmpdir")).collect();
    assert!(leftovers.is_empty());
}

#[cfg(unix)]
#[test]
fn create_if_absent_preserves_a_dangling_symlink() {
    let d = dir();
    std::os::unix::fs::symlink(d.file("missing-target"), d.file("dangling")).unwrap();
    assert_eq!(
        code(d.fs.write_text(&d.target("dangling"), "ours", Some(&FsWriteIntent::CreateIfAbsent), None, None)),
        "FS_NOT_REGULAR_FILE"
    );
    assert!(std::fs::read_to_string(d.file("dangling")).is_err());
}

#[test]
fn edits_keep_crlf_and_check_freshness_first() {
    let d = dir();
    d.put("a.txt", b"a\r\nOLD\r\nb\r\n");
    let edit = |old: &str, new: &str, all: bool| FsEditRequest { old_string: old.into(), new_string: new.into(), replace_all: all };
    let outcome = d.fs.edit_text(&d.target("a.txt"), &edit("OLD", "NEW", false), None, None, None).unwrap();
    assert_eq!(outcome.before, "a\nOLD\nb\n");
    assert_eq!(outcome.after, "a\nNEW\nb\n");
    assert_eq!(d.get("a.txt"), "a\r\nNEW\r\nb\r\n");

    d.put("h.txt", b"hello world");
    let stale = d.version("h.txt");
    d.put("h.txt", b"goodbye");
    assert_eq!(code(d.fs.edit_text(&d.target("h.txt"), &edit("world", "there", false), Some(&stale), None, None)), "FS_STALE_VERSION");
    assert_eq!(code(d.fs.edit_text(&d.target("missing.txt"), &edit("a", "b", false), None, None, None)), "FS_STALE_VERSION");
    assert_eq!(code(d.fs.edit_text(&d.target("h.txt"), &edit("absent", "x", false), None, None, None)), "FS_EDIT_NOT_FOUND");
    assert_eq!(code(d.fs.edit_text(&d.target("."), &edit("a", "b", false), Some(&"v".to_owned()), None, None)), "FS_NOT_REGULAR_FILE");

    d.put("m.txt", b"a a a");
    let version = d.version("m.txt");
    assert_eq!(code(d.fs.edit_text(&d.target("m.txt"), &edit("z", "X", false), Some(&version), None, None)), "FS_EDIT_NOT_FOUND");
    assert_eq!(code(d.fs.edit_text(&d.target("m.txt"), &edit("a", "X", false), Some(&version), None, None)), "FS_AMBIGUOUS_EDIT");
    let all = d.fs.edit_text(&d.target("m.txt"), &edit("a", "b", true), Some(&version), None, None).unwrap();
    assert_eq!(all.after, "b b b");
}

#[test]
fn list_dir_reports_types_and_missing_parents() {
    let d = dir();
    d.put("a.txt", b"x");
    std::fs::create_dir(d.file("sub")).unwrap();
    let entries = d.fs.list_dir(&d.target("."), None).unwrap();
    let names: Vec<(&str, FileType)> = entries.iter().map(|e| (e.name.as_str(), e.file_type)).collect();
    assert_eq!(names, [("a.txt", FileType::File), ("sub", FileType::Directory)]);
    assert_eq!(code(d.fs.list_dir(&d.target("missing"), None)), "FS_NOT_FOUND");
    assert_eq!(code(d.fs.list_dir(&d.target("a.txt"), None)), "FS_NOT_DIRECTORY");
}
