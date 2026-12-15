//! Pure decisions of `src/pack.ts`. File maps are ordered `(image path, bytes)`
//! lists in `Object.entries` order (see `webworker_runtime::tar::js_record_order`).

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::glob::GlobSet;
use super::rules::{EXCLUDE, EXCLUDE_WORKSPACE, PAGE_ASSETS};
use crate::experimental::webworker_runtime::image_layout::{
    IMAGE_HOME_DIRECTORY, IMAGE_MANIFEST_PATH, IMAGE_OVERLAY_DIRECTORIES,
};
use crate::experimental::webworker_runtime::tar::pack_tar;

/// `PROFILE_PATCH_FILENAME` of dsh-app-boot.
pub const PROFILE_PATCH_FILENAME: &str = "cordis.patch.yml";
/// `PROFILES_DIR` of dsh-app-boot.
pub const PROFILES_DIR: &str = "profiles";
/// Image path of the manifest.
pub const MANIFEST_PATH: &str = IMAGE_MANIFEST_PATH;
/// `home/cordis.patch.yml`.
pub const HOME_PATCH_PATH: &str = "home/cordis.patch.yml";

/// Image files, in `Object.entries` order.
pub type ImageFiles = Vec<(String, Vec<u8>)>;

/// Image path of one profile's patch.
pub fn profile_patch_path(profile: &str) -> String {
    format!("{IMAGE_HOME_DIRECTORY}/{PROFILES_DIR}/{profile}/{PROFILE_PATCH_FILENAME}")
}

static EXCLUDED: LazyLock<GlobSet> = LazyLock::new(|| GlobSet::new(EXCLUDE));
static WORKSPACE_EXCLUDED: LazyLock<GlobSet> =
    LazyLock::new(|| GlobSet::new(&[EXCLUDE, EXCLUDE_WORKSPACE].concat()));
static PAGE_ASSET: LazyLock<GlobSet> = LazyLock::new(|| GlobSet::new(PAGE_ASSETS));

/// Whether a tree-root-relative path is dropped from every tree.
pub fn excluded(path: &str) -> bool {
    EXCLUDED.is_match(path)
}

/// Whether a tree-root-relative path is dropped from a workspace package.
pub fn workspace_excluded(path: &str) -> bool {
    WORKSPACE_EXCLUDED.is_match(path)
}

/// Whether an image path is a page asset.
pub fn page_asset(path: &str) -> bool {
    PAGE_ASSET.is_match(path)
}

/// Package name of a module specifier (`@scope/pkg/sub` → `@scope/pkg`).
pub fn package_name_of(specifier: &str) -> String {
    let mut parts = specifier.split('/');
    let first = parts.next().unwrap_or(specifier);
    let second = parts.next().unwrap_or("");
    if first.starts_with('@') {
        format!("{first}/{second}")
    } else {
        first.to_owned()
    }
}

/// `collectModuleNames`: package names from entry rows, recursively through
/// `insert` and nested `config` row lists. `names` keeps insertion order.
pub fn collect_module_names(rows: &Value, names: &mut indexmap::IndexSet<String>) {
    let Some(rows) = rows.as_array() else { return };
    for row in rows {
        let Some(row) = row.as_object() else { continue };
        if let Some(Value::String(name)) = row.get("name") {
            if !name.starts_with('.') && (name.starts_with('@') || name.contains('/')) {
                names.insert(package_name_of(name));
            }
        }
        if let Some(config) = row.get("config") {
            collect_module_names(config, names);
        }
        if let Some(insert) = row.get("insert") {
            collect_module_names(insert, names);
        }
    }
}

/// `publishedFilter`: predicate for npm's `files` allowlist.
///
/// # Errors
/// A pattern this port cannot match as picomatch does (see [`super::glob`]).
pub fn published_filter(patterns: &[Value]) -> Result<impl Fn(&str) -> bool + use<>, String> {
    let strings: Vec<&str> = patterns.iter().filter_map(Value::as_str).collect();
    let normalize = |pattern: &str| -> String {
        pattern
            .strip_prefix("./")
            .unwrap_or(pattern)
            .trim_end_matches('/')
            .to_owned()
    };
    let widen = |pattern: String| [format!("{pattern}/**"), pattern];
    let positive: Vec<String> = strings
        .iter()
        .filter(|p| !p.starts_with('!'))
        .flat_map(|p| widen(normalize(p)))
        .collect();
    let negative: Vec<String> = strings
        .iter()
        .filter_map(|p| p.strip_prefix('!'))
        .flat_map(|p| widen(normalize(p)))
        .collect();
    let admits = GlobSet::try_new(&positive)?;
    let denies = GlobSet::try_new(&negative)?;
    Ok(move |path: &str| {
        path == "package.json" || (admits.is_match(path) && !denies.is_match(path))
    })
}

