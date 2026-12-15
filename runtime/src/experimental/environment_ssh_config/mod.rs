//! Port of `@deepseek-ai/dsh-environment-ssh-config` (`packages/experimental/environment-ssh-config`): one SSH
//! environment per concrete `Host` alias of an OpenSSH configuration file. Ported: the `ssh-config` 5.3.0 parser
//! subset discovery reads ([`parse_ssh_config`], with its error messages), alias discovery through `Include` (glob,
//! Include cycles, `Host *`-only includes, the directories to watch) in [`discover_hosts`], the plugin
//! configuration checks, alias selection, the per-alias child configuration and the reconcile plan. Not ported:
//! the directory watcher (`watch.ts`, `fs.watch` with debounce), which needs the host's file watching; the host
//! re-runs [`discover_hosts`] when a returned directory changes.

use crate::experimental::environment_ssh;
use serde_json::{json, Map, Value};
use std::collections::BTreeSet;
use std::io;
use std::path::{Path, PathBuf};

/// Host seam: `fs.watch(directory, { persistent: false }, listener)` as `watch.ts` uses it. `event` receives the
/// changed entry's name (`None` when the platform gives none); `error` receives a watcher failure, after which the
/// host closes the watcher. Dropping the returned handle closes it. The debounce (`debounceMs`), the stale-watcher
/// keying (`dev:ino:birthtimeMs:path`) and the rediscovery with [`discover_hosts`] and [`reconcile_plan`] are the
/// plugin's, not the seam's.
pub trait DirectoryWatcher: Send + Sync {
    fn watch(
        &self,
        directory: &Path,
        event: Box<dyn Fn(Option<&str>) + Send + Sync>,
        error: Box<dyn Fn(String) + Send + Sync>,
    ) -> Result<Box<dyn Send>, String>;
}

pub const NAME: &str = "environment-ssh-config";
pub const INJECT: [&str; 1] = ["environments"];

/// One directive of a parsed configuration; `Host` and `Match` own the lines that follow them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Directive {
    pub param: String,
    /// The value words (`line.value` as a string, or the `val` of each multi-value entry).
    pub words: Vec<String>,
    /// Lines of a `Host`/`Match` section.
    pub config: Option<Vec<Directive>>,
}

const MULTI: [&str; 10] = [
    "globalknownhostsfile",
    "host",
    "ipqos",
    "sendenv",
    "userknownhostsfile",
    "proxycommand",
    "knownhostscommand",
    "match",
    "canonicaldomains",
    "include",
];

