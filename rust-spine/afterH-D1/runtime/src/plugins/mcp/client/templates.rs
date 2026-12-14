//! `${credential:REF}` templates (templates.ts) and the per-instance
//! resolution and redaction binding (credentials.ts).
use super::config::{Config, TransportConfig};
use super::diagnostic::{describe_error, redact_secrets};
use crate::plugin_host::Context;
use crate::plugins::credentials::Credentials;
use crate::plugins::mcp::wire::error::{ErrorValue, Mark};
use crate::plugins::mcp::wire::signal::AbortSignal;
use regex::Regex;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Arc, LazyLock, Mutex};

static TOKEN: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\{credential:([A-Za-z_][A-Za-z0-9_]*)\}").unwrap());
static TOKEN_EXACT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^\$\{credential:[A-Za-z_][A-Za-z0-9_]*\}$").unwrap());
static SUSPECT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\$\{[^}]*\}").unwrap());

/// `MissingTemplateValue` (`MCP_CREDENTIAL_NOT_FOUND`).
pub fn missing_template_value(message: String) -> ErrorValue {
    ErrorValue::local(message, "MCP_CREDENTIAL_NOT_FOUND").with_mark(Mark::MissingTemplate)
}

/// `credentialRefsIn`.
pub fn credential_refs_in(value: &str) -> Vec<String> {
    TOKEN.captures_iter(value).map(|caps| caps[1].to_owned()).collect()
}

/// `assertTemplateSyntax`.
pub fn assert_template_syntax(value: &str, location: &str) -> Result<(), String> {
    for occurrence in SUSPECT.find_iter(value) {
        if !TOKEN_EXACT.is_match(occurrence.as_str()) {
            return Err(format!(
                "{location}: \"{}\" is not a template token — use ${{credential:REF}}",
                occurrence.as_str()
            ));
        }
    }
    Ok(())
}

/// `templatedFields`.
pub fn templated_fields(config: &Config) -> Vec<(String, String)> {
    match &config.transport {
        TransportConfig::Stdio { command, args, env, cwd } => {
            let mut out = vec![(command.clone(), "command".to_owned())];
            out.extend(args.iter().enumerate().map(|(i, arg)| (arg.clone(), format!("args[{i}]"))));
            out.extend(env.iter().map(|(k, v)| (v.clone(), format!("env.{k}"))));
            out.push((cwd.clone(), "cwd".into()));
            out
        }
        TransportConfig::Http { url, headers, .. } => {
            let mut out = vec![(url.clone(), "url".to_owned())];
            out.extend(headers.iter().map(|(k, v)| (v.clone(), format!("headers.{k}"))));
            out
        }
    }
}

fn credentials_unavailable() -> ErrorValue {
    ErrorValue::local(
        "MCP credential templates require a credentials provider",
        "MCP_CREDENTIALS_UNAVAILABLE",
    )
}