/// `TextDecoder().decode`: lossy UTF-8 with a leading BOM removed.
fn decode(bytes: &[u8]) -> String {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    String::from_utf8_lossy(bytes).into_owned()
}

static DANGLING_SOURCE_MAP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\n//# sourceMappingURL=[^\s\x{FEFF}]+[\s\x{FEFF}]*$").unwrap());

/// `nameForDebugger`: append the `sourceURL` comment after dropping a trailing
/// `sourceMappingURL` comment.
pub fn name_for_debugger(bytes: &[u8], name: &str) -> Vec<u8> {
    let source = decode(bytes);
    let source = DANGLING_SOURCE_MAP.replacen(&source, 1, "\n");
    format!("{source}\n//# sourceURL={name}").into_bytes()
}

/// `debuggerNamer`: maps an image key to a repository-relative debugger name.
/// `repo_dirs` holds package name → directory relative to the resolution root
/// with `/` separators.
pub fn debugger_name(repo_dirs: &HashMap<String, String>, key: &str) -> String {
    let Some(rest) = key.strip_prefix("node_modules/") else {
        return key.to_owned();
    };
    let segments: Vec<&str> = rest.split('/').collect();
    let package_name = if segments[0].starts_with('@') {
        segments[..segments.len().min(2)].join("/")
    } else {
        segments[0].to_owned()
    };
    match repo_dirs.get(&package_name) {
        None => key.to_owned(),
        Some(directory) => format!("{directory}{}", &rest[package_name.len().min(rest.len())..]),
    }
}

/// `isDeclarationOnlyExport`.
pub fn is_declaration_only_export(value: &Value) -> bool {
    match value {
        Value::Array(items) => !items.is_empty() && items.iter().all(is_declaration_only_export),
        Value::Object(conditions) => {
            !conditions.is_empty()
                && conditions.iter().all(|(condition, target)| {
                    condition == "types"
                        || condition.starts_with("types@")
                        || is_declaration_only_export(target)
                })
        }
        _ => false,
    }
}

static SCRIPT_FILE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\.[cm]?js$").unwrap());

/// `dropExecutables`: remove JavaScript entries that start with `#!`.
pub fn drop_executables(files: &mut ImageFiles) -> Vec<String> {
    let mut dropped = Vec::new();
    files.retain(|(name, bytes)| {
        let executable = SCRIPT_FILE.is_match(name) && decode(&bytes[..bytes.len().min(2)]) == "#!";
        if executable {
            dropped.push(name.clone());
        }
        !executable
    });
    dropped
}

const LITERAL: &str = r#"(?:"\./([^"'`]+)"|'\./([^"'`]+)'|`\./([^"'`]+)`)"#;
static RELATIVE_LITERAL: LazyLock<Regex> = LazyLock::new(|| Regex::new(LITERAL).unwrap());
static CHUNK_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    let ws = r"[\s\x{FEFF}]";
    Regex::new(&format!(
        r"(?-u:\b)require\.async\({ws}*{LITERAL}{ws}*(?:,{ws}*\{{{ws}*deps{ws}*:{ws}*\[([^\]]*)\]{ws}*\}}{ws}*)?\)"
    ))
    .unwrap()
});
/// `CLIENT_CHUNK_FILE` of dsh-client-modules.
static CLIENT_CHUNK_FILE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^client\.[A-Za-z0-9][A-Za-z0-9._-]*\.js$").unwrap());

fn literal_of(captures: &regex::Captures<'_>) -> String {
    (1..=3)
        .find_map(|group| captures.get(group))
        .map(|m| m.as_str().to_owned())
        .unwrap_or_default()
}