fn js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{0B}' | '\u{0C}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// `SSHConfig.parse` of ssh-config 5.3.0, keeping directives only (comments and blank lines dropped).
pub fn parse_ssh_config(text: &str) -> Result<Vec<Directive>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut i = 0;
    let at = |i: usize| chars.get(i).copied();
    let line_break = |c: Option<char>| matches!(c, Some('\r' | '\n'));
    let mut top: Vec<Directive> = Vec::new();
    let mut in_section = false;
    while at(i).is_some() {
        while at(i).is_some_and(js_space) {
            i += 1;
        }
        if at(i) == Some('#') {
            while at(i).is_some() && !line_break(at(i)) {
                i += 1;
            }
        } else {
            let start = i;
            while at(i).is_some_and(|c| !matches!(c, ' ' | '\t' | '=')) {
                i += 1;
            }
            let param: String = chars[start..i].iter().collect();
            while at(i).is_some_and(js_space) {
                i += 1;
            }
            if at(i) == Some('=') {
                i += 1;
            }
            while at(i).is_some_and(js_space) {
                i += 1;
            }
            let lower = param.to_lowercase();
            let words = if MULTI.contains(&lower.as_str()) {
                // `values()`
                let mut results: Vec<String> = Vec::new();
                let mut val = String::new();
                let (mut quoted, mut escaped) = (false, false);
                while at(i).is_some() && !line_break(at(i)) {
                    let c = at(i).unwrap_or_default();
                    if escaped {
                        if c != '"' {
                            val.push('\\');
                        }
                        val.push(c);
                        escaped = false;
                    } else if c == '"' {
                        quoted = !quoted;
                    } else if c == '\\' {
                        escaped = true;
                    } else if quoted {
                        val.push(c);
                    } else if matches!(c, ' ' | '\t' | '=') {
                        if !val.is_empty() {
                            results.push(std::mem::take(&mut val));
                        }
                    } else if c == '#' && !results.is_empty() {
                        break;
                    } else {
                        val.push(c);
                    }
                    i += 1;
                }
                if quoted || escaped {
                    let mut all = results.clone();
                    all.push(val);
                    return Err(format!("Unexpected line break at {}", all.join(" ")));
                }
                if !val.is_empty() {
                    results.push(val);
                }
                if results.is_empty() && !param.is_empty() {
                    return Err("Cannot read properties of undefined (reading 'val')".into());
                }
                results
            } else {
                // `value()`
                let mut val = String::new();
                let (mut quoted, mut escaped) = (false, false);
                while at(i).is_some() && !line_break(at(i)) {
                    let c = at(i).unwrap_or_default();
                    if escaped {
                        if c != '"' {
                            val.push('\\');
                        }
                        val.push(c);
                        escaped = false;
                    } else if c == '"' && (val.is_empty() || quoted) {
                        quoted = !quoted;
                    } else if c == '\\' {
                        escaped = true;
                    } else if c == '#' && !quoted {
                        break;
                    } else {
                        val.push(c);
                    }
                    i += 1;
                }
                if quoted || escaped {
                    return Err(format!("Unexpected line break at {val}"));
                }
                let units: Vec<u16> = val.encode_utf16().collect();
                vec![String::from_utf16_lossy(crate::js_text::trim(&units))]
            };
            while line_break(at(i)) {
                i += 1;
            }
            if lower == "match" {
                let mut k = 0;
                while k < words.len() {
                    match words[k].to_lowercase().as_str() {
                        "all" | "canonical" | "final" => k += 1,
                        _ => {
                            if k + 1 >= words.len() {
                                return Err(format!(
                                    "Missing value for match criteria {}",
                                    words[k]
                                ));
                            }
                            k += 2;
                        }
                    }
                }
            }
            if param.is_empty() {
                continue;
            }
            let section = lower == "host" || lower == "match";
            let directive = Directive {
                param,
                words,
                config: section.then(Vec::new),
            };
            if section {
                top.push(directive);
                in_section = true;
            } else if in_section {
                if let Some(Directive {
                    config: Some(lines),
                    ..
                }) = top.last_mut()
                {
                    lines.push(directive);
                }
            } else {
                top.push(directive);
            }
            continue;
        }
        while line_break(at(i)) {
            i += 1;
        }
    }
    Ok(top)
}

/// A Node-style errno message: `<CODE>: <description>, <syscall> '<path>'`.
pub fn node_error(error: &io::Error, syscall: &str, path: &Path) -> String {
    let (code, description) = match error.raw_os_error() {
        Some(libc_code) if libc_code == enoent() => ("ENOENT", "no such file or directory"),
        Some(c) if c == enotdir() => ("ENOTDIR", "not a directory"),
        Some(c) if c == eloop() => ("ELOOP", "too many symbolic links encountered"),
        Some(c) if c == eacces() => ("EACCES", "permission denied"),
        _ if error.kind() == io::ErrorKind::NotFound => ("ENOENT", "no such file or directory"),
        _ => return format!("{error}, {syscall} '{}'", path.display()),
    };
    format!("{code}: {description}, {syscall} '{}'", path.display())
}

