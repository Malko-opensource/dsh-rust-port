//! Cases from `packages/experimental/environment-ssh-config/tests/discover.spec.ts` (real files in a temporary
//! directory that also stands in for the home directory) and the configuration checks of
//! `loader-composition.spec.ts`.

use super::*;
use serde_json::json;

struct Home {
    _dir: tempfile::TempDir,
    root: PathBuf,
    file: PathBuf,
}

fn source(text: &str) -> Home {
    let dir = tempfile::tempdir().unwrap();
    // The real path as Node's `realpath` spells it (no `\\?\` prefix on Windows), so Include lines name it the way
    // a user's configuration would.
    let root = dunce::canonicalize(dir.path()).unwrap();
    let file = root.join("config");
    std::fs::write(&file, text).unwrap();
    Home {
        _dir: dir,
        root,
        file,
    }
}

fn discover(
    home: &Home,
    file: &Path,
    optional: bool,
) -> Result<(Vec<String>, BTreeSet<PathBuf>), String> {
    let mut directories = BTreeSet::new();
    discover_hosts(file, optional, &home.root, &mut directories)
        .map(|aliases| (aliases, directories))
}

fn set(paths: &[&Path]) -> BTreeSet<PathBuf> {
    paths.iter().map(|p| p.to_path_buf()).collect()
}

#[test]
fn enumerates_concrete_aliases_includes_and_declaration_order_without_evaluating_match_exec() {
    let h = source("");
    let included = h.root.join("hosts");
    std::fs::create_dir(&included).unwrap();
    std::fs::write(
        included.join("a.conf"),
        "Host included duplicate\n  HostName box.example\n",
    )
    .unwrap();
    std::fs::write(included.join("b.conf"), "Host last\n").unwrap();
    std::fs::write(
        &h.file,
        [
            "# comment",
            &format!("Include {}/*.conf", included.display()),
            "Host first duplicate *.example !refused host? [ab]",
            "  HostName first.example",
            "Match exec \"touch should-not-run\"",
            "  User nobody",
            "Host first final",
        ]
        .join("\n"),
    )
    .unwrap();
    let (aliases, directories) = discover(&h, &h.file, false).unwrap();
    assert_eq!(aliases, ["included", "duplicate", "last", "first", "final"]);
    assert_eq!(directories, set(&[&h.root, &included]));
    assert!(!h.root.join("should-not-run").exists());
}

#[test]
fn ignores_unmatched_include_patterns_and_repeated_completed_includes() {
    let h = source("");
    let child = h.root.join("child");
    std::fs::write(&child, "Host child\n").unwrap();
    std::fs::write(
        &h.file,
        format!(
            "Include {0}\nInclude {0}\nInclude {1}/absent-*\n",
            child.display(),
            h.root.display()
        ),
    )
    .unwrap();
    assert_eq!(discover(&h, &h.file, false).unwrap().0, ["child"]);
}

#[test]
fn follows_host_star_includes_but_excludes_conditional_host_and_match_includes() {
    let h = source("");
    let allowed = h.root.join("allowed");
    let conditional = h.root.join("conditional");
    std::fs::write(&allowed, "Host shared\n  HostName 127.0.0.99\n").unwrap();
    std::fs::write(&conditional, "Host hidden\n  HostName 127.0.0.88\n").unwrap();
    std::fs::write(
        &h.file,
        format!(
            "Host gate\n Include {0}\nMatch exec \"false\"\n Include {0}\nHost *\n Include {1}\n",
            conditional.display(),
            allowed.display()
        ),
    )
    .unwrap();
    assert_eq!(discover(&h, &h.file, false).unwrap().0, ["gate", "shared"]);
}

#[test]
fn resolves_relative_include_paths_from_the_user_ssh_directory() {
    let h = source("Include relative.conf\n");
    std::fs::create_dir(h.root.join(".ssh")).unwrap();
    std::fs::write(h.root.join(".ssh/relative.conf"), "Host relative\n").unwrap();
    let (aliases, directories) = discover(&h, &h.file, false).unwrap();
    assert_eq!(aliases, ["relative"]);
    assert_eq!(directories, set(&[&h.root, &h.root.join(".ssh")]));
}

#[test]
fn rejects_include_cycles_missing_source_files_and_unparsable_files_naming_the_file() {
    let h = source("");
    std::fs::write(&h.file, format!("Include {}\n", h.file.display())).unwrap();
    assert!(discover(&h, &h.file, false)
        .unwrap_err()
        .contains("Include cycle"));
    assert!(discover(&h, &h.root.join("missing"), false)
        .unwrap_err()
        .contains("ENOENT"));
    std::fs::write(&h.file, "Host \"unterminated\n").unwrap();
    assert_eq!(
        discover(&h, &h.file, false).unwrap_err(),
        format!(
            "Cannot parse SSH configuration {}: Unexpected line break at unterminated",
            h.file.display()
        )
    );
}

