//! `src/mcp.ts`, configuration part: the `BrowserMcpConfig` schemastery union
//! (launch or attach) and `validateBrowserMcpConfig`, plus the provider argument lists
//! of the Chrome DevTools and Playwright MCP integrations.

use std::sync::OnceLock;

use regex::Regex;
use serde_json::{Map, Value};

/// JavaScript's `\s` set (WhiteSpace and LineTerminator).
const JS_SPACE: &str = r"\t\n\x0B\x0C\r \u{a0}\u{1680}\u{2000}-\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";

fn is_js_space(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\u{b}' | '\u{c}' | '\r' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}'
                | '\u{2028}'
                | '\u{2029}'
                | '\u{202f}'
                | '\u{205f}'
                | '\u{3000}'
                | '\u{feff}'
    )
}

/// schemastery's description of the union, used in its error message.
const UNION: &str = r#"{ mode: "launch", headless?: boolean, executablePath?: string, toolCallTimeoutMs?: number } | { mode: "attach", endpoint: string, toolCallTimeoutMs?: number }"#;

/// A validated browser choice (`BrowserMcpConfig`); `value` is schemastery's output
/// (declared keys first, `headless` defaulted, unknown keys kept).
#[derive(Clone, Debug, PartialEq)]
pub enum BrowserMcpConfig {
    Launch {
        headless: bool,
        executable_path: Option<String>,
        tool_call_timeout_ms: Option<f64>,
        value: Value,
    },
    Attach {
        endpoint: String,
        tool_call_timeout_ms: Option<f64>,
        value: Value,
    },
}

fn endpoint_pattern() -> &'static Regex {
    static PATTERN: OnceLock<Regex> = OnceLock::new();
    PATTERN.get_or_init(|| {
        Regex::new(&format!(r"^(?:https?|wss?)://[^{JS_SPACE}/]+")).expect("endpoint pattern")
    })
}

fn timeout(input: &Map<String, Value>) -> Result<Option<f64>, ()> {
    match input.get("toolCallTimeoutMs") {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Number(n)) => match n.as_f64() {
            Some(ms) if ms >= 1.0 => Ok(Some(ms)),
            _ => Err(()),
        },
        Some(_) => Err(()),
    }
}

/// Declared keys in schema order, then the input's other keys.
fn output(declared: &[(&str, Option<Value>)], input: &Map<String, Value>) -> Value {
    let mut out = Map::new();
    for (key, value) in declared {
        if let Some(value) = value {
            out.insert((*key).into(), value.clone());
        }
    }
    for (key, value) in input {
        if !declared.iter().any(|(name, _)| name == key) {
            out.insert(key.clone(), value.clone());
        }
    }
    Value::Object(out)
}

fn launch(input: &Map<String, Value>) -> Result<BrowserMcpConfig, ()> {
    if input.get("mode") != Some(&Value::from("launch")) {
        return Err(());
    }
    let headless = match input.get("headless") {
        None | Some(Value::Null) => true,
        Some(Value::Bool(value)) => *value,
        Some(_) => return Err(()),
    };
    let executable_path = match input.get("executablePath") {
        None | Some(Value::Null) => None,
        Some(Value::String(path)) if path.chars().any(|c| !is_js_space(c)) => Some(path.clone()),
        Some(_) => return Err(()),
    };
    let tool_call_timeout_ms = timeout(input)?;
    let value = output(
        &[
            ("mode", input.get("mode").cloned()),
            ("headless", Some(Value::Bool(headless))),
            ("executablePath", input.get("executablePath").cloned()),
            ("toolCallTimeoutMs", input.get("toolCallTimeoutMs").cloned()),
        ],
        input,
    );
    Ok(BrowserMcpConfig::Launch {
        headless,
        executable_path,
        tool_call_timeout_ms,
        value,
    })
}

fn attach(input: &Map<String, Value>) -> Result<BrowserMcpConfig, ()> {
    if input.get("mode") != Some(&Value::from("attach")) {
        return Err(());
    }
    let endpoint = match input.get("endpoint") {
        Some(Value::String(endpoint)) if endpoint_pattern().is_match(endpoint) => endpoint.clone(),
        _ => return Err(()),
    };
    let tool_call_timeout_ms = timeout(input)?;
    let value = output(
        &[
            ("mode", input.get("mode").cloned()),
            ("endpoint", input.get("endpoint").cloned()),
            ("toolCallTimeoutMs", input.get("toolCallTimeoutMs").cloned()),
        ],
        input,
    );
    Ok(BrowserMcpConfig::Attach {
        endpoint,
        tool_call_timeout_ms,
        value,
    })
}

