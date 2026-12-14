//! Port of `@deepseek-ai/dsh-environment-ssh` (`packages/experimental/environment-ssh`): one SSH execution
//! environment. Ported: the configuration checks and defaults, the OpenSSH argument lists, quoting and remote
//! command, destination resolution from `ssh -G`, host-key trust (known-host lookup, key fetch and fingerprinting,
//! pinned keys, confirmation, recording), the daemon bundle banner, and the two-phase daemon bootstrap with its
//! remote installer script (kept byte for byte in `remote-bootstrap.js`). Every OpenSSH and Node invocation goes
//! through the caller's [`CommandRunner`], which the host backs with its subprocess service; registering the
//! transport and spawning the long-lived `ssh` connection stay with the host ([`connect_argv`] is its argv).

use crate::experimental::environment::zod;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

/// Plugin name and injected services.
pub const NAME: &str = "environment-ssh";
pub const INJECT: [&str; 2] = ["environments", "subprocess"];

/// The installer script the bootstrap runs on the destination (`remoteScript` of `src/bootstrap.ts`).
pub const REMOTE_SCRIPT: &str = include_str!("remote-bootstrap.js");
/// The first line of a daemon bundle starts with this and carries its metadata JSON.
pub const METADATA_PREFIX: &str = "// dsh-environment-daemon ";

/// `SshEnvironmentErrorCode` plus the untrusted-host-key code.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SshError {
    pub code: &'static str,
    pub message: String,
}

impl SshError {
    fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }
    /// A plain `Error` (no code), such as a failed `ssh -G`.
    fn plain(message: impl Into<String>) -> Self {
        Self::new("", message)
    }
}

impl std::fmt::Display for SshError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

pub const BOOTSTRAP_ERROR_CODES: [&str; 5] = [
    "ENVIRONMENT_SSH_NODE_NOT_FOUND",
    "ENVIRONMENT_SSH_DEPENDENCY_MISSING",
    "ENVIRONMENT_SSH_NODE_UNSUPPORTED",
    "ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE",
    "ENVIRONMENT_SSH_BOOTSTRAP_FAILED",
];

/// Validated configuration with the schemastery defaults applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub handle: Option<String>,
    pub display_name: Option<String>,
    pub config_file: Option<String>,
    pub host: String,
    pub daemon_path: Option<String>,
    pub node: String,
    pub host_keys: Vec<String>,
    pub known_hosts_file: Option<String>,
    pub ssh: Vec<String>,
    pub ssh_keygen: Vec<String>,
    pub kill_grace_ms: u64,
    pub max_output_bytes: u64,
}