#[cfg(unix)]
fn enoent() -> i32 {
    libc::ENOENT
}
#[cfg(unix)]
fn enotdir() -> i32 {
    libc::ENOTDIR
}
#[cfg(unix)]
fn eloop() -> i32 {
    libc::ELOOP
}
#[cfg(unix)]
fn eacces() -> i32 {
    libc::EACCES
}
#[cfg(windows)]
fn enoent() -> i32 {
    2
}
#[cfg(windows)]
fn enotdir() -> i32 {
    267
}
#[cfg(windows)]
fn eloop() -> i32 {
    1921
}
#[cfg(windows)]
fn eacces() -> i32 {
    5
}

fn missing(error: &io::Error) -> bool {
    matches!(error.raw_os_error(), Some(c) if c == enoent() || c == enotdir())
        || error.kind() == io::ErrorKind::NotFound
}

/// `existingDirectory`: the nearest existing directory at or above `path`; other errors than a missing entry fail.
pub fn existing_directory(path: &Path) -> Result<PathBuf, String> {
    let mut current = path.to_path_buf();
    loop {
        match std::fs::metadata(&current) {
            Ok(meta) if meta.is_dir() => return Ok(current),
            Ok(_) => {}
            Err(error) if missing(&error) => {}
            Err(error) => return Err(node_error(&error, "stat", &current)),
        }
        match current.parent() {
            Some(parent) => current = parent.to_path_buf(),
            None => return Ok(current),
        }
    }
}

fn has_magic(text: &str) -> bool {
    text.contains(['*', '?', '[', '{'])
}

/// Match one path segment against a glob segment (`*`, `?`, `[…]`, `{a,b}`); leading dots need a literal dot.
pub fn glob_segment(pattern: &str, name: &str) -> bool {
    if let Some(open) = pattern.find('{') {
        if let Some(close) = pattern[open..].find('}').map(|c| c + open) {
            let (head, body, tail) = (
                &pattern[..open],
                &pattern[open + 1..close],
                &pattern[close + 1..],
            );
            return body
                .split(',')
                .any(|alt| glob_segment(&format!("{head}{alt}{tail}"), name));
        }
    }
    if name.starts_with('.') && !pattern.starts_with('.') {
        return false;
    }
    fn matches(p: &[char], n: &[char]) -> bool {
        match p.first() {
            None => n.is_empty(),
            Some('*') => (0..=n.len()).any(|k| matches(&p[1..], &n[k..])),
            Some('?') => !n.is_empty() && matches(&p[1..], &n[1..]),
            Some('[') => {
                let Some(end) = p.iter().skip(2).position(|c| *c == ']').map(|e| e + 2) else {
                    return n.first() == Some(&'[') && matches(&p[1..], &n[1..]);
                };
                let Some(c) = n.first() else { return false };
                let (negate, set) = match p[1] {
                    '!' | '^' => (true, &p[2..end]),
                    _ => (false, &p[1..end]),
                };
                let mut hit = false;
                let mut k = 0;
                while k < set.len() {
                    if k + 2 < set.len() && set[k + 1] == '-' {
                        hit |= set[k] <= *c && *c <= set[k + 2];
                        k += 3;
                    } else {
                        hit |= set[k] == *c;
                        k += 1;
                    }
                }
                hit != negate && matches(&p[end + 1..], &n[1..])
            }
            Some(c) => n.first() == Some(c) && matches(&p[1..], &n[1..]),
        }
    }
    let p: Vec<char> = pattern.chars().collect();
    let n: Vec<char> = name.chars().collect();
    matches(&p, &n)
}