impl BrowserMcpConfig {
    /// `BrowserMcpConfig(value)` followed by `validateBrowserMcpConfig`, as every provider's
    /// `apply` runs them.
    ///
    /// # Errors
    /// schemastery's union message, or the endpoint validation message.
    pub fn parse(value: &Value) -> Result<Self, String> {
        let config = match value {
            // schemastery passes `null`/`undefined` through; validation then reads `.mode`.
            Value::Null => {
                return Err("Cannot read properties of null (reading 'mode')".into());
            }
            Value::Object(input) => launch(input).or_else(|()| attach(input)).ok(),
            _ => None,
        };
        let config = config.ok_or_else(|| {
            format!(
                "expected {UNION} but got {}",
                serde_json::to_string(value).unwrap_or_default()
            )
        })?;
        config.validate()?;
        Ok(config)
    }

    /// `validateBrowserMcpConfig`: the attach endpoint must be a WHATWG URL with an
    /// HTTP(S)/WS(S) protocol and no whitespace.
    ///
    /// # Errors
    /// The original's messages.
    pub fn validate(&self) -> Result<(), String> {
        let Self::Attach { endpoint, .. } = self else {
            return Ok(());
        };
        let parsed = url::Url::parse(endpoint)
            .map_err(|_| "browser endpoint must be a valid HTTP(S) or WS(S) URL".to_owned())?;
        if !["http", "https", "ws", "wss"].contains(&parsed.scheme())
            || endpoint.chars().any(is_js_space)
        {
            return Err(
                "browser endpoint must be a valid HTTP(S) or WS(S) URL without whitespace".into(),
            );
        }
        Ok(())
    }

    /// Whether the provider reserves one attached browser (`exclusive`).
    pub fn exclusive(&self) -> bool {
        matches!(self, Self::Attach { .. })
    }

    pub fn tool_call_timeout_ms(&self) -> Option<f64> {
        match self {
            Self::Launch {
                tool_call_timeout_ms,
                ..
            }
            | Self::Attach {
                tool_call_timeout_ms,
                ..
            } => *tool_call_timeout_ms,
        }
    }

    /// `browser-use-chrome-devtools-mcp` `apply`: arguments after the CLI path.
    pub fn chrome_devtools_args(&self) -> Vec<String> {
        let mut args = vec!["--no-usage-statistics".to_owned()];
        match self {
            Self::Attach { endpoint, .. } => {
                let ws = endpoint.starts_with("ws:") || endpoint.starts_with("wss:");
                args.push(if ws { "--ws-endpoint" } else { "--browser-url" }.into());
                args.push(endpoint.clone());
            }
            Self::Launch {
                headless,
                executable_path,
                ..
            } => {
                args.push("--isolated".into());
                args.push(format!("--headless={headless}"));
                if let Some(path) = executable_path {
                    args.extend(["--executable-path".to_owned(), path.clone()]);
                }
            }
        }
        args
    }

    /// `browser-use-playwright-mcp` `apply`: arguments after the CLI path.
    pub fn playwright_args(&self) -> Vec<String> {
        let mut args = vec!["--browser".to_owned(), "chromium".into()];
        match self {
            Self::Attach { endpoint, .. } => {
                args.extend(["--cdp-endpoint".to_owned(), endpoint.clone()]);
            }
            Self::Launch {
                headless,
                executable_path,
                ..
            } => {
                args.push("--isolated".into());
                if *headless {
                    args.push("--headless".into());
                }
                if let Some(path) = executable_path {
                    args.extend(["--executable-path".to_owned(), path.clone()]);
                }
            }
        }
        args
    }
}

