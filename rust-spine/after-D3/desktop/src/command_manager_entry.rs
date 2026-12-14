//! Private Windows worker bridge for apps/desktop/src/command-manager-entry.ts.
use ported_runtime::{
    native_path_ops::{is_absolute, Flavor},
    wire::WireText,
};
use serde::Deserialize;
use std::{
    path::{Path, PathBuf},
    process::Stdio,
    time::Duration,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};

#[derive(Clone, Copy, serde::Serialize)]
#[serde(rename_all = "lowercase")]
pub(super) enum Operation {
    Inspect,
    Install,
    Remove,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct State {
    pub fingerprint: String,
    directory: String,
    pub managed: bool,
    pub available: bool,
    pub active_command: Option<String>,
    #[serde(default)]
    pub selection_unknown: bool,
    pub owned_directory: Option<String>,
    pub target: Option<String>,
    pub backup: Option<String>,
    pub preserved_backup: Option<String>,
}

pub(super) struct WorkerError {
    pub code: String,
    pub message: String,
}

impl WorkerError {
    fn io(error: impl ToString) -> Self {
        Self {
            code: "EIO".into(),
            message: error.to_string(),
        }
    }
}

fn fingerprint(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

impl State {
    pub fn destination(&self) -> Result<String, WorkerError> {
        let destination = Path::new(&self.directory).join("dsh.cmd");
        let destination = destination
            .to_str()
            .ok_or_else(|| WorkerError::io("Invalid command-manager locations."))?;
        if !is_absolute(
            Flavor::Windows,
            &WireText(destination.encode_utf16().collect()),
        ) {
            return Err(WorkerError::io("Invalid command-manager locations."));
        }
        Ok(destination.into())
    }
}

fn parse_response(output: &[u8]) -> Result<State, WorkerError> {
    let response: serde_json::Value = serde_json::from_slice(output).map_err(WorkerError::io)?;
    let ok = response["ok"]
        .as_bool()
        .ok_or_else(|| WorkerError::io("Invalid command-manager response."))?;
    if !ok {
        return Err(WorkerError {
            code: response["code"].as_str().unwrap_or("EIO").into(),
            message: response["message"]
                .as_str()
                .unwrap_or("Command management failed.")
                .into(),
        });
    }

    let payload = response
        .get("state")
        .ok_or_else(|| WorkerError::io("Invalid command-manager response."))?;
    let mut state: State = State::deserialize(payload).map_err(WorkerError::io)?;
    if !fingerprint(&state.fingerprint) {
        return Err(WorkerError::io("Invalid command-manager fingerprint."));
    }
    state.destination()?;

    // The bundled PATH worker emits an explicit null when its scan finds no command.
    // An omitted selection provides no such observation.
    state.selection_unknown |= payload.get("activeCommand").is_none();
    if state.active_command.as_deref().is_some_and(|path| {
        path.contains(['\0', '\r', '\n'])
            || !is_absolute(Flavor::Windows, &WireText(path.encode_utf16().collect()))
    }) {
        state.active_command = None;
        state.selection_unknown = true;
    }
    Ok(state)
}

pub(super) async fn run(
    resources: &Path,
    operation: Operation,
    expected: Option<&str>,
) -> Result<State, WorkerError> {
    if !matches!(operation, Operation::Inspect) && !expected.is_some_and(fingerprint) {
        return Err(WorkerError {
            code: "EINVAL".into(),
            message: "Missing command confirmation.".into(),
        });
    }
    let root = std::env::var_os("SystemRoot").or_else(|| std::env::var_os("WINDIR"));
    let root = root
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| WorkerError {
            code: "ENOENT".into(),
            message: "Windows system directory is unavailable.".into(),
        })?;
    let directory = resources.join("runtime").join("cli").join("bin");
    let directory = directory
        .to_str()
        .filter(|_| directory.is_absolute())
        .ok_or_else(|| WorkerError::io("Invalid command directory."))?;
    let request = serde_json::to_vec(&serde_json::json!({
        "operation": operation, "expected": expected, "directory": directory,
    }))
    .map_err(WorkerError::io)?;

    let temp = tempfile::tempdir().map_err(WorkerError::io)?;
    let script = temp.path().join("command-path.ps1");
    std::fs::write(&script, include_bytes!("command_path.ps1")).map_err(WorkerError::io)?;
    let mut command =
        tokio::process::Command::new(root.join(r"System32\WindowsPowerShell\v1.0\powershell.exe"));
    for (name, _) in std::env::vars_os() {
        let upper = name.to_string_lossy().to_uppercase();
        if ["KEY", "SECRET", "TOKEN", "PASSWORD"]
            .iter()
            .any(|part| upper.contains(*part))
            || matches!(upper.as_str(), "NODE_OPTIONS" | "NODE_PATH")
        {
            command.env_remove(name);
        }
    }
    command
        .args([
            "-NoProfile",
            "-NonInteractive",
            "-ExecutionPolicy",
            "Bypass",
            "-File",
        ])
        .arg(script)
        .creation_flags(0x08000000)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    let mut child = command.spawn().map_err(WorkerError::io)?;
    let mut stdin = child.stdin.take().expect("piped worker input");
    let mut stdout = child
        .stdout
        .take()
        .expect("piped worker output")
        .take(65537);
    let mut output = Vec::new();
    let finished = tokio::time::timeout(Duration::from_secs(30), async {
        let sent = stdin.write_all(&request).await;
        drop(stdin);
        stdout.read_to_end(&mut output).await?;
        if output.len() > 65536 {
            return Err(std::io::Error::other(
                "Command-manager response exceeded its size limit.",
            ));
        }
        child.wait().await?;
        // An early worker failure may close stdin before it writes its JSON error.
        if output.is_empty() {
            sent?;
        }
        Ok::<_, std::io::Error>(())
    })
    .await;
    match finished {
        Ok(result) => {
            result.map_err(WorkerError::io)?;
        }
        Err(error) => {
            let _ = child.kill().await;
            return Err(WorkerError::io(error));
        }
    }

    // PowerShell uses a nonzero exit code for structured operation failures.
    parse_response(&output)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    fn decode(details: Value) -> Result<State, WorkerError> {
        let mut state = json!({
            "fingerprint": "a".repeat(64),
            "directory": r"C:\App\resources\runtime\cli\bin",
            "managed": true,
            "available": true,
        });
        state
            .as_object_mut()
            .unwrap()
            .extend(details.as_object().unwrap().clone());
        parse_response(&serde_json::to_vec(&json!({"ok": true, "state": state})).unwrap())
    }

    #[test]
    fn distinguishes_unobserved_selection_from_no_command() {
        assert!(decode(json!({})).ok().unwrap().selection_unknown);
        assert!(
            decode(json!({"activeCommand": "dsh.cmd"}))
                .ok()
                .unwrap()
                .selection_unknown
        );
        let absent = decode(json!({"activeCommand": null})).ok().unwrap();
        assert!(!absent.selection_unknown);
        assert!(absent.active_command.is_none());
    }

    #[test]
    fn preserves_other_command_and_ownership_details() {
        let state = decode(json!({
            "activeCommand": r"C:\Other\bin\dsh.exe",
            "ownedDirectory": r"C:\Old\runtime\cli\bin",
            "preservedBackup": r"C:\Old\backup",
        }))
        .ok()
        .unwrap();
        assert_eq!(
            state.active_command.as_deref(),
            Some(r"C:\Other\bin\dsh.exe")
        );
        assert!(!state.selection_unknown);
        assert_eq!(
            state.owned_directory.as_deref(),
            Some(r"C:\Old\runtime\cli\bin")
        );
        assert_eq!(state.preserved_backup.as_deref(), Some(r"C:\Old\backup"));
    }

    #[test]
    fn validates_success_and_preserves_structured_failure() {
        let error =
            parse_response(br#"{"ok":false,"code":"ESTALE","message":"PATH changed","state":0}"#)
                .err()
                .unwrap();
        assert_eq!(error.code, "ESTALE");
        assert_eq!(error.message, "PATH changed");
        assert!(decode(json!({"fingerprint":"bad"})).is_err());
        assert!(decode(json!({"activeCommand":true})).is_err());
    }
}