/// `fs.glob(pattern)` for an absolute pattern without `**`: the existing paths it matches. `dirs_only` keeps
/// directories (`withFileTypes` + `isDirectory()`).
pub fn glob(pattern: &str, dirs_only: bool) -> Vec<PathBuf> {
    let path = Path::new(pattern);
    let mut current: Vec<PathBuf> = Vec::new();
    let mut components = path.components();
    let Some(first) = components.next() else {
        return Vec::new();
    };
    current.push(PathBuf::from(first.as_os_str()));
    if let std::path::Component::Prefix(_) = first {
        if let Some(root) = components.next() {
            current[0].push(root.as_os_str());
        }
    }
    let rest: Vec<String> = components
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let mut after_globstar = false;
    for (index, segment) in rest.iter().enumerate() {
        let mut next = Vec::new();
        // The entry matched right after `**` comes from its directory walk, which does not descend through links:
        // a link there can only be the last segment (`**/link` matches, `**/link/file` does not).
        let link_stops = after_globstar && index + 1 < rest.len();
        after_globstar = segment == "**";
        let is_link =
            |p: &Path| std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink());
        if segment == "**" {
            // `**`: the base and every entry below it whose name does not start with a dot, without entering
            // linked directories, as `fs.glob` does.
            // When more segments follow, only real directories continue the walk.
            let last = index + 1 == rest.len();
            fn below(base: &Path, all: bool, out: &mut Vec<PathBuf>) {
                let Ok(entries) = std::fs::read_dir(base) else {
                    return;
                };
                let mut entries: Vec<(String, bool)> = entries
                    .filter_map(|e| e.ok())
                    .map(|e| {
                        (
                            e.file_name().to_string_lossy().into_owned(),
                            e.file_type().is_ok_and(|t| t.is_dir()),
                        )
                    })
                    .filter(|(name, _)| !name.starts_with('.'))
                    .collect();
                entries.sort();
                for (name, is_dir) in entries {
                    let path = base.join(name);
                    if all || is_dir {
                        out.push(path.clone());
                    }
                    if is_dir {
                        below(&path, all, out);
                    }
                }
            }
            for base in &current {
                if !next.contains(base) {
                    next.push(base.clone());
                }
                let mut found = Vec::new();
                below(base, last, &mut found);
                for path in found {
                    if !next.contains(&path) {
                        next.push(path);
                    }
                }
            }
            current = next;
            continue;
        }
        for base in &current {
            if !has_magic(segment) {
                let candidate = base.join(segment);
                if std::fs::symlink_metadata(&candidate).is_ok()
                    && !(link_stops && is_link(&candidate))
                    && !next.contains(&candidate)
                {
                    next.push(candidate);
                }
                continue;
            }
            let Ok(entries) = std::fs::read_dir(base) else {
                continue;
            };
            let mut names: Vec<String> = entries
                .filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|name| glob_segment(segment, name))
                .collect();
            names.sort();
            for path in names.into_iter().map(|n| base.join(n)) {
                if !next.contains(&path) && !(link_stops && is_link(&path)) {
                    next.push(path);
                }
            }
        }
        current = next;
    }
    if dirs_only {
        // `entry.isDirectory()` of the `withFileTypes` Dirent: the entry's own type, so a link to a directory is not
        // a directory.
        current.retain(|p| std::fs::symlink_metadata(p).is_ok_and(|m| m.is_dir()));
    }
    current
}

fn add_pattern_directories(
    pattern: &Path,
    directories: &mut BTreeSet<PathBuf>,
) -> Result<(), String> {
    let Some(parent) = pattern.parent() else {
        return Ok(());
    };
    let text = parent.to_string_lossy();
    if !text.contains(['*', '?', '[', '{']) {
        directories.insert(existing_directory(parent)?);
        return Ok(());
    }
    for directory in glob(&text, true) {
        directories.insert(directory);
    }
    add_pattern_directories(parent, directories)
}

fn sort_utf16(items: &mut [PathBuf]) {
    items.sort_by(|a, b| {
        let a: Vec<u16> = a.to_string_lossy().encode_utf16().collect();
        let b: Vec<u16> = b.to_string_lossy().encode_utf16().collect();
        a.cmp(&b)
    });
}

