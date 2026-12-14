//! Port of `@deepseek-ai/dsh-environment-local`: one local execution environment whose daemon process starts on
//! first use. Ported: the configuration (schemastery defaults and the zod checks with their messages), the launch
//! plan the transport hands to the subprocess service, the grace overflow check and the end-of-process messages.
//! Registering the transport with the environment registry and spawning through `ctx.subprocess` stay with the host.

use crate::experimental::environment::zod;
use serde_json::Value;

/// Plugin name.
pub const NAME: &str = "environment-local";
/// Services the plugin injects.
pub const INJECT: [&str; 2] = ["environments", "subprocess"];

/// Validated configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub handle: String,
    pub display_name: String,
    pub cwd: String,
    pub node: String,
    pub daemon: Option<String>,
    pub kill_grace_ms: u64,
    pub max_stderr_bytes: u64,
}

/// Node's `path.isAbsolute` for the host platform.
pub fn is_absolute(path: &str) -> bool {
    if cfg!(windows) {
        let b = path.as_bytes();
        matches!(b.first(), Some(b'/' | b'\\'))
            || (b.len() > 2
                && b[0].is_ascii_alphabetic()
                && b[1] == b':'
                && matches!(b[2], b'/' | b'\\'))
    } else {
        path.starts_with('/')
    }
}

impl Config {
    /// Apply the schemastery defaults (`node` defaults to `default_node`, Node's `process.execPath`) and validate.
    pub fn parse(value: &Value, default_node: &str) -> Result<Config, String> {
        let mut object = value.as_object().cloned().unwrap_or_default();
        for (key, default) in [
            ("handle", Value::from("local")),
            ("displayName", Value::from("Local")),
            ("node", Value::from(default_node)),
            ("killGraceMs", Value::from(2000)),
            ("maxStderrBytes", Value::from(65536)),
        ] {
            if object.get(key).is_none_or(Value::is_null) {
                object.insert(key.into(), default);
            }
        }
        if object.get("daemon").is_some_and(Value::is_null) {
            object.remove("daemon");
        }
        if object.get("cwd").is_none_or(Value::is_null) {
            // schemastery's `required()` rejects before zod runs.
            return Err("missing required value at cwd".into());
        }
        let mut issues = Vec::new();
        for key in ["handle", "displayName", "node"] {
            match object.get(key).and_then(Value::as_str) {
                Some(text) if text.is_empty() => {
                    issues.push(zod::too_small(&[key], 1.0, true, "string"))
                }
                Some(_) => {}
                None => issues.push(zod::invalid_type(
                    &[key],
                    "string",
                    zod::received(object.get(key)),
                )),
            }
        }
        for (key, message) in [
            ("cwd", "cwd must be absolute"),
            ("daemon", "daemon must be absolute"),
        ] {
            match object.get(key) {
                None => {}
                Some(Value::String(text)) => {
                    if !is_absolute(text) {
                        issues.push(zod::custom(&[key], message));
                    }
                }
                other => issues.push(zod::invalid_type(&[key], "string", zod::received(other))),
            }
        }
        for key in ["killGraceMs", "maxStderrBytes"] {
            let mut field = zod::positive_int(key, object.get(key), None);
            // These fields have no `.max()`.
            field.retain(|i| i["code"] != "too_big");
            issues.extend(field);
        }
        let extra: Vec<String> = object
            .keys()
            .filter(|k| {
                ![
                    "handle",
                    "displayName",
                    "cwd",
                    "node",
                    "daemon",
                    "killGraceMs",
                    "maxStderrBytes",
                ]
                .contains(&k.as_str())
            })
            .cloned()
            .collect();
        if !extra.is_empty() {
            issues.push(zod::unrecognized_keys(&extra));
        }
        if !issues.is_empty() {
            return Err(zod::message(&issues));
        }
        let text = |k: &str| object[k].as_str().unwrap_or_default().to_string();
        Ok(Config {
            handle: text("handle"),
            display_name: text("displayName"),
            cwd: text("cwd"),
            node: text("node"),
            daemon: object
                .get("daemon")
                .and_then(Value::as_str)
                .map(str::to_string),
            kill_grace_ms: object["killGraceMs"].as_f64().unwrap_or(0.0) as u64,
            max_stderr_bytes: object["maxStderrBytes"].as_f64().unwrap_or(0.0) as u64,
        })
    }
}