const FIELDS: [&str; 12] = [
    "handle",
    "displayName",
    "configFile",
    "host",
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
    /// Apply defaults and run the zod checks of `configSchema` (the error is zod's issue list).
    pub fn parse(value: &Value) -> Result<Config, String> {
        let mut object = value.as_object().cloned().unwrap_or_default();
        for (key, default) in [
            ("node", json!("node")),
            ("hostKeys", json!([])),
            ("ssh", json!(["ssh"])),
            ("sshKeygen", json!(["ssh-keygen"])),
            ("killGraceMs", json!(2000)),
            ("maxOutputBytes", json!(64 * 1024)),
        ] {
            if object.get(key).is_none_or(Value::is_null) {
                object.insert(key.into(), default);
            }
        }
        object.retain(|_, v| !v.is_null());
        let mut issues = Vec::new();
        let string = |issues: &mut Vec<zod::Issue>, key: &str, required: bool| -> Option<String> {
            match object.get(key) {
                None if !required => None,
                Some(Value::String(s)) if !s.is_empty() => Some(s.clone()),
                Some(Value::String(_)) => {
                    issues.push(zod::too_small(&[key], 1.0, true, "string"));
                    None
                }
                other => {
                    issues.push(zod::invalid_type(&[key], "string", zod::received(other)));
                    None
                }
            }
        };
        let handle = string(&mut issues, "handle", false);
        let display_name = string(&mut issues, "displayName", false);
        let config_file = string(&mut issues, "configFile", false);
        let host = string(&mut issues, "host", true);
        if host.as_deref().is_some_and(|h| h.starts_with('-')) {
            issues.push(zod::custom(&["host"], "host must not start with a dash"));
        }
        let daemon_path = match object.get("daemonPath") {
            None => None,
            Some(Value::String(s)) => {
                if !s.starts_with('/') {
                    issues.push(json!({ "origin": "string", "code": "invalid_format", "format": "starts_with", "prefix": "/", "path": ["daemonPath"], "message": "daemonPath must be an absolute path on the destination" }));
                }
                Some(s.clone())
            }
            other => {
                issues.push(zod::invalid_type(
                    &["daemonPath"],
                    "string",
                    zod::received(other),
                ));
                None
            }
        };
        let node = string(&mut issues, "node", true);
        let mut host_keys = Vec::new();
        match object.get("hostKeys") {
            Some(Value::Array(items)) => {
                for (i, item) in items.iter().enumerate() {
                    match item.as_str() {
                        Some(s) if s.starts_with("SHA256:") => host_keys.push(s.to_string()),
                        Some(_) => issues.push(json!({ "origin": "string", "code": "invalid_format", "format": "starts_with", "prefix": "SHA256:", "path": ["hostKeys", i], "message": "Invalid string: must start with \"SHA256:\"" })),
                        None => {
                            let mut issue = zod::invalid_type(&["hostKeys"], "string", zod::received(Some(item)));
                            issue["path"] = json!(["hostKeys", i]);
                            issues.push(issue);
                        }
                    }
                }
            }
            other => issues.push(zod::invalid_type(
                &["hostKeys"],
                "array",
                zod::received(other),
            )),
        }
        let known_hosts_file = match object.get("knownHostsFile") {
            None => None,
            Some(Value::String(s)) => {
                if !crate::experimental::environment_local::is_absolute(s) {
                    issues.push(zod::custom(
                        &["knownHostsFile"],
                        "knownHostsFile must be an absolute path",
                    ));
                }
                Some(s.clone())
            }
            other => {
                issues.push(zod::invalid_type(
                    &["knownHostsFile"],
                    "string",
                    zod::received(other),
                ));
                None
            }
        };
        let mut argv = |key: &str| -> Vec<String> {
            let Some(Value::Array(items)) = object.get(key) else {
                issues.push(zod::invalid_type(
                    &[key],
                    "tuple",
                    zod::received(object.get(key)),
                ));
                return Vec::new();
            };
            if items.is_empty() {
                issues.push(json!({ "code": "too_small", "origin": "array", "minimum": 1, "inclusive": true, "path": [key], "message": "Too small: expected array to have >=1 items" }));
            }
            let mut words = Vec::new();
            for (i, item) in items.iter().enumerate() {
                match item.as_str() {
                    Some(s) if i == 0 && s.is_empty() => issues.push(json!({ "origin": "string", "code": "too_small", "minimum": 1, "inclusive": true, "path": [key, 0], "message": "Too small: expected string to have >=1 characters" })),
                    Some(s) if i > 0 && s.starts_with('-') => issues.push(json!({ "code": "custom", "path": [key, i], "message": "tool prefixes must not contain options" })),
                    Some(s) => words.push(s.to_string()),
                    None => {
                        let mut issue = zod::invalid_type(&[key], "string", zod::received(Some(item)));
                        issue["path"] = json!([key, i]);
                        issues.push(issue);
                    }
                }
            }
            words
        };
        let ssh = argv("ssh");
        let ssh_keygen = argv("sshKeygen");
        let mut grace = zod::positive_int("killGraceMs", object.get("killGraceMs"), None);
        issues.append(&mut grace);
        let mut output = zod::positive_int("maxOutputBytes", object.get("maxOutputBytes"), None);
        output.retain(|i| i["code"] != "too_big");
        issues.append(&mut output);
        let extra: Vec<String> = object
            .keys()
            .filter(|k| !FIELDS.contains(&k.as_str()))
            .cloned()
            .collect();
        if !extra.is_empty() {
            issues.push(zod::unrecognized_keys(&extra));
        }
        if !issues.is_empty() {
            return Err(zod::message(&issues));
        }
        Ok(Config {
            handle,
            display_name,
            config_file,
            host: host.unwrap_or_default(),
            daemon_path,
            node: node.unwrap_or_default(),
            host_keys,
            known_hosts_file,
            ssh,
            ssh_keygen,
            kill_grace_ms: object["killGraceMs"].as_f64().unwrap_or(0.0) as u64,
            max_output_bytes: object["maxOutputBytes"].as_f64().unwrap_or(0.0) as u64,
        })
    }

    /// The registry metadata: handle `ssh-<host>` and display name `<host>` unless configured.
    pub fn info(&self) -> (String, String) {
        (
            self.handle
                .clone()
                .unwrap_or_else(|| format!("ssh-{}", self.host)),
            self.display_name
                .clone()
                .unwrap_or_else(|| self.host.clone()),
        )
    }

    /// The `ssh` argv prefix: the configured words plus `-F <configFile>` with `~` expanded.
    pub fn ssh_argv(&self, home: &str) -> Vec<String> {
        let mut argv = self.ssh.clone();
        if let Some(file) = &self.config_file {
            argv.push("-F".into());
            argv.push(expand_home_path(file, home));
        }
        argv
    }

    /// The default known-hosts file is `<dsh state>/environment-ssh/known_hosts`.
    pub fn known_hosts_file(&self, dsh_state_dir: &str) -> String {
        self.known_hosts_file
            .clone()
            .unwrap_or_else(|| format!("{dsh_state_dir}/environment-ssh/known_hosts"))
    }
}