/// `fs.promises.realpath`: the resolved path, spelled as Node spells it (libuv drops the `\\?\` prefix Windows
/// returns for a final path, and turns `\\?\UNC\` into `\\`).
fn node_realpath(path: &Path) -> io::Result<PathBuf> {
    let canonical = std::fs::canonicalize(path)?;
    #[cfg(windows)]
    if let Some(text) = canonical.to_str() {
        return Ok(PathBuf::from(
            crate::plugins::permissions::sandbox::node_realpath_spelling(text),
        ));
    }
    Ok(canonical)
}

/// `discoverHosts`: the concrete aliases of `file` and its includes in declaration order; `directories` collects
/// what to watch, also when discovery fails. `home` is the user's home directory.
pub fn discover_hosts(
    file: &Path,
    optional: bool,
    home: &Path,
    directories: &mut BTreeSet<PathBuf>,
) -> Result<Vec<String>, String> {
    struct Walk<'a> {
        home: &'a Path,
        aliases: Vec<String>,
        visited: BTreeSet<PathBuf>,
        active: BTreeSet<PathBuf>,
    }
    fn visit(
        walk: &mut Walk<'_>,
        path: &Path,
        directories: &mut BTreeSet<PathBuf>,
    ) -> Result<(), String> {
        directories.insert(existing_directory(path.parent().unwrap_or(path))?);
        let canonical = node_realpath(path).map_err(|e| node_error(&e, "realpath", path))?;
        directories.insert(canonical.parent().unwrap_or(&canonical).to_path_buf());
        if walk.active.contains(&canonical) {
            return Err(format!(
                "SSH configuration Include cycle: {}",
                canonical.display()
            ));
        }
        if walk.visited.contains(&canonical) {
            return Ok(());
        }
        walk.active.insert(canonical.clone());
        let text =
            std::fs::read_to_string(&canonical).map_err(|e| node_error(&e, "open", &canonical))?;
        let config = parse_ssh_config(&text).map_err(|e| {
            format!(
                "Cannot parse SSH configuration {}: {e}",
                canonical.display()
            )
        })?;
        lines(walk, &config, true, directories)?;
        walk.active.remove(&canonical);
        walk.visited.insert(canonical);
        Ok(())
    }
    fn lines(
        walk: &mut Walk<'_>,
        config: &[Directive],
        include_all_hosts: bool,
        directories: &mut BTreeSet<PathBuf>,
    ) -> Result<(), String> {
        for line in config {
            let directive = line.param.to_lowercase();
            if directive == "host" {
                for host in &line.words {
                    if !host.is_empty()
                        && !host.contains(['!', '*', '?', '[', ']'])
                        && !walk.aliases.contains(host)
                    {
                        walk.aliases.push(host.clone());
                    }
                }
            }
            if directive == "include" && include_all_hosts {
                for word in &line.words {
                    let expanded =
                        environment_ssh::expand_home_path(word, &walk.home.to_string_lossy());
                    let pattern = if crate::experimental::environment_local::is_absolute(&expanded)
                    {
                        PathBuf::from(expanded)
                    } else {
                        walk.home.join(".ssh").join(expanded)
                    };
                    add_pattern_directories(&pattern, directories)?;
                    let mut matches = glob(&pattern.to_string_lossy(), false);
                    sort_utf16(&mut matches);
                    for included in matches {
                        visit(walk, &included, directories)?;
                    }
                }
            }
            // Conditional Includes may define aliases that do not activate their containing block.
            if let Some(children) = &line.config {
                let all = directive == "host" && line.words.len() == 1 && line.words[0] == "*";
                lines(walk, children, all, directories)?;
            }
        }
        Ok(())
    }
    if optional {
        match std::fs::symlink_metadata(file) {
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                directories.insert(existing_directory(file.parent().unwrap_or(file))?);
                return Ok(Vec::new());
            }
            Err(error) => return Err(node_error(&error, "lstat", file)),
        }
    }
    let mut walk = Walk {
        home,
        aliases: Vec::new(),
        visited: BTreeSet::new(),
        active: BTreeSet::new(),
    };
    visit(&mut walk, file, directories)?;
    Ok(walk.aliases)
}