#[cfg(unix)]
#[test]
fn watches_the_directories_of_symbolic_links_and_their_targets_and_where_missing_files_can_appear()
{
    let h = source("");
    let target = h.root.join("dotfiles");
    let links = h.root.join("links");
    std::fs::create_dir(&target).unwrap();
    std::fs::create_dir(&links).unwrap();
    std::fs::write(target.join("work.conf"), "Host work\n").unwrap();
    std::os::unix::fs::symlink(target.join("work.conf"), links.join("work.conf")).unwrap();
    std::fs::write(
        &h.file,
        format!(
            "Include {}/work.conf {}/later/hosts.d/*.conf\n",
            links.display(),
            h.root.display()
        ),
    )
    .unwrap();
    let (aliases, directories) = discover(&h, &h.file, false).unwrap();
    assert_eq!(aliases, ["work"]);
    assert_eq!(directories, set(&[&h.root, &links, &target]));
}

#[test]
fn watches_every_directory_a_wildcard_directory_segment_can_match() {
    let h = source("");
    let nested = h.root.join("teams");
    std::fs::create_dir_all(nested.join("a/ssh")).unwrap();
    std::fs::create_dir_all(nested.join("b")).unwrap();
    std::fs::write(nested.join("note"), "").unwrap();
    std::fs::write(nested.join("a/ssh/config"), "Host team-a\n").unwrap();
    std::fs::write(
        &h.file,
        format!("Include {}/*/ssh/config\n", nested.display()),
    )
    .unwrap();
    let (aliases, directories) = discover(&h, &h.file, false).unwrap();
    assert_eq!(aliases, ["team-a"]);
    assert_eq!(
        directories,
        set(&[
            &h.root,
            &nested.join("a/ssh"),
            &nested.join("a"),
            &nested.join("b"),
            &nested
        ])
    );
}

#[test]
fn treats_an_absent_optional_file_as_declaring_no_aliases() {
    let h = source("");
    let ssh = h.root.join(".ssh");
    assert_eq!(
        discover(&h, &ssh.join("config"), true).unwrap(),
        (vec![], set(&[&h.root]))
    );
    std::fs::create_dir(&ssh).unwrap();
    assert_eq!(
        discover(&h, &ssh.join("config"), true).unwrap(),
        (vec![], set(&[&ssh]))
    );
    std::fs::write(ssh.join("config"), "Host home\n").unwrap();
    assert_eq!(discover(&h, &ssh.join("config"), true).unwrap().0, ["home"]);
    std::fs::remove_dir_all(&ssh).unwrap();
    std::fs::write(&ssh, "").unwrap();
    // A file where a directory should be: POSIX `lstat` fails with ENOTDIR, which the original rethrows. On Windows
    // libuv reports ENOENT for the same path, so the original treats the file as absent and watches the nearest
    // existing directory (the root, since `.ssh` itself is a file).
    #[cfg(unix)]
    assert!(discover(&h, &ssh.join("config"), true)
        .unwrap_err()
        .contains("ENOTDIR"));
    #[cfg(windows)]
    assert_eq!(
        discover(&h, &ssh.join("config"), true).unwrap(),
        (vec![], set(&[&h.root]))
    );
}

#[cfg(unix)]
#[test]
fn watches_the_nearest_existing_directory_below_a_file_or_a_symbolic_link_loop() {
    let h = source("");
    std::fs::write(
        &h.file,
        format!("Include {}/sub/*.conf\n", h.file.display()),
    )
    .unwrap();
    assert_eq!(
        discover(&h, &h.file, false).unwrap(),
        (vec![], set(&[&h.root]))
    );
    std::os::unix::fs::symlink(h.root.join("b"), h.root.join("a")).unwrap();
    std::os::unix::fs::symlink(h.root.join("a"), h.root.join("b")).unwrap();
    std::fs::write(&h.file, format!("Include {}/a/*.conf\n", h.root.display())).unwrap();
    assert!(discover(&h, &h.file, false).unwrap_err().contains("ELOOP"));
}

#[test]
fn reports_the_directories_reached_before_a_failure() {
    let h = source("");
    let broken = h.root.join("broken");
    std::fs::create_dir(&broken).unwrap();
    std::fs::write(broken.join("hosts.conf"), "Host \"unterminated\n").unwrap();
    std::fs::write(&h.file, format!("Include {}/*.conf\n", broken.display())).unwrap();
    let mut directories = BTreeSet::new();
    assert!(discover_hosts(&h.file, false, &h.root, &mut directories)
        .unwrap_err()
        .contains("Cannot parse SSH configuration"));
    assert_eq!(directories, set(&[&h.root, &broken]));
}

