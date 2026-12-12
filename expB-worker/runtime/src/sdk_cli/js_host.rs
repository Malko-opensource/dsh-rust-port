//! Local JavaScript plugins named by `file:` URL or relative path in a patch.
//!
//! The original loader imports such modules into its own Cordis context. The
//! Rust runtime keeps every service native and runs the module in a Node.js
//! child (`resources/sdk-cli-js-host.mjs`): the child records the module's
//! event handlers and forwards each `ctx.<service>.<method>(...)` call back
//! over a line-delimited JSON pipe, where `sdk_cli::services` answers it.
//! The executable is `$DSH_NODE` or `node` on PATH.
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

const HOST: &str = include_str!("../../resources/sdk-cli-js-host.mjs");

pub(crate) struct JsHost {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    events: Vec<String>,
    next: u64,
}

/// Whether a plugin row names a local module instead of a package.
pub(crate) fn is_local(name: &str) -> bool {
    name.starts_with("file:")
        || name.starts_with("./")
        || name.starts_with("../")
        || name.starts_with('/')
}

fn module_path(name: &str) -> String {
    match name.strip_prefix("file://") {
        Some(path) => percent_decode(path),
        None => name.to_owned(),
    }
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let Ok(value) = u8::from_str_radix(&text[i + 1..i + 3], 16) {
                out.push(value);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A service call from the module.
pub(crate) struct ServiceCall {
    pub service: String,
    pub method: String,
    pub args: Vec<Value>,
}

impl JsHost {
    /// Load every local plugin; `None` when the profile composes none.
    pub fn start(plugins: &[(String, Value)]) -> Result<Option<Self>, String> {
        if plugins.is_empty() {
            return Ok(None);
        }
        let node = std::env::var("DSH_NODE").unwrap_or_else(|_| "node".into());
        let mut child = Command::new(&node)
            .args(["--input-type=module", "-e", HOST])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .map_err(|e| format!("local plugins need Node.js ({node}): {e}"))?;
        let stdin = child.stdin.take().ok_or("js host stdin")?;
        let stdout = BufReader::new(child.stdout.take().ok_or("js host stdout")?);
        let mut host = Self {
            child,
            stdin,
            stdout,
            events: Vec::new(),
            next: 0,
        };
        for (name, config) in plugins {
            let path = module_path(name);
            let result = host.request(
                json!({"type": "load", "path": path, "config": config}),
                &mut |_| Err("services are unavailable while a plugin loads".into()),
            )?;
            for event in result["events"].as_array().into_iter().flatten() {
                if let Some(event) = event.as_str() {
                    host.events.push(event.to_owned());
                }
            }
        }
        Ok(Some(host))
    }

    pub fn handles(&self, event: &str) -> bool {
        self.events.iter().any(|known| known == event)
    }

    /// Run every handler of `event`; service calls are answered by `serve`,
    /// which returns the call result and the refreshed model-visible messages.
    pub fn emit(
        &mut self,
        event: &str,
        agent: Value,
        payload: Value,
        serve: &mut dyn FnMut(ServiceCall) -> Result<(Value, Value), String>,
    ) -> Result<(), String> {
        self.request(
            json!({"type": "hook", "event": event, "agent": agent, "payload": payload}),
            serve,
        )
        .map(|_| ())
    }

    fn request(
        &mut self,
        mut frame: Value,
        serve: &mut dyn FnMut(ServiceCall) -> Result<(Value, Value), String>,
    ) -> Result<Value, String> {
        self.next += 1;
        let id = self.next;
        frame["id"] = id.into();
        self.send(&frame)?;
        loop {
            let mut line = String::new();
            if self
                .stdout
                .read_line(&mut line)
                .map_err(|e| e.to_string())?
                == 0
            {
                return Err("local plugin host exited".into());
            }
            let message: Value =
                serde_json::from_str(&line).map_err(|e| format!("local plugin host: {e}"))?;
            match message["type"].as_str() {
                Some("done") if message["id"] == id => {
                    if let Some(error) = message["error"].as_str() {
                        return Err(error.to_owned());
                    }
                    return Ok(message["result"].clone());
                }
                Some("call") => {
                    let call = ServiceCall {
                        service: message["service"].as_str().unwrap_or_default().to_owned(),
                        method: message["method"].as_str().unwrap_or_default().to_owned(),
                        args: message["args"].as_array().cloned().unwrap_or_default(),
                    };
                    let reply = match serve(call) {
                        Ok((result, messages)) => {
                            json!({"type": "reply", "id": message["id"], "result": result, "messages": messages})
                        }
                        Err(error) => json!({"type": "reply", "id": message["id"], "error": error}),
                    };
                    self.send(&reply)?;
                }
                _ => {}
            }
        }
    }

    fn send(&mut self, frame: &Value) -> Result<(), String> {
        let mut line = frame.to_string();
        line.push('\n');
        self.stdin
            .write_all(line.as_bytes())
            .and_then(|()| self.stdin.flush())
            .map_err(|e| e.to_string())
    }
}

impl Drop for JsHost {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