/// `browser-use-playwright-mcp`: every inherited `PLAYWRIGHT_MCP_*` variable (case-insensitive
/// prefix) is overridden with an empty value, which its parser treats as absent.
pub fn playwright_env_overrides<'a>(
    inherited: impl IntoIterator<Item = &'a str>,
) -> Vec<(String, String)> {
    inherited
        .into_iter()
        .filter(|key| key.to_uppercase().starts_with("PLAYWRIGHT_MCP_"))
        .map(|key| (key.to_owned(), String::new()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Recorded with node from the original schema and validator (probes/bmc-out.txt).
    #[test]
    fn parses_like_schemastery_and_validates_endpoints() {
        let schema = |got: &str| format!("SCHEMA expected {UNION} but got {got}");
        let cases: Vec<(Value, String)> = vec![
            (serde_json::json!({"mode":"launch"}), r#"OK {"mode":"launch","headless":true}"#.into()),
            (
                serde_json::json!({"mode":"launch","headless":false,"executablePath":"/x","toolCallTimeoutMs":5,"extra":1}),
                r#"OK {"mode":"launch","headless":false,"executablePath":"/x","toolCallTimeoutMs":5,"extra":1}"#.into(),
            ),
            (serde_json::json!({"mode":"launch","executablePath":"  "}), schema(r#"{"mode":"launch","executablePath":"  "}"#)),
            (serde_json::json!({"mode":"launch","toolCallTimeoutMs":0}), schema(r#"{"mode":"launch","toolCallTimeoutMs":0}"#)),
            (serde_json::json!({"mode":"launch","toolCallTimeoutMs":0.5}), schema(r#"{"mode":"launch","toolCallTimeoutMs":0.5}"#)),
            (serde_json::json!({"mode":"attach","endpoint":"http://127.0.0.1:9222"}), r#"OK {"mode":"attach","endpoint":"http://127.0.0.1:9222"}"#.into()),
            (serde_json::json!({"mode":"attach","endpoint":"ws://h/devtools/browser/x"}), r#"OK {"mode":"attach","endpoint":"ws://h/devtools/browser/x"}"#.into()),
            (serde_json::json!({"mode":"attach","endpoint":"http://localhost:bad/path"}), "VALIDATE browser endpoint must be a valid HTTP(S) or WS(S) URL".into()),
            (serde_json::json!({"mode":"attach","endpoint":"ftp://h"}), schema(r#"{"mode":"attach","endpoint":"ftp://h"}"#)),
            (serde_json::json!({"mode":"attach"}), schema(r#"{"mode":"attach"}"#)),
            (serde_json::json!({"mode":"attach","endpoint":"http://h x"}), "VALIDATE browser endpoint must be a valid HTTP(S) or WS(S) URL".into()),
            (serde_json::json!({"mode":"attach","endpoint":"HTTP://h"}), schema(r#"{"mode":"attach","endpoint":"HTTP://h"}"#)),
            (serde_json::json!({"mode":"other"}), schema(r#"{"mode":"other"}"#)),
            (serde_json::json!({}), schema("{}")),
            (Value::Null, "VALIDATE Cannot read properties of null (reading 'mode')".into()),
            (
                serde_json::json!({"mode":"attach","endpoint":"https://h","headless":true}),
                r#"OK {"mode":"attach","endpoint":"https://h","headless":true}"#.into(),
            ),
            (serde_json::json!({"mode":"launch","headless":"yes"}), schema(r#"{"mode":"launch","headless":"yes"}"#)),
            (serde_json::json!({"mode":"launch","toolCallTimeoutMs":"5"}), schema(r#"{"mode":"launch","toolCallTimeoutMs":"5"}"#)),
        ];
        for (input, expected) in cases {
            let actual = match BrowserMcpConfig::parse(&input) {
                Ok(
                    BrowserMcpConfig::Launch { value, .. } | BrowserMcpConfig::Attach { value, .. },
                ) => {
                    format!("OK {}", serde_json::to_string(&value).unwrap())
                }
                Err(message) if message.starts_with("expected ") => format!("SCHEMA {message}"),
                Err(message) => format!("VALIDATE {message}"),
            };
            assert_eq!(actual, expected, "{input}");
        }
    }

    // browser-use-playwright-mcp/tests/provider.spec.ts and the Chrome DevTools provider.
    #[test]
    fn builds_provider_arguments() {
        let launch = BrowserMcpConfig::parse(&serde_json::json!({"mode": "launch", "executablePath": "/custom/chromium", "toolCallTimeoutMs": 123})).unwrap();
        assert_eq!(
            launch.playwright_args(),
            [
                "--browser",
                "chromium",
                "--isolated",
                "--headless",
                "--executable-path",
                "/custom/chromium"
            ]
        );
        assert_eq!(launch.tool_call_timeout_ms(), Some(123.0));
        assert!(!launch.exclusive());
        let headed =
            BrowserMcpConfig::parse(&serde_json::json!({"mode": "launch", "headless": false}))
                .unwrap();
        assert_eq!(
            headed.playwright_args(),
            ["--browser", "chromium", "--isolated"]
        );
        assert_eq!(
            headed.chrome_devtools_args(),
            ["--no-usage-statistics", "--isolated", "--headless=false"]
        );
        let attach = BrowserMcpConfig::parse(
            &serde_json::json!({"mode": "attach", "endpoint": "http://127.0.0.1:9222"}),
        )
        .unwrap();
        assert!(attach.exclusive());
        assert_eq!(
            attach.playwright_args(),
            [
                "--browser",
                "chromium",
                "--cdp-endpoint",
                "http://127.0.0.1:9222"
            ]
        );
        assert_eq!(
            attach.chrome_devtools_args(),
            [
                "--no-usage-statistics",
                "--browser-url",
                "http://127.0.0.1:9222"
            ]
        );
        let ws =
            BrowserMcpConfig::parse(&serde_json::json!({"mode": "attach", "endpoint": "ws://h/x"}))
                .unwrap();
        assert_eq!(
            ws.chrome_devtools_args(),
            ["--no-usage-statistics", "--ws-endpoint", "ws://h/x"]
        );
        assert!(BrowserMcpConfig::parse(
            &serde_json::json!({"mode": "attach", "endpoint": "http://localhost:bad/path"})
        )
        .unwrap_err()
        .contains("browser endpoint"));
        assert_eq!(
            playwright_env_overrides(["PLAYWRIGHT_MCP_CDP_ENDPOINT", "playwright_mcp_x", "PATH"]),
            [
                ("PLAYWRIGHT_MCP_CDP_ENDPOINT".to_owned(), String::new()),
                ("playwright_mcp_x".to_owned(), String::new())
            ]
        );
    }
}