/// `expandHomePath`: `~` is `home`; `~/…` (or `~\…`) is `path.join(home, rest)`, normalized as Node joins on
/// this host.
pub fn expand_home_path(path: &str, home: &str) -> String {
    if path == "~" {
        return home.to_string();
    }
    match path.strip_prefix("~/").or_else(|| path.strip_prefix("~\\")) {
        Some(rest) => join_path(home, rest),
        None => path.to_string(),
    }
}

/// `path.join` on Windows (`path.win32`).
#[cfg(windows)]
fn join_path(home: &str, rest: &str) -> String {
    let home: Vec<u16> = home.encode_utf16().collect();
    let rest: Vec<u16> = rest.encode_utf16().collect();
    String::from_utf16_lossy(&crate::node_path::Flavor::Windows.join(&[&home, &rest]))
}

/// `path.posix.join`: the non-empty parts joined by `/`, then `normalize` (empty and `.` segments dropped, `..`
/// taking the segment before it, a trailing `/` kept, `.` for nothing).
#[cfg(not(windows))]
fn join_path(home: &str, rest: &str) -> String {
    let joined = [home, rest]
        .iter()
        .filter(|p| !p.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("/");
    if joined.is_empty() {
        return ".".into();
    }
    let absolute = joined.starts_with('/');
    let trailing = joined.ends_with('/');
    let mut segments: Vec<&str> = Vec::new();
    for segment in joined.split('/') {
        match segment {
            "" | "." => {}
            ".." => match segments.last() {
                Some(last) if *last != ".." => {
                    segments.pop();
                }
                _ if absolute => {}
                _ => segments.push(".."),
            },
            other => segments.push(other),
        }
    }
    let mut out = segments.join("/");
    if out.is_empty() && !absolute {
        out.push('.');
    }
    if trailing && !out.is_empty() {
        out.push('/');
    }
    if absolute {
        out.insert(0, '/');
    }
    out
}

/// `shellQuote`.
pub fn shell_quote(word: &str) -> String {
    format!("'{}'", word.replace('\'', "'\\''"))
}

/// `sshOptionQuote`.
pub fn ssh_option_quote(path: &str) -> Result<String, SshError> {
    if path.contains('"') {
        return Err(SshError::plain(format!(
            "OpenSSH option paths cannot contain double quotes: {path}"
        )));
    }
    Ok(format!("\"{path}\""))
}

/// The result of one OpenSSH or remote command (`SshCommandResult`); `stderr` is trimmed by the runner.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CommandResult {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
}

/// `CommandRunner`: run `tool` (argv prefix) with `args` and optional stdin. `Err` is a spawn or output-limit
/// failure, as the original's rejections.
pub type CommandRunner<'a> =
    dyn FnMut(&[String], &[String], Option<&str>) -> Result<CommandResult, SshError> + 'a;

/// `SshDestination`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    pub hostname: String,
    pub port: String,
    pub known_hosts_name: String,
    pub user_known_hosts_files: Vec<String>,
    pub global_known_hosts_files: Vec<String>,
}

/// Parse `ssh -G` output (`resolveDestination` after the exit check): the first value of each key wins.
pub fn parse_destination(host: &str, stdout: &str, home: &str) -> Destination {
    let mut settings: Vec<(&str, String)> = Vec::new();
    for line in stdout.split('\n') {
        if let Some(separator) = line.find(' ') {
            let key = &line[..separator];
            if separator > 0 && !settings.iter().any(|(k, _)| *k == key) {
                let units: Vec<u16> = line[separator + 1..].encode_utf16().collect();
                settings.push((key, String::from_utf16_lossy(crate::js_text::trim(&units))));
            }
        }
    }
    let get = |k: &str| {
        settings
            .iter()
            .find(|(key, _)| *key == k)
            .map(|(_, v)| v.clone())
    };
    let hostname = get("hostname").unwrap_or_else(|| host.to_string());
    let port = get("port").unwrap_or_else(|| "22".into());
    let known_hosts_name = get("hostkeyalias").unwrap_or_else(|| {
        if port == "22" {
            hostname.clone()
        } else {
            format!("[{hostname}]:{port}")
        }
    });
    let split = |value: Option<String>| -> Vec<String> {
        value
            .map(|v| {
                v.split(|c: char| c.is_whitespace())
                    .filter(|f| !f.is_empty() && *f != "none")
                    .map(|f| expand_home_path(f, home))
                    .collect()
            })
            .unwrap_or_default()
    };
    Destination {
        user_known_hosts_files: split(get("userknownhostsfile")),
        global_known_hosts_files: split(get("globalknownhostsfile")),
        hostname,
        port,
        known_hosts_name,
    }
}