/// `encodeURIComponent`.
pub fn encode_uri_component(value: &str) -> String {
    let mut out = String::new();
    for byte in value.as_bytes() {
        let c = *byte as char;
        if c.is_ascii_alphanumeric() || "-_.!~*'()".contains(c) {
            out.push(c);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}

/// `McpTemplateBinding`.
pub struct Binding {
    ctx: Context,
    config: Config,
    pub refs: BTreeSet<String>,
    secrets: Mutex<BTreeSet<String>>,
}

impl Binding {
    pub fn new(ctx: &Context, config: &Config) -> Result<Arc<Self>, ErrorValue> {
        let strings: Vec<String> = templated_fields(config).into_iter().map(|(value, _)| value).collect();
        let refs: BTreeSet<String> = if config.expand_templates {
            strings.iter().flat_map(|value| credential_refs_in(value)).collect()
        } else {
            BTreeSet::new()
        };
        if config.expand_templates {
            for value in &strings {
                assert_template_syntax(value, &format!("mcp-client({})", config.server_name))
                    .map_err(ErrorValue::plain)?;
            }
            if !refs.is_empty() && ctx.get::<Credentials>("credentials").is_none() {
                return Err(credentials_unavailable());
            }
        }
        let mut config = config.clone();
        config.proxy = proxy_policy(ctx);
        Ok(Arc::new(Self {
            ctx: ctx.clone(),
            config,
            refs,
            secrets: Mutex::default(),
        }))
    }

    /// `remember(value)`.
    pub fn remember(&self, value: &str) {
        if !value.is_empty() {
            let mut secrets = self.secrets.lock().unwrap();
            secrets.insert(value.to_owned());
            secrets.insert(encode_uri_component(value));
        }
    }

    /// Whether this instance sends secrets.
    pub fn redacting(&self) -> bool {
        self.config.expand_templates || self.config.has_oauth()
    }

    pub fn redact(&self, text: &str) -> String {
        let secrets = self.secrets.lock().unwrap();
        redact_secrets(text, secrets.iter())
    }

    /// `diagnostic(error, operation)`.
    pub fn diagnostic(&self, error: &ErrorValue, operation: &str) -> String {
        if !self.redacting() {
            return describe_error(error);
        }
        format!(
            "mcp-client({}): {operation}: {}",
            self.config.server_name,
            self.redact(&describe_error(error))
        )
    }

    /// `resolve(signal)`.
    pub async fn resolve(self: &Arc<Self>, signal: &AbortSignal) -> Result<Config, ErrorValue> {
        signal.throw_if_aborted()?;
        if !self.config.expand_templates {
            return Ok(self.config.clone());
        }
        let mut cache: HashMap<String, Option<String>> = HashMap::new();
        let mut resolve = async |value: &str, location: &str| -> Result<String, ErrorValue> {
            let mut out = String::new();
            let mut cursor = 0;
            for caps in TOKEN.captures_iter(value) {
                let whole = caps.get(0).unwrap();
                let name = caps[1].to_owned();
                let resolved = match cache.get(&name) {
                    Some(value) => value.clone(),
                    None => {
                        let provider = self
                            .ctx
                            .get::<Credentials>("credentials")
                            .ok_or_else(credentials_unavailable)?;
                        let result = provider.0.resolve(&name).await.map_err(ErrorValue::plain)?;
                        let value = result.map(|credential| {
                            self.remember(&credential.value);
                            credential.value
                        });
                        cache.insert(name.clone(), value.clone());
                        value
                    }
                };
                let Some(resolved) = resolved else {
                    return Err(missing_template_value(format!(
                        "{location}: credential \"{name}\" is not configured — store it through the credential seam or remove the ${{credential:{name}}} template"
                    )));
                };
                out.push_str(&value[cursor..whole.start()]);
                out.push_str(&resolved);
                cursor = whole.end();
            }
            out.push_str(&value[cursor..]);
            signal.throw_if_aborted()?;
            Ok(out)
        };
        let transport = match &self.config.transport {
            TransportConfig::Stdio { command, args, env, cwd } => {
                let mut resolved_args = Vec::new();
                for (index, arg) in args.iter().enumerate() {
                    resolved_args.push(resolve(arg, &format!("args[{index}]")).await?);
                }
                let command = resolve(command, "command").await?;
                let mut resolved_env = Vec::new();
                for (key, value) in env {
                    resolved_env.push((key.clone(), resolve(value, &format!("env.{key}")).await?));
                }
                let cwd = resolve(cwd, "cwd").await?;
                TransportConfig::Stdio {
                    command,
                    args: resolved_args,
                    env: resolved_env,
                    cwd,
                }
            }
            TransportConfig::Http { url, headers, oauth } => {
                let url = resolve(url, "url").await?;
                let mut resolved_headers = Vec::new();
                for (key, value) in headers {
                    resolved_headers.push((key.clone(), resolve(value, &format!("headers.{key}")).await?));
                }
                TransportConfig::Http {
                    url,
                    headers: resolved_headers,
                    oauth: oauth.clone(),
                }
            }
        };
        Ok(self.config.with_transport(transport))
    }
}

/// The proxy policy the original installs from the launch environment.
pub fn proxy_policy(ctx: &Context) -> Option<crate::plugins::mcp::wire::proxy::Policy> {
    let snapshot = crate::plugins::credentials::launch_environment_of(ctx);
    crate::plugins::mcp::wire::proxy::resolve(&|name| snapshot.get(name).map(|entry| entry.value.to_owned()))
}