/// `clientEntriesOf`: image paths every package's `./client` export names.
pub fn client_entries_of(
    files: &ImageFiles,
    packages: &[String],
) -> Result<HashSet<String>, String> {
    fn collect(entries: &mut HashSet<String>, name: &str, target: &Value) {
        match target {
            Value::String(path) => {
                entries.insert(format!(
                    "node_modules/{name}/{}",
                    path.strip_prefix("./").unwrap_or(path)
                ));
            }
            Value::Object(map) => map.values().for_each(|v| collect(entries, name, v)),
            Value::Array(items) => items.iter().for_each(|v| collect(entries, name, v)),
            _ => {}
        }
    }
    let mut entries = HashSet::new();
    for name in packages {
        let key = format!("node_modules/{name}/package.json");
        let Some((_, bytes)) = files.iter().find(|(path, _)| *path == key) else {
            continue;
        };
        let manifest: Value =
            serde_json::from_str(&decode(bytes)).map_err(|error| error.to_string())?;
        if let Some(target) = manifest.get("exports").and_then(|e| e.get("./client")) {
            collect(&mut entries, name, target);
        }
    }
    Ok(entries)
}

/// `lazyChunksOf`: page chunks requested only through `require.async` or its
/// prefetch hints, in path order.
///
/// # Errors
/// When a page asset requests a chunk its package does not publish.
pub fn lazy_chunks_of(files: &ImageFiles, eager: &HashSet<String>) -> Result<Vec<String>, String> {
    let present: HashSet<&str> = files.iter().map(|(name, _)| name.as_str()).collect();
    let mut lazy = BTreeSet::new();
    for (name, bytes) in files {
        if !page_asset(name) {
            continue;
        }
        let directory = &name[..name.rfind('/').unwrap_or(0)];
        let text = decode(bytes);
        for request in CHUNK_REQUEST.captures_iter(&text) {
            let mut chunks = vec![literal_of(&request)];
            if let Some(hint) = request.get(4) {
                chunks.extend(
                    RELATIVE_LITERAL
                        .captures_iter(hint.as_str())
                        .map(|c| literal_of(&c)),
                );
            }
            for chunk in chunks {
                if !CLIENT_CHUNK_FILE.is_match(&chunk) {
                    continue;
                }
                let target = format!("{directory}/{chunk}");
                if !present.contains(target.as_str()) {
                    return Err(format!(
                        "vfs image: {name} requests chunk \"./{chunk}\", which the package does not publish"
                    ));
                }
                if !eager.contains(&target) {
                    lazy.insert(target);
                }
            }
        }
    }
    // JavaScript's default sort compares UTF-16 code units; image paths are
    // compared here by UTF-8 bytes, which agrees outside astral-vs-BMP-high pairs.
    Ok(lazy.into_iter().collect())
}

/// Overlay mount validation of `packVfsOverlay`: returns the normalized mount.
///
/// # Errors
/// When the mount leaves `home` or `workspace`.
pub fn overlay_mount(mount: &str) -> Result<String, String> {
    let normalized = mount.strip_prefix("./").unwrap_or(mount);
    let normalized = normalized.strip_suffix('/').unwrap_or(normalized);
    let first = normalized.split('/').next().unwrap_or("");
    if normalized.is_empty()
        || !IMAGE_OVERLAY_DIRECTORIES.contains(&first)
        || normalized
            .split('/')
            .any(|segment| segment.is_empty() || segment == "." || segment == "..")
    {
        return Err(format!(
            "vfs overlay: mount {} must stay under {}",
            serde_json::to_string(mount).unwrap_or_default(),
            IMAGE_OVERLAY_DIRECTORIES.join(" or ")
        ));
    }
    Ok(normalized.to_owned())
}

/// The segment rule `loadVfsOverlay` applies at mount time, enforced while
/// packing: callers supply entry names, so a traversal, empty segment or NUL
/// cannot be archived.
///
/// # Errors
/// The mount-time refusal message.
pub fn overlay_entry_name(name: &str) -> Result<(), String> {
    let segments: Vec<&str> = name.split('/').collect();
    if name.is_empty()
        || name.starts_with('/')
        || name.contains('\0')
        || segments
            .iter()
            .any(|segment| segment.is_empty() || *segment == "." || *segment == "..")
        || !IMAGE_OVERLAY_DIRECTORIES.contains(&segments[0])
    {
        return Err(format!(
            "webworker vfs: overlay entry must stay under {}, received \"{name}\"",
            IMAGE_OVERLAY_DIRECTORIES.join("/ or ")
        ));
    }
    Ok(())
}