/// `resolveDestination`.
pub fn resolve_destination(
    run: &mut CommandRunner<'_>,
    ssh: &[String],
    host: &str,
    home: &str,
) -> Result<Destination, SshError> {
    let result = run(ssh, &strings(&["-G", "--", host]), None)?;
    if result.exit_code != Some(0) {
        return Err(SshError::plain(format!(
            "ssh -G {host} failed: {}",
            result.stderr
        )));
    }
    Ok(parse_destination(host, &result.stdout, home))
}

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|w| w.to_string()).collect()
}

/// `ScannedKey`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ScannedKey {
    pub line: String,
    pub fingerprint: String,
    pub key_type: String,
}

/// `isKnownHost`: whether `ssh-keygen -F <name> -f <file>` finds the host in any file.
pub fn is_known_host(
    run: &mut CommandRunner<'_>,
    ssh_keygen: &[String],
    name: &str,
    files: &[String],
) -> Result<bool, SshError> {
    for file in files {
        let result = run(ssh_keygen, &strings(&["-F", name, "-f", file]), None)?;
        if result.exit_code == Some(0) && !result.stdout.trim().is_empty() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Parse one `ssh-keygen -l -f -` line: `<bits> SHA256:<…> <comment> (<type>)`.
pub fn parse_fingerprint(stdout: &str) -> Option<(String, String)> {
    let line = stdout.trim();
    let (bits, rest) = line.split_once(' ')?;
    if bits.is_empty() || !bits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let (fingerprint, rest) = rest.split_once(' ')?;
    if !fingerprint.starts_with("SHA256:")
        || fingerprint.len() == 7
        || fingerprint.contains(char::is_whitespace)
    {
        return None;
    }
    // `.* \((\S+)\)$`: the type is the last parenthesized word after a space.
    let open = rest
        .rfind(" (")
        .map(|i| i + 1)
        .or_else(|| rest.starts_with('(').then_some(0))?;
    let key_type = rest[open..].strip_prefix('(')?.strip_suffix(')')?;
    if key_type.is_empty() || key_type.contains(char::is_whitespace) {
        return None;
    }
    Some((fingerprint.to_string(), key_type.to_string()))
}

/// `fetchHostKeys`: probe with `StrictHostKeyChecking=accept-new` into `scratch`, then fingerprint each key under
/// the destination's known-hosts name. `read_scratch` reads and removes the scratch file.
pub fn fetch_host_keys(
    run: &mut CommandRunner<'_>,
    ssh: &[String],
    ssh_keygen: &[String],
    host: &str,
    destination: &Destination,
    scratch: &str,
    read_scratch: &mut dyn FnMut(&str) -> String,
) -> Result<Vec<ScannedKey>, SshError> {
    let probe = run(
        ssh,
        &[
            strings(&[
                "-T",
                "-o",
                "BatchMode=yes",
                "-o",
                "StrictHostKeyChecking=accept-new",
                "-o",
                "HashKnownHosts=no",
                "-o",
            ]),
            vec![format!("UserKnownHostsFile={}", ssh_option_quote(scratch)?)],
            strings(&[
                "-o",
                "GlobalKnownHostsFile=/dev/null",
                "-o",
                "PreferredAuthentications=none",
                "--",
                host,
                "true",
            ]),
        ]
        .concat(),
        None,
    );
    let text = read_scratch(scratch);
    let probe = probe?;
    let lines: Vec<&str> = text
        .split('\n')
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .collect();
    if lines.is_empty() {
        return Err(SshError::plain(format!(
            "ssh could not fetch the host key of {host}: {}",
            probe.stderr
        )));
    }
    let mut keys = Vec::new();
    for fetched in lines {
        let line = std::iter::once(destination.known_hosts_name.as_str())
            .chain(fetched.split_whitespace().skip(1))
            .collect::<Vec<_>>()
            .join(" ");
        let printed = run(
            ssh_keygen,
            &strings(&["-l", "-f", "-"]),
            Some(&format!("{line}\n")),
        )?;
        match parse_fingerprint(&printed.stdout) {
            Some((fingerprint, key_type)) if printed.exit_code == Some(0) => {
                keys.push(ScannedKey {
                    line,
                    fingerprint,
                    key_type,
                })
            }
            _ => {
                return Err(SshError::plain(format!(
                    "ssh-keygen could not fingerprint a key of {}: {}",
                    destination.hostname, printed.stderr
                )))
            }
        }
    }
    Ok(keys)
}

/// `EnvironmentConfirmation` for an unknown host key.
#[derive(Clone, Debug, PartialEq)]
pub struct Confirmation {
    pub hostname: String,
    pub port: f64,
    pub keys: Vec<(String, String)>,
    pub detail: String,
}

/// What `trust` decided.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Trust {
    /// A recorded key exists; ssh's strict check decides.
    Known,
    /// Append these known-hosts lines (pinned keys, or all keys after confirmation).
    Record(Vec<String>),
}

/// `trust`: decide whether the destination's host key is trusted. `fetch` runs [`fetch_host_keys`].
pub fn trust(
    run: &mut CommandRunner<'_>,
    config: &Config,
    known_hosts_file: &str,
    destination: &Destination,
    fetch: &mut dyn FnMut(&mut CommandRunner<'_>) -> Result<Vec<ScannedKey>, SshError>,
    confirm: Option<&mut dyn FnMut(&Confirmation) -> bool>,
) -> Result<Trust, SshError> {
    let files: Vec<String> = std::iter::once(known_hosts_file.to_string())
        .chain(destination.user_known_hosts_files.iter().cloned())
        .chain(destination.global_known_hosts_files.iter().cloned())
        .collect();
    if is_known_host(
        run,
        &config.ssh_keygen,
        &destination.known_hosts_name,
        &files,
    )? {
        return Ok(Trust::Known);
    }
    let keys = fetch(run)?;
    let pinned: Vec<String> = keys
        .iter()
        .filter(|k| config.host_keys.contains(&k.fingerprint))
        .map(|k| k.line.clone())
        .collect();
    if !pinned.is_empty() {
        return Ok(Trust::Record(pinned));
    }
    let listing = keys
        .iter()
        .map(|k| format!("{} {}", k.key_type, k.fingerprint))
        .collect::<Vec<_>>()
        .join("\n");
    let question = Confirmation {
        hostname: destination.hostname.clone(),
        port: destination.port.parse().unwrap_or(f64::NAN),
        keys: keys
            .iter()
            .map(|k| (k.key_type.clone(), k.fingerprint.clone()))
            .collect(),
        detail: format!("Trust the SSH host key of {}? Compare with `ssh-keygen -lf` of the host's /etc/ssh/ssh_host_*_key.pub:\n{listing}", destination.known_hosts_name),
    };
    if let Some(confirm) = confirm {
        if confirm(&question) {
            return Ok(Trust::Record(keys.into_iter().map(|k| k.line).collect()));
        }
    }
    Err(SshError::new(
        "ENVIRONMENT_SSH_HOST_KEY_UNTRUSTED",
        format!("SSH host key of {} is not trusted. After verifying it on the host, add its fingerprint to hostKeys:\n{listing}", destination.known_hosts_name),
    ))
}

/// `connectionArgs`.
pub fn connection_args(known_hosts_files: &[String]) -> Result<Vec<String>, SshError> {
    let quoted = known_hosts_files
        .iter()
        .map(|f| ssh_option_quote(f))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(vec![
        "-T".into(),
        "-o".into(),
        "BatchMode=yes".into(),
        "-o".into(),
        "StrictHostKeyChecking=yes".into(),
        "-o".into(),
        format!("UserKnownHostsFile={}", quoted.join(" ")),
    ])
}

/// `remoteCommand`: start the daemon after checking its digest.
pub fn remote_command(node: &str, daemon_path: &str, digest: &str) -> String {
    let launch = format!(
        "import {{ readFileSync }} from 'node:fs';\nimport {{ createHash }} from 'node:crypto';\nconst source = readFileSync(process.argv[1]);\nif (createHash('sha256').update(source).digest('hex') !== {}) {{\n  throw new Error('Execution daemon changed after bootstrap; retry the connection.');\n}}\nawait import('data:text/javascript;base64,' + source.toString('base64'));",
        serde_json::to_string(digest).expect("string")
    );
    let words = [
        node,
        "--input-type=module",
        "-e",
        &launch,
        daemon_path,
        "serve",
        "--stdio",
    ];
    format!(
        "exec {}",
        words
            .iter()
            .map(|w| shell_quote(w))
            .collect::<Vec<_>>()
            .join(" ")
    )
}

/// The argv of the long-lived connection (`connect`): resolved `ssh` executable, prefix, connection options,
/// host and remote command.
pub fn connect_argv(
    executable: &str,
    ssh: &[String],
    known_hosts_files: &[String],
    host: &str,
    node: &str,
    daemon_path: &str,
    digest: &str,
) -> Result<Vec<String>, SshError> {
    let mut argv = vec![executable.to_string()];
    argv.extend(ssh.iter().skip(1).cloned());
    argv.extend(connection_args(known_hosts_files)?);
    argv.push("--".into());
    argv.push(host.into());
    argv.push(remote_command(node, daemon_path, digest));
    Ok(argv)
}

/// `describeEnd`: the reason the connection ended. `Err` is the subprocess failure's message.
pub fn describe_end(
    host: &str,
    done: Result<(Option<i32>, Option<&str>), &str>,
    stderr: &str,
) -> String {
    let text = stderr.trim();
    let detail = if text.is_empty() {
        String::new()
    } else {
        format!(": {text}")
    };
    match done {
        Ok((code, signal)) => {
            let how = match signal {
                Some(signal) => signal.to_string(),
                None => format!(
                    "code {}",
                    code.map_or("null".to_string(), |c| c.to_string())
                ),
            };
            format!("ssh to {host} exited with {how}{detail}")
        }
        Err(message) => format!("ssh to {host} failed: {message}{detail}"),
    }
}

/// `DaemonBundle`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DaemonBundle {
    pub source: String,
    pub version: String,
    pub protocol: u64,
    pub node: String,
    pub digest: String,
}

/// `loadDaemon` over the installed bundle's text.
pub fn load_daemon(source: &str) -> Result<DaemonBundle, SshError> {
    let failed = || {
        SshError::new("ENVIRONMENT_SSH_BOOTSTRAP_FAILED", "Cannot read the installed environment daemon artifact. Reinstall the matching Harness package.")
    };
    let newline = source.find('\n').ok_or_else(failed)?;
    let line = &source[..newline];
    if !line.starts_with(METADATA_PREFIX) || line.len() > 4096 {
        return Err(failed());
    }
    let metadata: Value =
        serde_json::from_str(&line[METADATA_PREFIX.len()..]).map_err(|_| failed())?;
    let object = metadata.as_object().ok_or_else(failed)?;
    let mut keys: Vec<&str> = object.keys().map(String::as_str).collect();
    keys.sort_unstable();
    let version = object
        .get("version")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let node = object
        .get("node")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty());
    let protocol = object
        .get("protocol")
        .and_then(Value::as_f64)
        .filter(|p| *p > 0.0 && p.fract() == 0.0 && *p <= 9_007_199_254_740_991.0);
    match (keys.as_slice(), version, protocol, node) {
        (["node", "protocol", "version"], Some(version), Some(protocol), Some(node)) => {
            Ok(DaemonBundle {
                source: source.to_string(),
                version: version.to_string(),
                protocol: protocol as u64,
                node: node.to_string(),
                digest: Sha256::digest(source.as_bytes())
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect(),
            })
        }
        _ => Err(failed()),
    }
}