/// Validated plugin configuration.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    pub file: String,
    pub handle_prefix: String,
    pub hosts: Vec<String>,
    pub debounce_ms: u64,
    /// The shared SSH settings, validated by the SSH provider's configuration.
    pub ssh: Map<String, Value>,
}

const IDENTITY: [&str; 4] = ["host", "handle", "displayName", "configFile"];
const SHARED: [&str; 8] = [
    "daemonPath",
    "node",
    "hostKeys",
    "knownHostsFile",
    "ssh",
    "sshKeygen",
    "killGraceMs",
    "maxOutputBytes",
];

impl Config {
    /// Defaults, `configSchema` and the identity/unknown-field checks of `apply`, then the shared SSH settings are
    /// validated as the SSH provider would.
    pub fn parse(value: &Value, home: &str) -> Result<Config, String> {
        use crate::experimental::environment::zod;
        let object = value.as_object().cloned().unwrap_or_default();
        // Schemastery (`Config`): types and defaults.
        let hosts_value = match object.get("hosts") {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(items)) => items.clone(),
            Some(other) => {
                return Err(format!(
                    "$.hosts expected array but got {}",
                    schemastery_text(other)
                ));
            }
        };
        for (index, item) in hosts_value.iter().enumerate() {
            if !matches!(item, Value::String(_) | Value::Null) {
                return Err(format!(
                    "$.hosts[{index}] expected string but got {}",
                    schemastery_text(item)
                ));
            }
        }
        let file = match object.get("file") {
            None | Some(Value::Null) => format!("{home}/.ssh/config"),
            Some(Value::String(f)) => f.clone(),
            Some(other) => {
                return Err(format!(
                    "$.file expected string but got {}",
                    schemastery_text(other)
                ))
            }
        };
        let handle_prefix = match object.get("handlePrefix") {
            None | Some(Value::Null) => "ssh-".to_string(),
            Some(Value::String(p)) => p.clone(),
            Some(other) => {
                return Err(format!(
                    "$.handlePrefix expected string but got {}",
                    schemastery_text(other)
                ));
            }
        };
        // `configSchema` (zod): non-empty strings; every host must be a non-empty string.
        let mut issues = Vec::new();
        if file.is_empty() {
            issues.push(zod::too_small(&["file"], 1.0, true, "string"));
        }
        if handle_prefix.is_empty() {
            issues.push(zod::too_small(&["handlePrefix"], 1.0, true, "string"));
        }
        let mut hosts = Vec::new();
        for (index, item) in hosts_value.iter().enumerate() {
            let mut issue = match item {
                Value::String(h) if !h.is_empty() => {
                    hosts.push(h.clone());
                    continue;
                }
                Value::String(_) => zod::too_small(&["hosts"], 1.0, true, "string"),
                other => zod::invalid_type(&["hosts"], "string", zod::received(Some(other))),
            };
            issue["path"] = json!(["hosts", index]);
            issues.push(issue);
        }
        if !issues.is_empty() {
            return Err(zod::message(&issues));
        }
        let file = resolve_file(&file, home);
        let debounce = object
            .get("debounceMs")
            .and_then(Value::as_f64)
            .unwrap_or(100.0);
        if debounce < 0.0 || debounce.fract() != 0.0 || debounce > 2_147_483_647.0 {
            return Err(format!(
                "$.debounceMs expected a natural number <= 2147483647 but got {}",
                crate::scalar_ops::number_text(debounce)
            ));
        }
        let ssh = object
            .get("ssh")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default();
        for field in IDENTITY {
            if ssh.contains_key(field) {
                return Err(format!(
                    "ssh.{field} is supplied by the SSH configuration provider"
                ));
            }
        }
        for field in ssh.keys() {
            if !SHARED.contains(&field.as_str()) {
                return Err(format!("Unknown SSH configuration field: {field}"));
            }
        }
        let mut probe = ssh.clone();
        probe.insert("host".into(), json!("configuration-validation"));
        environment_ssh::Config::parse(&Value::Object(probe))?;
        Ok(Config {
            file,
            handle_prefix,
            hosts,
            debounce_ms: debounce as u64,
            ssh,
        })
    }

    /// Whether the resolved file is the default `~/.ssh/config`, which may be absent.
    pub fn optional(&self, home: &str) -> bool {
        Path::new(&self.file) == Path::new(home).join(".ssh").join("config")
    }

    /// The aliases to contribute: all, or the allowlisted ones in allowlist order.
    pub fn select(&self, aliases: &[String]) -> Vec<String> {
        if self.hosts.is_empty() {
            aliases.to_vec()
        } else {
            self.hosts
                .iter()
                .filter(|h| aliases.contains(h))
                .cloned()
                .collect()
        }
    }

    /// The first discovery requires every allowlisted alias.
    pub fn check_declared(&self, aliases: &[String], file: &str) -> Result<(), String> {
        match self.hosts.iter().find(|h| !aliases.contains(h)) {
            Some(requested) => Err(format!(
                "SSH Host alias \"{requested}\" is not declared in {file}"
            )),
            None => Ok(()),
        }
    }

    /// The SSH provider configuration of one alias's child environment.
    pub fn child_config(&self, host: &str, file: &str) -> Value {
        let mut config = self.ssh.clone();
        config.insert("host".into(), json!(host));
        config.insert(
            "handle".into(),
            json!(format!("{}{host}", self.handle_prefix)),
        );
        config.insert("displayName".into(), json!(host));
        config.insert("configFile".into(), json!(file));
        Value::Object(config)
    }
}