#[test]
fn parses_ssh_config_values_like_ssh_config_5() {
    let lines = parse_ssh_config(
        "Host=a \"b c\" d # note\nHostName x # trailing\nMatch host y exec \"z\"\n",
    )
    .unwrap();
    assert_eq!(lines[0].words, ["a", "b c", "d"]);
    assert_eq!(lines[0].config.as_ref().unwrap()[0].words, ["x"]);
    assert_eq!(lines[1].param, "Match");
    assert_eq!(
        parse_ssh_config("Match exec\n").unwrap_err(),
        "Missing value for match criteria exec"
    );
    assert!(
        glob_segment("*.conf", "a.conf")
            && !glob_segment("*.conf", ".a.conf")
            && glob_segment("[ab]?", "bz")
            && glob_segment("{x,y}.d", "y.d")
    );
}

/// An absolute home directory: `path.resolve` keeps it as it is, so the default file is `<home>/.ssh/config` on both
/// platforms (a rooted `/home/me` would gain the current drive on Windows, as `path.win32.resolve` gives it).
#[cfg(unix)]
const HOME: &str = "/home/me";
#[cfg(windows)]
const HOME: &str = r"C:\home\me";

fn joined_home(rest: &str) -> String {
    if cfg!(windows) {
        format!("{HOME}\\{}", rest.replace('/', "\\"))
    } else {
        format!("{HOME}/{rest}")
    }
}

// loader-composition.spec.ts: configuration checks, allowlist and handle prefix, reconcile choices.
#[test]
fn validates_configuration_and_plans_children() {
    let home = HOME;
    assert!(
        Config::parse(&json!({ "ssh": { "host": "override" } }), home)
            .unwrap_err()
            .contains("ssh.host is supplied")
    );
    assert!(
        Config::parse(&json!({ "ssh": { "unknownField": true } }), home)
            .unwrap_err()
            .contains("unknownField")
    );
    assert!(Config::parse(&json!({ "ssh": { "killGraceMs": 0 } }), home).is_err());
    assert!(Config::parse(&json!({ "debounceMs": -1 }), home).is_err());
    let config =
        Config::parse(&json!({ "hosts": ["test"], "handlePrefix": "work-" }), home).unwrap();
    assert!(config.optional(home));
    let aliases = vec!["build".to_string(), "test".to_string()];
    assert_eq!(config.select(&aliases), ["test"]);
    assert_eq!(
        config.check_declared(&["build".into()], "/f").unwrap_err(),
        "SSH Host alias \"test\" is not declared in /f"
    );
    let child = config.child_config("test", "/f");
    assert_eq!(child["handle"], "work-test");
    environment_ssh::Config::parse(&child).unwrap();
    let plan = reconcile_plan(
        &config,
        "/f",
        &["test".into(), "gone".into()],
        &["test".into(), "new".into(), "taken".into()],
        &["work-taken".into()],
    );
    assert_eq!(plan.remove, [("gone".to_string(), None)]);
    assert_eq!(plan.add, [("new".to_string(), "work-new".to_string())]);
    let removed = reconcile_plan(&config, "/f", &["test".into()], &[], &[]);
    assert_eq!(
        removed.remove[0].1.as_deref(),
        Some("SSH Host alias \"test\" is no longer declared in /f; its environment is removed")
    );
}

// index.ts `Config` + `configSchema`: schemastery types, then zod; messages recorded with the original.
#[test]
fn rejects_malformed_allowlists_and_resolves_the_file() {
    let home = HOME;
    let null_host = Config::parse(&json!({ "hosts": [null] }), home).unwrap_err();
    assert_eq!(null_host, "[\n  {\n    \"expected\": \"string\",\n    \"code\": \"invalid_type\",\n    \"path\": [\n      \"hosts\",\n      0\n    ],\n    \"message\": \"Invalid input: expected string, received null\"\n  }\n]");
    let empty_host = Config::parse(&json!({ "hosts": [""] }), home).unwrap_err();
    assert_eq!(empty_host, "[\n  {\n    \"origin\": \"string\",\n    \"code\": \"too_small\",\n    \"minimum\": 1,\n    \"inclusive\": true,\n    \"path\": [\n      \"hosts\",\n      0\n    ],\n    \"message\": \"Too small: expected string to have >=1 characters\"\n  }\n]");
    assert_eq!(
        Config::parse(&json!({ "hosts": [1] }), home).unwrap_err(),
        "$.hosts[0] expected string but got 1"
    );
    assert_eq!(
        Config::parse(&json!({ "hosts": "a" }), home).unwrap_err(),
        "$.hosts expected array but got a"
    );
    assert!(Config::parse(&json!({ "file": "" }), home)
        .unwrap_err()
        .contains("\"file\""));
    assert!(Config::parse(&json!({ "handlePrefix": "" }), home)
        .unwrap_err()
        .contains("\"handlePrefix\""));
    let explicit = Config::parse(&json!({ "file": "~/.ssh/../.ssh/config" }), home).unwrap();
    assert_eq!(explicit.file, joined_home(".ssh/config"));
    assert!(explicit.optional(home));
    assert!(!Config::parse(&json!({ "file": "~/other" }), home)
        .unwrap()
        .optional(home));
}