/// The shell command of one bootstrap phase.
pub fn bootstrap_command(node: &str, request: &Value) -> String {
    let executable = shell_quote(node);
    format!(
        "command -v {executable} >/dev/null 2>&1 || {{ printf '%s\\n' 'DSH_NODE_NOT_FOUND' >&2; exit 127; }}; exec {executable} -e {} {}",
        shell_quote(REMOTE_SCRIPT),
        shell_quote(&serde_json::to_string(request).expect("request"))
    )
}

/// Run a bootstrap command: `(command, stdin)`.
pub type BootstrapRunner<'a> = dyn FnMut(&str, Option<&str>) -> Result<CommandResult, String> + 'a;

fn semver_core(version: &str) -> Option<([u64; 3], Option<&str>)> {
    // Only for versions `semver.valid` accepts: at most one leading `v`, build metadata ignored.
    crate::npm_semver::Version::parse(version)?;
    let v = version.trim_matches(crate::npm_semver::whitespace);
    let v = v.strip_prefix('v').unwrap_or(v);
    let v = v.split('+').next().unwrap_or(v);
    let (main, pre) = match v.split_once('-') {
        Some((m, p)) => (m, Some(p)),
        None => (v, None),
    };
    let parts: Vec<u64> = main
        .split('.')
        .map(|p| {
            p.parse::<u64>()
                .ok()
                .filter(|_| !(p.len() > 1 && p.starts_with('0')))
        })
        .collect::<Option<_>>()?;
    let core: [u64; 3] = parts.try_into().ok()?;
    Some((core, pre))
}