/// How schemastery prints a rejected value (`String(value)`).
fn schemastery_text(value: &Value) -> String {
    match value {
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(|v| {
                if v.is_null() {
                    String::new()
                } else {
                    schemastery_text(v)
                }
            })
            .collect::<Vec<_>>()
            .join(","),
        Value::Object(_) => "[object Object]".into(),
        other => other.to_string(),
    }
}

/// `resolve(expandHomePath(file))`: `~` expanded, then made absolute against the working directory and normalized.
pub fn resolve_file(file: &str, home: &str) -> String {
    use std::path::Component;
    let expanded = environment_ssh::expand_home_path(file, home);
    let joined = std::env::current_dir().unwrap_or_default().join(&expanded);
    let mut out = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            Component::CurDir => {}
            other => out.push(other.as_os_str()),
        }
    }
    out.to_string_lossy().into_owned()
}

/// What `reconcile` does for one discovery.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReconcilePlan {
    /// Children to dispose, with the warning logged for an allowlisted alias that disappeared.
    pub remove: Vec<(String, Option<String>)>,
    /// Aliases to add as children, with their handles.
    pub add: Vec<(String, String)>,
}

/// `reconcile(selected)`: remove children no longer selected; add selected aliases that have no child and whose
/// handle no other provider holds.
pub fn reconcile_plan(
    config: &Config,
    file: &str,
    children: &[String],
    selected: &[String],
    registered: &[String],
) -> ReconcilePlan {
    let mut plan = ReconcilePlan::default();
    for host in children {
        if selected.contains(host) {
            continue;
        }
        let warning = config.hosts.contains(host).then(|| {
            format!("SSH Host alias \"{host}\" is no longer declared in {file}; its environment is removed")
        });
        plan.remove.push((host.clone(), warning));
    }
    for host in selected {
        let handle = format!("{}{host}", config.handle_prefix);
        if children.contains(host) || registered.contains(&handle) {
            continue;
        }
        plan.add.push((host.clone(), handle));
    }
    plan
}

#[cfg(test)]
mod tests;