/// What `transport.open` asks the subprocess service to spawn.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaunchPlan {
    pub argv: Vec<String>,
    pub cwd: String,
    pub grace_ms: u64,
    pub env: Vec<(String, String)>,
    pub max_stderr_bytes: u64,
}

/// Build the launch of one connection. `executable` is the resolved `node`; `installed_daemon` is the environment
/// package's `daemon.js`, used when `daemon` is not configured; `exec_kill_grace_ms` is the registry's `killGraceMs`.
pub fn launch_plan(
    config: &Config,
    executable: &str,
    installed_daemon: &str,
    exec_kill_grace_ms: u64,
) -> Result<LaunchPlan, String> {
    let grace = exec_kill_grace_ms as f64 + config.kill_grace_ms as f64;
    if grace > 2_147_483_647.0 {
        return Err("environment-local: combined exec and daemon termination grace exceeds the Node timer limit".into());
    }
    Ok(LaunchPlan {
        argv: vec![
            executable.to_string(),
            config
                .daemon
                .clone()
                .unwrap_or_else(|| installed_daemon.to_string()),
            "serve".into(),
            "--stdio".into(),
        ],
        cwd: config.cwd.clone(),
        grace_ms: grace as u64,
        env: vec![("ELECTRON_RUN_AS_NODE".into(), "1".into())],
        max_stderr_bytes: config.max_stderr_bytes,
    })
}

/// The reason a connection ended: the daemon exited (`signal` or `exit_code`) or failed to start (`failure`); the
/// retained standard error is trimmed and appended.
pub fn ended_message(
    exit_code: Option<i32>,
    signal: Option<&str>,
    failure: Option<&str>,
    stderr: &str,
) -> String {
    let units: Vec<u16> = stderr.encode_utf16().collect();
    let detail = String::from_utf16_lossy(crate::js_text::trim(&units));
    match failure {
        Some(message) => format!("Local environment failed: {message}: {detail}"),
        None => {
            let how = match signal {
                Some(signal) => signal.to_string(),
                None => format!(
                    "code {}",
                    exit_code.map_or("null".to_string(), |c| c.to_string())
                ),
            };
            format!("Local environment exited with {how}: {detail}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // tests/loader-composition.spec.ts
    #[test]
    fn applies_defaults_and_validates() {
        let config = Config::parse(
            &json!({ "cwd": "/work", "handle": "local-test", "displayName": "Local test" }),
            "/usr/bin/node",
        )
        .unwrap();
        assert_eq!(config.node, "/usr/bin/node");
        assert_eq!(config.kill_grace_ms, 2000);
        assert_eq!(config.max_stderr_bytes, 65536);
        assert!(Config::parse(&json!({ "cwd": "relative" }), "node")
            .unwrap_err()
            .contains("cwd must be absolute"));
        assert!(
            Config::parse(&json!({ "cwd": "/w", "daemon": "d.js" }), "node")
                .unwrap_err()
                .contains("daemon must be absolute")
        );
        assert!(Config::parse(&json!({ "cwd": "/w", "handle": "" }), "node")
            .unwrap_err()
            .contains("Too small"));
    }

    #[test]
    fn plans_the_daemon_launch_and_rejects_overflowing_grace() {
        let config = Config::parse(&json!({ "cwd": "/work" }), "node").unwrap();
        let plan = launch_plan(&config, "/bin/node", "/pkg/lib/daemon.js", 2000).unwrap();
        assert_eq!(
            plan.argv,
            ["/bin/node", "/pkg/lib/daemon.js", "serve", "--stdio"]
        );
        assert_eq!(plan.grace_ms, 4000);
        assert_eq!(
            plan.env,
            [("ELECTRON_RUN_AS_NODE".to_string(), "1".to_string())]
        );
        let mut big = config.clone();
        big.kill_grace_ms = 2_147_483_647;
        assert!(launch_plan(&big, "n", "d", 1)
            .unwrap_err()
            .contains("combined exec and daemon termination grace exceeds the Node timer limit"));
        assert_eq!(
            ended_message(Some(1), None, None, " boom \n"),
            "Local environment exited with code 1: boom"
        );
        assert_eq!(
            ended_message(None, Some("SIGKILL"), None, ""),
            "Local environment exited with SIGKILL: "
        );
        assert!(ended_message(None, None, Some("spawn ENOENT"), "")
            .starts_with("Local environment failed"));
    }
}