/// A prerelease identifier as npm `semver` 7.8.5 stores it: a digit run below `MAX_SAFE_INTEGER` becomes a
/// number, anything else stays a string.
#[derive(Clone, Copy, PartialEq)]
enum PreId<'a> {
    Num(f64),
    Text(&'a str),
}

fn numeric_id(id: &str) -> bool {
    !id.is_empty() && id.bytes().all(|c| c.is_ascii_digit())
}

fn pre_id(id: &str) -> PreId<'_> {
    if numeric_id(id) {
        // `+id` is a Number: the shortest round-trip parse, as JavaScript's.
        let n: f64 = id.parse().unwrap_or(f64::INFINITY);
        if n < 9_007_199_254_740_991.0 {
            return PreId::Num(n);
        }
    }
    PreId::Text(id)
}

/// `compareIdentifiers(a, b)`: two digit runs compare as Numbers (`+a`, `+b`), so identifiers past
/// `MAX_SAFE_INTEGER` that round to the same Number are equal; digits sort before letters; strings by UTF-16 units.
fn compare_identifiers(a: PreId<'_>, b: PreId<'_>) -> std::cmp::Ordering {
    use std::cmp::Ordering;
    if let (PreId::Num(x), PreId::Num(y)) = (a, b) {
        return x.partial_cmp(&y).unwrap_or(Ordering::Greater);
    }
    let text = |v: PreId<'_>| match v {
        PreId::Num(n) => crate::scalar_ops::number_text(n),
        PreId::Text(t) => t.to_string(),
    };
    let (ta, tb) = (text(a), text(b));
    let (anum, bnum) = (numeric_id(&ta), numeric_id(&tb));
    if anum && bnum {
        let x: f64 = ta.parse().unwrap_or(f64::INFINITY);
        let y: f64 = tb.parse().unwrap_or(f64::INFINITY);
        return if x == y {
            Ordering::Equal
        } else if x < y {
            Ordering::Less
        } else {
            Ordering::Greater
        };
    }
    if ta == tb {
        Ordering::Equal
    } else if anum && !bnum {
        Ordering::Less
    } else if bnum && !anum {
        Ordering::Greater
    } else if ta.encode_utf16().lt(tb.encode_utf16()) {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

/// semver `lt` for two valid versions, with `comparePre` as npm `semver` 7.8.5 runs it: the first differing
/// identifier decides, even when `compareIdentifiers` calls it equal.
fn semver_lt(a: &str, b: &str) -> bool {
    use std::cmp::Ordering;
    let (Some((ca, pa)), Some((cb, pb))) = (semver_core(a), semver_core(b)) else {
        return false;
    };
    if ca != cb {
        return ca < cb;
    }
    let order = match (pa, pb) {
        (None, None) => Ordering::Equal,
        (None, Some(_)) => Ordering::Greater,
        (Some(_), None) => Ordering::Less,
        (Some(x), Some(y)) => {
            let xs: Vec<PreId<'_>> = x.split('.').map(pre_id).collect();
            let ys: Vec<PreId<'_>> = y.split('.').map(pre_id).collect();
            let mut order = Ordering::Equal;
            for i in 0.. {
                match (xs.get(i), ys.get(i)) {
                    (None, None) => break,
                    (Some(_), None) => {
                        order = Ordering::Greater;
                        break;
                    }
                    (None, Some(_)) => {
                        order = Ordering::Less;
                        break;
                    }
                    (Some(l), Some(r)) if l == r => continue,
                    (Some(l), Some(r)) => {
                        order = compare_identifiers(*l, *r);
                        break;
                    }
                }
            }
            order
        }
    };
    order == Ordering::Less
}

/// The keys each `responseSchema` variant allows (`.strict()`), required first.
fn response_keys(status: &str) -> Option<(&'static [&'static str], &'static [&'static str])> {
    Some(match status {
        "ready" | "missing" => (&["status", "daemonPath", "nodeVersion"], &[]),
        "existing" => (
            &[
                "status",
                "daemonPath",
                "nodeVersion",
                "version",
                "protocol",
                "digest",
            ],
            &[],
        ),
        "error" => (
            &["status", "code", "message", "nodeVersion"],
            &["daemonPath"],
        ),
        _ => return None,
    })
}

