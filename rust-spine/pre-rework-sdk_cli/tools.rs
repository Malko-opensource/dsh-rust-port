//! Native tool execution for the SDK CLI. Ported so far: `bash` in the
//! foreground, registered as a job (`@deepseek-ai/dsh-tool-bash` over
//! `@deepseek-ai/dsh-jobs`) and rendered as the original `renderResult` does.
//! Every other tool reports itself unavailable instead of guessing.
use super::agent::Session;
use super::profile::Profile;
use super::session_log::now_ms;
use serde_json::{json, Value};
use std::process::{Command, Stdio};

pub(crate) struct Outcome {
    pub content: Value,
    pub is_error: bool,
    pub meta: Option<Value>,
}

fn error(text: String) -> Outcome {
    Outcome {
        content: json!([{"type": "text", "text": format!("Error: {text}")}]),
        is_error: true,
        meta: None,
    }
}

pub(crate) fn execute(
    session: &mut Session,
    profile: &Profile,
    name: &str,
    call_id: &str,
    arguments: &Value,
) -> Outcome {
    let args: Value = match arguments {
        Value::String(text) => match serde_json::from_str(text) {
            Ok(value) => value,
            Err(e) => return error(format!("invalid tool arguments for \"{name}\": {e}")),
        },
        other => other.clone(),
    };
    match name {
        "bash" if profile.has("@deepseek-ai/dsh-tool-bash") => {
            bash(session, profile, call_id, &args)
        }
        _ => error(format!(
            "tool \"{name}\" is not available in the Rust runtime"
        )),
    }
}

fn job_id() -> String {
    let bytes = uuid::Uuid::new_v4();
    format!("bash-{}", &bytes.simple().to_string()[..16])
}

fn render(stdout: &str, stderr: &str, code: Option<i32>, signal: Option<String>) -> String {
    let mut body = stdout.to_owned();
    if !stderr.is_empty() {
        if !body.is_empty() && !body.ends_with('\n') {
            body.push('\n');
        }
        body.push_str("[stderr]\n");
        body.push_str(stderr);
    }
    if body.is_empty() {
        body = "(no output)".into();
    }
    let mut markers = Vec::new();
    if let Some(signal) = signal {
        markers.push(format!("[killed by signal: {signal}]"));
    } else if code != Some(0) {
        markers.push(format!("[exit code: {}]", code.unwrap_or(-1)));
    }
    if markers.is_empty() {
        return body;
    }
    if !body.ends_with('\n') {
        body.push('\n');
    }
    body + &markers.join("\n")
}

fn bash(session: &mut Session, profile: &Profile, call_id: &str, args: &Value) -> Outcome {
    let Some(command) = args["command"].as_str() else {
        return error("bash: command must be a string".into());
    };
    let cwd = match args["workdir"].as_str() {
        Some(dir) => std::path::Path::new(&session.cwd)
            .join(dir)
            .to_string_lossy()
            .into_owned(),
        None => session.cwd.clone(),
    };
    let jobs = (profile.has("@deepseek-ai/dsh-jobs-local") || profile.has("@deepseek-ai/dsh-jobs"))
        && profile.has("@deepseek-ai/dsh-tool-bash");
    let started = now_ms();
    let id = job_id();
    let base = json!({
        "jobId": id,
        "owner": session.log.id,
        "kind": "bash",
        "label": command,
        "startedAt": started,
        "toolCall": {"callId": call_id, "rootCallId": call_id},
    });
    if jobs {
        session.log.append("job/registered", base.clone(), None);
    }
    let output = Command::new("bash")
        .arg("-c")
        .arg(command)
        .current_dir(&cwd)
        .stdin(Stdio::null())
        .output();
    let (stdout, stderr, code, signal) = match output {
        Ok(output) => {
            #[cfg(unix)]
            let signal = {
                use std::os::unix::process::ExitStatusExt;
                output.status.signal().map(|s| s.to_string())
            };
            #[cfg(not(unix))]
            let signal: Option<String> = None;
            (
                String::from_utf8_lossy(&output.stdout).into_owned(),
                String::from_utf8_lossy(&output.stderr).into_owned(),
                output.status.code(),
                signal,
            )
        }
        Err(e) => return error(format!("bash: {e}")),
    };
    if jobs {
        let mut settled = base;
        settled["finishedAt"] = now_ms().into();
        settled["status"] = "completed".into();
        settled["cause"] = "producer".into();
        settled["producerReported"] = true.into();
        settled["detail"] = format!("exit code: {}", code.unwrap_or(0)).into();
        session.log.append("job/settled", settled, None);
    }
    Outcome {
        content: json!([{"type": "text", "text": render(&stdout, &stderr, code, signal)}]),
        is_error: false,
        meta: Some(json!({"cwd": cwd})),
    }
}