/// `packVfsOverlay` over trees already read into memory: each tree is
/// `(mount, [(tree-relative path, bytes)])`. Later trees replace earlier
/// files at the same path (keeping the first position, as a JS record does).
/// Returns the uncompressed ustar archive and the files; the original then
/// gzips it with the OS byte set to 255 (not ported: no direct `flate2`).
///
/// # Errors
/// Mount refusals and tar name refusals.
pub fn pack_vfs_overlay_uncompressed(
    trees: &[(String, Vec<(String, Vec<u8>)>)],
) -> Result<(Vec<u8>, ImageFiles), String> {
    let mut files: indexmap::IndexMap<String, Vec<u8>> = indexmap::IndexMap::new();
    for (mount, entries) in trees {
        let mount = overlay_mount(mount)?;
        for (relative, bytes) in entries {
            // `relative(root, absolute).replaceAll('\\', '/')` before the segment check.
            let name = format!("{mount}/{}", relative.replace('\\', "/"));
            overlay_entry_name(&name)?;
            files.insert(name, bytes.clone());
        }
    }
    let files: ImageFiles = files.into_iter().collect();
    let ordered = crate::experimental::webworker_runtime::tar::js_record_order(
        files.iter().map(|(k, v)| (k.as_str(), v.as_slice())),
    );
    let archive = pack_tar(&ordered)?;
    Ok((archive, files))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const PREFIX: &str = "node_modules/@deepseek-ai/dsh-lazy-chunk-fixture/lib";

    fn files(entries: &[(&str, &str)]) -> ImageFiles {
        entries
            .iter()
            .map(|(name, body)| (format!("{PREFIX}/{name}"), body.as_bytes().to_vec()))
            .collect()
    }

    // tests/lazy-chunks.spec.ts: chunk selection part of 'moves every require.async chunk'.
    #[test]
    fn selects_require_async_chunks() {
        let image = files(&[
            (
                "client.browser.js",
                r#"module.exports = { load: () => require.async("./client.pdf.js") }"#,
            ),
            (
                "client.pdf.js",
                "module.exports = { worker: () => require.async('./client.pdf-worker.js'), minified: () => require.async(`./client.pdf-font.js`) }",
            ),
            ("client.pdf-worker.js", "module.exports = \"pdf worker\""),
            ("client.pdf-font.js", "module.exports = \"pdf font\""),
            (
                "client.orphan.js",
                "module.exports = \"nobody asks for me\"",
            ),
        ]);
        let eager = HashSet::from([format!("{PREFIX}/client.browser.js")]);
        assert_eq!(
            lazy_chunks_of(&image, &eager).unwrap(),
            [
                "client.pdf-font.js",
                "client.pdf-worker.js",
                "client.pdf.js"
            ]
            .map(|n| format!("{PREFIX}/{n}"))
        );
    }

    #[test]
    fn follows_prefetch_hints_and_refuses_missing_chunks() {
        let image = files(&[
            (
                "client.browser.js",
                "module.exports = {\n  view: () => require.async(`./client.view.js`,{deps:[`./client.shared.js`,'./client.deep.js']}),\n  spaced: () => require.async(\"./client.spaced.js\", { deps: [\"./client.deep.js\"] }),\n}",
            ),
            ("client.view.js", ""),
            ("client.spaced.js", ""),
            ("client.shared.js", ""),
            ("client.deep.js", ""),
        ]);
        assert_eq!(
            lazy_chunks_of(&image, &HashSet::new()).unwrap(),
            ["deep", "shared", "spaced", "view"].map(|n| format!("{PREFIX}/client.{n}.js"))
        );
        let hinted = files(&[
            (
                "client.browser.js",
                r#"module.exports = () => require.async("./client.view.js", { deps: ["./client.gone.js"] })"#,
            ),
            ("client.view.js", ""),
        ]);
        assert_eq!(
            lazy_chunks_of(&hinted, &HashSet::new()).unwrap_err(),
            format!(
                "vfs image: {PREFIX}/client.browser.js requests chunk \"./client.gone.js\", which the package does not publish"
            )
        );
    }

    #[test]
    fn keeps_client_export_targets_eager() {
        let mut image = files(&[
            ("client.browser.js", r#"require.async("./client.pdf.js")"#),
            ("client.pdf.js", r#"require.async("./client.browser.js")"#),
        ]);
        image.push((
            "node_modules/@deepseek-ai/dsh-lazy-chunk-fixture/package.json".into(),
            br#"{"exports":{".":"./lib/index.js","./client":"./lib/client.browser.js"}}"#.to_vec(),
        ));
        let eager =
            client_entries_of(&image, &["@deepseek-ai/dsh-lazy-chunk-fixture".into()]).unwrap();
        assert_eq!(
            lazy_chunks_of(&image, &eager).unwrap(),
            [format!("{PREFIX}/client.pdf.js")]
        );
    }

    // tests/exports.spec.ts face shapes.
    #[test]
    fn declaration_only_exports() {
        for face in [
            json!({"types": "./lib/index.d.ts"}),
            json!({"types@>=5.2": "./lib/index.d.ts"}),
            json!({"browser": {"types": "./lib/index.d.ts"}}),
            json!([{"types": "./lib/index.d.ts"}]),
        ] {
            assert!(is_declaration_only_export(&face), "{face}");
        }
        for face in [
            json!({"types": "./lib/index.d.ts", "default": "./lib/contract.js"}),
            json!([{"types": "./lib/index.d.ts"}, "./lib/contract.js"]),
            json!({}),
            json!([]),
        ] {
            assert!(!is_declaration_only_export(&face), "{face}");
        }
    }

    #[test]
    fn module_names_paths_and_mounts() {
        let mut names = indexmap::IndexSet::new();
        collect_module_names(
            &json!([{"name": "@s/a/sub"}, {"name": "cordis:group", "config": [{"name": "b/c"}]},
                {"name": "./local"}, {"name": "bare"}, {"insert": [{"name": "@s/d"}]}]),
            &mut names,
        );
        assert_eq!(names.into_iter().collect::<Vec<_>>(), ["@s/a", "b", "@s/d"]);
        assert_eq!(
            profile_patch_path("web"),
            "home/profiles/web/cordis.patch.yml"
        );
        assert_eq!(overlay_mount("./home/sessions/").unwrap(), "home/sessions");
        assert_eq!(
            overlay_mount("config").unwrap_err(),
            "vfs overlay: mount \"config\" must stay under home or workspace"
        );
        assert!(overlay_mount("home/../config").is_err());
        for relative in [
            "../config/x",
            "a/../../config",
            "a//b",
            "./a",
            "a\0b",
            "",
            "..\\..\\config\\x",
            "a\\..\\..\\config",
        ] {
            let trees = vec![(
                "home".to_owned(),
                vec![(relative.to_owned(), b"x".to_vec())],
            )];
            assert!(
                pack_vfs_overlay_uncompressed(&trees).is_err(),
                "{relative:?}"
            );
        }
        assert_eq!(
            overlay_entry_name("home/../config/a").unwrap_err(),
            "webworker vfs: overlay entry must stay under home/ or workspace, received \"home/../config/a\""
        );
        let trees = vec![(
            "home".to_owned(),
            vec![("sessions\\a.json".to_owned(), b"x".to_vec())],
        )];
        let (_, packed) = pack_vfs_overlay_uncompressed(&trees).unwrap();
        assert!(packed
            .iter()
            .any(|(name, _)| name == "home/sessions/a.json"));
        let published = published_filter(&[json!("lib"), json!("!lib/types"), json!(3)]).unwrap();
        assert!(published_filter(&[json!("lib/@(a|b)")]).unwrap()("lib/a"));
        assert!(published_filter(&[json!("lib/@(a|+(b))")]).is_err());
        assert!(published_filter(&[json!("lib/{1..3}.js")]).unwrap()(
            "lib/2.js"
        ));
        assert!(published_filter(&[json!("lib/{a,b}.js"), json!("lib/\\@(x)")]).is_ok());
        // Codex b4: `!(a|b).js` is an exclusion of the bare group `(a|b).js`, as in picomatch.
        let grouped = published_filter(&[json!("*.js"), json!("!(a|b).js")]).unwrap();
        assert!(!grouped("a.js") && !grouped("b.js") && grouped("c.js"));
        assert!(
            published("package.json") && published("lib/a.js") && !published("lib/types/a.d.ts")
        );
        let mut image: ImageFiles = vec![
            ("a/bin.js".into(), b"#!/usr/bin/env node".to_vec()),
            ("a/x.js".into(), b"x".to_vec()),
        ];
        assert_eq!(drop_executables(&mut image), ["a/bin.js"]);
        assert_eq!(image.len(), 1);
        assert_eq!(
            String::from_utf8(name_for_debugger(
                b"\xEF\xBB\xBFa\n//# sourceMappingURL=a.js.map\n",
                "x/a.js"
            ))
            .unwrap(),
            "a\n\n//# sourceURL=x/a.js"
        );
        let dirs = HashMap::from([("@s/a".to_owned(), "packages/a".to_owned())]);
        assert_eq!(
            debugger_name(&dirs, "node_modules/@s/a/lib/i.js"),
            "packages/a/lib/i.js"
        );
        assert_eq!(
            debugger_name(&dirs, "node_modules/z/lib/i.js"),
            "node_modules/z/lib/i.js"
        );
    }
}