/// `bootstrapDaemon`: probe the destination, reuse an identical daemon, refuse newer or unrecognized ones,
/// upload otherwise, and return the daemon path. `aborted` reports the caller's abort reason; it is checked before
/// each phase and after each command, as `signal.throwIfAborted()` is, and the reason becomes a plain error.
pub fn bootstrap_daemon(
    run: &mut BootstrapRunner<'_>,
    host: &str,
    node: &str,
    daemon_path: Option<&str>,
    bundle: &DaemonBundle,
    aborted: &dyn Fn() -> Option<String>,
) -> Result<String, SshError> {
    let check = || match aborted() {
        Some(reason) => Err(SshError::plain(reason)),
        None => Ok(()),
    };
    let mut path: Option<String> = daemon_path.map(str::to_string);
    let mut phase = |mode: &str, previous: Option<(&str, &str)>| -> Result<Value, SshError> {
        check()?;
        let mut request = serde_json::Map::new();
        request.insert("mode".into(), json!(mode));
        if let Some(p) = &path {
            request.insert("daemonPath".into(), json!(p));
        }
        request.insert("version".into(), json!(bundle.version));
        request.insert("protocol".into(), json!(bundle.protocol));
        request.insert("digest".into(), json!(bundle.digest));
        if let Some((version, digest)) = previous {
            request.insert("previousVersion".into(), json!(version));
            request.insert("previousDigest".into(), json!(digest));
        }
        let command = bootstrap_command(node, &Value::Object(request));
        let result = match run(
            &command,
            (mode == "upload").then_some(bundle.source.as_str()),
        ) {
            Ok(result) => result,
            Err(_) => {
                check()?;
                return Err(SshError::new("ENVIRONMENT_SSH_BOOTSTRAP_FAILED", format!("SSH daemon bootstrap on {host} failed. Check the SSH connection and destination permissions.")));
            }
        };
        check()?;
        if result.exit_code == Some(127) && result.stderr.trim() == "DSH_NODE_NOT_FOUND" {
            return Err(SshError::new("ENVIRONMENT_SSH_NODE_NOT_FOUND", format!("Node executable {node} was not found on {host}. Install Node {} or configure its executable path.", bundle.node)));
        }
        let invalid = |cause: String| {
            SshError::new("ENVIRONMENT_SSH_BOOTSTRAP_FAILED", format!("Invalid daemon bootstrap response from {host}: {cause}. Check the SSH connection and remote Node executable."))
        };
        if result.exit_code != Some(0) {
            return Err(invalid(format!(
                "Error: SSH exited with code {}: {}",
                result
                    .exit_code
                    .map_or("null".to_string(), |c| c.to_string()),
                result.stderr
            )));
        }
        let response: Value = serde_json::from_str(&result.stdout)
            .map_err(|e| invalid(format!("SyntaxError: {e}")))?;
        let status = response["status"].as_str().unwrap_or_default();
        let keys_ok = match (response.as_object(), response_keys(status)) {
            (Some(object), Some((required, optional))) => {
                object
                    .keys()
                    .all(|k| required.contains(&k.as_str()) || optional.contains(&k.as_str()))
                    && required.iter().all(|k| object.contains_key(*k))
                    && object.get("daemonPath").is_none_or(Value::is_string)
            }
            _ => false,
        };
        let shape_ok = keys_ok
            && response["nodeVersion"].is_string()
            && match status {
                "ready" | "missing" => response["daemonPath"].is_string(),
                "existing" => {
                    response["daemonPath"].is_string()
                        && response["version"].is_string()
                        && response["protocol"]
                            .as_f64()
                            .is_some_and(|p| p.fract() == 0.0 && p.abs() <= 9_007_199_254_740_991.0)
                        && response["digest"].is_string()
                }
                "error" => {
                    response["message"].is_string()
                        && response["code"]
                            .as_str()
                            .is_some_and(|c| BOOTSTRAP_ERROR_CODES.contains(&c))
                }
                _ => false,
            };
        if !shape_ok {
            return Err(invalid("ZodError: invalid bootstrap response".into()));
        }
        let node_version = response["nodeVersion"].as_str().unwrap_or_default();
        let supported = crate::npm_semver::Version::parse(node_version)
            .is_some_and(|v| crate::npm_semver::satisfies(&v, &bundle.node));
        if !supported {
            return Err(SshError::new("ENVIRONMENT_SSH_NODE_UNSUPPORTED", format!("Node {node_version} on {host} is unsupported; expected {}. Configure a supported Node executable.", bundle.node)));
        }
        if status == "error" {
            let code = BOOTSTRAP_ERROR_CODES
                .iter()
                .find(|c| response["code"] == **c)
                .copied()
                .unwrap_or("ENVIRONMENT_SSH_BOOTSTRAP_FAILED");
            return Err(SshError::new(
                code,
                format!(
                    "SSH daemon bootstrap on {host}: {}",
                    response["message"].as_str().unwrap_or_default()
                ),
            ));
        }
        path = response["daemonPath"].as_str().map(str::to_string);
        Ok(response)
    };
    let current = phase("probe", None)?;
    let existing = current["status"] == "existing";
    if existing {
        let version = current["version"].as_str().unwrap_or_default();
        let protocol = current["protocol"].as_f64().unwrap_or(f64::NAN);
        if version == bundle.version
            && protocol == bundle.protocol as f64
            && current["digest"] == bundle.digest.as_str()
        {
            return Ok(current["daemonPath"]
                .as_str()
                .unwrap_or_default()
                .to_string());
        }
        if semver_core(version).is_none() || !semver_lt(version, &bundle.version) {
            return Err(SshError::new("ENVIRONMENT_SSH_DAEMON_INCOMPATIBLE", format!("Daemon on {host} at {}: expected version {} protocol {}, found version {version} protocol {}. Equal versions must match the bundle digest; newer or unrecognized files are not replaced.", current["daemonPath"].as_str().unwrap_or_default(), bundle.version, bundle.protocol, crate::scalar_ops::number_text(protocol))));
        }
    }
    let previous = existing.then(|| {
        (
            current["version"].as_str().unwrap_or_default().to_string(),
            current["digest"].as_str().unwrap_or_default().to_string(),
        )
    });
    let installed = phase(
        "upload",
        previous.as_ref().map(|(v, d)| (v.as_str(), d.as_str())),
    )?;
    if installed["status"] != "ready" {
        return Err(SshError::new(
            "ENVIRONMENT_SSH_BOOTSTRAP_FAILED",
            format!("Daemon upload to {host} did not publish the daemon."),
        ));
    }
    Ok(installed["daemonPath"]
        .as_str()
        .unwrap_or_default()
        .to_string())
}

#[cfg(test)]
mod tests;
