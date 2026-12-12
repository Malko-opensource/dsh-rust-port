//! Interim `bash` handler of `dsh-tool-bash` and the job records of
//! `dsh-jobs-local`. The command runs in the foreground through `bash -c`;
//! the shell provider, sandbox, approvals, hooks and timeouts are not
//! consulted yet (rework step 3 replaces this handler).
use crate::plugin_host::fiber::Plugin;
use crate::plugin_host::registries::tools::{ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::{BoxFuture, Context, ServiceBridge};
use crate::plugins::{now_ms, FnPlugin};
use serde_json::{json, Value};
use std::process::{Command, Stdio};
use std::sync::Arc;

fn error(text: String) -> ToolOutcome {
    ToolOutcome {
        content: vec![json!({"type": "text", "text": format!("Error: {text}")})],
        is_error: true,
        meta: None,
        ..ToolOutcome::default()
    }
}

fn job_id() -> String {
    format!("bash-{}", &uuid::Uuid::new_v4().simple().to_string()[..16])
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

struct Bash {
    ctx: Context,
}

impl ToolHandler for Bash {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let jobs = self.ctx.has("jobs");
        Box::pin(async move {
            let args: Value = match &call.arguments {
                Value::String(text) => match serde_json::from_str(text) {
                    Ok(value) => value,
                    Err(e) => return error(format!("invalid tool arguments for \"bash\": {e}")),
                },
                other => other.clone(),
            };
            let Some(command) = args["command"].as_str().map(str::to_owned) else {
                return error("bash: command must be a string".into());
            };
            let base_cwd = call.agent.cwd();
            let cwd = match args["workdir"].as_str() {
                Some(dir) => std::path::Path::new(&base_cwd)
                    .join(dir)
                    .to_string_lossy()
                    .into_owned(),
                None => base_cwd,
            };
            let id = job_id();
            let base = json!({
                "jobId": id,
                "owner": call.agent.id(),
                "kind": "bash",
                "label": command,
                "startedAt": now_ms(),
                "toolCall": {"callId": call.call_id, "rootCallId": call.call_id},
            });
            if jobs {
                if let Err(e) = call
                    .agent
                    .append("job/registered", base.clone(), None, false)
                {
                    return error(e);
                }
            }
            let dir = cwd.clone();
            let output = tokio::task::spawn_blocking(move || {
                Command::new("bash")
                    .arg("-c")
                    .arg(&command)
                    .current_dir(&dir)
                    .stdin(Stdio::null())
                    .output()
            })
            .await;
            let output = match output {
                Ok(Ok(output)) => output,
                Ok(Err(e)) => return error(format!("bash: {e}")),
                Err(e) => return error(format!("bash: {e}")),
            };
            #[cfg(unix)]
            let signal = {
                use std::os::unix::process::ExitStatusExt;
                output.status.signal().map(|s| s.to_string())
            };
            #[cfg(not(unix))]
            let signal: Option<String> = None;
            let code = output.status.code();
            if jobs {
                let mut settled = base;
                settled["finishedAt"] = now_ms().into();
                settled["status"] = "completed".into();
                settled["cause"] = "producer".into();
                settled["producerReported"] = true.into();
                settled["detail"] = format!("exit code: {}", code.unwrap_or(0)).into();
                if let Err(e) = call.agent.append("job/settled", settled, None, false) {
                    return error(e);
                }
            }
            let text = render(
                &String::from_utf8_lossy(&output.stdout),
                &String::from_utf8_lossy(&output.stderr),
                code,
                signal,
            );
            ToolOutcome {
                content: vec![json!({"type": "text", "text": text})],
                is_error: false,
                meta: Some(json!({"cwd": cwd})),
                ..ToolOutcome::default()
            }
        })
    }
}

pub(super) fn handler(ctx: &Context, _config: &Value) -> Arc<dyn ToolHandler> {
    Arc::new(Bash { ctx: ctx.clone() })
}

struct Opaque;
impl ServiceBridge for Opaque {}

fn jobs_local(ctx: &Context, _config: Value) -> Result<(), String> {
    ctx.provide("jobs", Arc::new(()), Some(Arc::new(Opaque)))
        .map(drop)
}

pub(super) fn plugin(name: &str) -> Option<Arc<dyn Plugin>> {
    (name == "@deepseek-ai/dsh-jobs-local").then(|| {
        Arc::new(FnPlugin {
            name: "@deepseek-ai/dsh-jobs-local",
            inject: &[],
            apply: jobs_local,
        }) as Arc<dyn Plugin>
    })
}
