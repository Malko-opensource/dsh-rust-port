//! `dsh --profile <name> [--patch <file>]...`: profile boot for the SDK app.
//!
//! Design note (original 841f76d → Rust):
//! - apps/cli/src/bin.ts + profile-boot.ts parse the launcher arguments and
//!   compose the Cordis tree from the official bundle patches named by the
//!   profile's package.json, the profile's own cordis.patch.yml, the home
//!   `$DSH_HOME/cordis.patch.yml`, and each `--patch` overlay in order. Rust:
//!   `launcher_args::parse` (existing) → `config_dump::compose` (layer order
//!   shared with `dsh config`) → `sdk_cli::profile`, which evaluates the
//!   `!!js` expression subset (`sdk_cli::js_expr`) and drops disabled rows.
//! - The Cordis loader then starts every enabled plugin. Rust has no plugin
//!   loader: each enabled row is read by the native service that ports it.
//!   `@deepseek-ai/dsh-sdk-jsonrpc-server` (packages/sdk/server) →
//!   `sdk_cli::server`; agent loop, runtime context, system prompt, skill
//!   catalog, title fallback and permission presets → `sdk_cli::agent`;
//!   tool, guidance and skill contributions of tool/skill plugins →
//!   `sdk_cli::catalog` (texts in resources/sdk-cli-catalog.json, captured
//!   from the original's assembled request and packaged SKILL.md files);
//!   `@deepseek-ai/dsh-llm-replay` → `sdk_cli::replay`;
//!   `@deepseek-ai/dsh-session-persistence-jsonl` writer → `sdk_cli::session_log`
//!   (paths via `session_artifacts`, lease via `session_lease`);
//!   `@deepseek-ai/dsh-tool-bash` (foreground, job-registered) → `sdk_cli::tools`.
//! - Local JavaScript plugins named by path in a patch run in a Node.js child
//!   that forwards their service calls to `sdk_cli::services` (`sdk_cli::js_host`);
//!   only the services those calls reach are ported (commands with
//!   `/feedback`, session and message feedback).
//! - Missing: real LLM providers,
//!   compaction, subagents, MCP, approvals and answerers, the sandbox runner,
//!   resume of a persisted Session, and the headless / ACP front ends.
pub mod agent;
pub mod catalog;
pub mod js_expr;
pub mod js_host;
pub mod output;
pub mod profile;
pub mod replay;
pub mod server;
pub mod services;
pub mod session_log;
pub mod tools;

/// Boot the named profile and serve its front end until stdin closes.
pub fn entry(
    name: &str,
    template: Option<&str>,
    patches: &[String],
    args: &[String],
) -> std::process::ExitCode {
    match run(name, template, patches, args) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("dsh: {message}");
            std::process::ExitCode::FAILURE
        }
    }
}

fn run(
    name: &str,
    template: Option<&str>,
    patches: &[String],
    args: &[String],
) -> Result<(), String> {
    if let Some(arg) = args.first() {
        return Err(format!("profile boot does not accept argument {arg:?}"));
    }
    let profile = profile::load(name, template, patches)?;
    for warning in &profile.warnings {
        eprintln!("dsh: {warning}");
    }
    if std::env::var_os("DSH_SDK_CLI_DUMP_ROWS").is_some() {
        for row in &profile.rows {
            eprintln!(
                "{} {} {}",
                row.id.as_deref().unwrap_or("-"),
                row.name,
                row.config
            );
        }
    }
    if profile.has("@deepseek-ai/dsh-sdk-jsonrpc-server") {
        return server::Server::new(profile)?.serve();
    }
    Err(format!(
        "profile \"{name}\" composes no front end the Rust runtime serves"
    ))
}