// `fs.glob` `**`: zero or more directories, skipping dot entries and not entering linked directories.
#[cfg(unix)]
#[test]
fn follows_double_star_includes_like_fs_glob() {
    let h = source("");
    std::fs::create_dir_all(h.root.join("d/a/b")).unwrap();
    std::fs::create_dir_all(h.root.join("d/.hidden")).unwrap();
    std::fs::create_dir_all(h.root.join("t")).unwrap();
    std::fs::write(h.root.join("d/top.conf"), "Host top\n").unwrap();
    std::fs::write(h.root.join("d/a/b/deep.conf"), "Host deep\n").unwrap();
    std::fs::write(h.root.join("d/.hidden/hidden.conf"), "Host hidden\n").unwrap();
    std::fs::write(h.root.join("t/linked.conf"), "Host linked\n").unwrap();
    std::os::unix::fs::symlink(h.root.join("t"), h.root.join("d/link")).unwrap();
    std::fs::write(
        &h.file,
        format!("Include {}/d/**/*.conf\n", h.root.display()),
    )
    .unwrap();
    assert_eq!(discover(&h, &h.file, false).unwrap().0, ["deep", "top"]);
}

// `fs.globSync` with Node 26.13.1 on the same tree: the entry matched right after `**` is not descended through
// when it is a link; links matched by later segments, or without `**`, are.
#[cfg(unix)]
#[test]
fn glob_stops_at_links_found_by_double_star() {
    let dir = tempfile::tempdir().unwrap();
    let top = dir.path().canonicalize().unwrap();
    let b = top.join("b");
    std::fs::create_dir_all(b.join("real/sub")).unwrap();
    std::fs::create_dir_all(top.join("target")).unwrap();
    std::fs::write(top.join("target/file"), "x").unwrap();
    std::fs::write(b.join("real/file"), "y").unwrap();
    std::fs::write(b.join("real/sub/file"), "z").unwrap();
    std::os::unix::fs::symlink("../target", b.join("link")).unwrap();
    std::os::unix::fs::symlink("../../target", b.join("real/rlink")).unwrap();
    for (pattern, expected) in [
        ("**/link/file", vec![]),
        ("**/link", vec!["link"]),
        ("link/**/file", vec!["link/file"]),
        ("**/real/rlink/file", vec!["real/rlink/file"]),
        ("**/l*/file", vec![]),
        ("link/file", vec!["link/file"]),
        ("**/file", vec!["real/file", "real/sub/file"]),
        ("**/rlink/file", vec![]),
        ("real/**/rlink/file", vec![]),
        ("**/sub/file", vec!["real/sub/file"]),
        ("**/real/file", vec!["real/file"]),
        ("real/rlink/file", vec!["real/rlink/file"]),
        ("*/rlink/file", vec!["real/rlink/file"]),
    ] {
        let mut found: Vec<String> = super::glob(&format!("{}/{pattern}", b.display()), false)
            .iter()
            .map(|p| p.strip_prefix(&b).unwrap().to_string_lossy().into_owned())
            .collect();
        found.sort();
        assert_eq!(found, expected, "{pattern}");
    }
    // Directory discovery keeps a `withFileTypes` entry whose own type is a directory: the links to `target` are
    // not (Node 24.22.3 and 26.13.1, exp-scripts/tmp/globd/rec.mjs on the same tree).
    for (pattern, expected) in [
        ("*", vec!["real"]),
        ("*/*", vec!["real/sub"]),
        ("real/*", vec!["real/sub"]),
        ("**", vec!["", "real", "real/sub"]),
        ("l*", vec![]),
        ("re*/*", vec!["real/sub"]),
        ("*/s*", vec!["real/sub"]),
    ] {
        let mut found: Vec<String> = super::glob(&format!("{}/{pattern}", b.display()), true)
            .iter()
            .map(|p| p.strip_prefix(&b).unwrap().to_string_lossy().into_owned())
            .collect();
        found.sort();
        assert_eq!(found, expected, "directories of {pattern}");
    }
}
