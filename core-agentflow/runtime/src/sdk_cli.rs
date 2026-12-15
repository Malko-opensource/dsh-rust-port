//! `dsh --profile <name> [--patch <file>]...`: profile boot for the SDK app.
//!
//! Design note (original 841f76d → Rust):
//! - apps/cli/src/bin.ts + profile-boot.ts parse the launcher arguments,
//!   compose the Cordis tree (official bundle patches, the profile's own
//!   patch, `$DSH_HOME/cordis.patch.yml`, each `--patch` overlay in order),
//!   provide `profileContext`, and hand the tree to the loader. Rust:
//!   `launcher_args::parse` (existing) → `config_dump::compose` (layer order
//!   shared with `dsh config`) → [`profile`] → `plugin_host::loader::mount`
//!   over one Tokio runtime.
//! - Every row resolves through one catalog: native packages
//!   (`crate::plugins`) and local JavaScript modules ([`js_host`]). Rows
//!   whose package has no runtime yet are reported once on stderr and do not
//!   start; services they would provide stay absent, so dependents stay
//!   pending (`Root::diagnostics`).
//! - This module keeps only the SDK transport: [`server`] (the
//!   `dsh-sdk-jsonrpc-server` plugin and its stdio peer), [`output`], and the
//!   launcher glue here.
pub mod js_host;
pub mod output;
pub mod profile;
pub mod server;

use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::loader::{self, Catalog};
use crate::plugin_host::{Context, Root, ServiceBridge};
use serde_json::{json, Value};
use std::sync::{Arc, OnceLock};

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

/// Native packages, the SDK server, and local JavaScript modules.
struct SdkCatalog {
    js: OnceLock<Result<Arc<js_host::JsHost>, String>>,
}

impl Catalog for SdkCatalog {
    fn resolve(&self, ctx: &Context, name: &str) -> Result<Arc<dyn Plugin>, String> {
        if js_host::is_local(name) {
            let host = self.js.get_or_init(js_host::JsHost::start).clone()?;
            return host.import(name);
        }
        if name == "@deepseek-ai/dsh-sdk-app" {
            return Ok(Arc::new(SdkApp));
        }
        if name == "@deepseek-ai/dsh-sdk-jsonrpc-server" {
            return Ok(Arc::new(server::SdkServerPlugin));
        }
        crate::plugins::NativeCatalog.resolve(ctx, name)
    }
}

/// Arguments after `--profile <name>` and its patches (`cmdlineArgs`).
pub(crate) struct CmdlineArgs(pub Vec<String>);

struct Opaque;
impl ServiceBridge for Opaque {}

/// `@deepseek-ai/dsh-sdk-app` (packages/bundle/sdk-app): accepts the SDK
/// invocation, which has no options besides help, and publishes
/// `sdkAppStartup`; the JSON-RPC server row waits for it. End of stdin ends
/// the server (`SdkServer::serve`).
struct SdkApp;

fn sdk_help(profile: &str) -> String {
    format!(
        "Usage: dsh --profile {profile} [options]\n\nServe DeepSeek Harness SDK clients over stdio JSON-RPC.\n\n\
         Options:\n  -h, --help  show this help\n\nExample:\n  dsh --profile {profile}     serve one SDK runtime until its client disconnects\n"
    )
}

impl Plugin for SdkApp {
    fn name(&self) -> &str {
        "@deepseek-ai/dsh-sdk-app"
    }
    fn inject(&self) -> Inject {
        Inject::required(&["cmdlineArgs"])
    }
    fn apply(&self, ctx: &Context, config: Value) -> Result<(), String> {
        let profile = config["profile"].as_str().unwrap_or("sdk").to_owned();
        let args = ctx
            .get::<CmdlineArgs>("cmdlineArgs")
            .map(|args| args.0.clone())
            .unwrap_or_default();
        if let Some(first) = args.first() {
            if first == "-h" || first == "--help" {
                print!("{}", sdk_help(&profile));
                std::process::exit(0);
            }
            let message = if first.starts_with('-') {
                format!("error: unknown option '{first}'")
            } else {
                format!(
                    "error: too many arguments. Expected 0 arguments but got {}.",
                    args.len()
                )
            };
            eprintln!("{message}");
            std::process::exit(1);
        }
        ctx.provide("sdkAppStartup", Arc::new(()), Some(Arc::new(Opaque)))?;
        Ok(())
    }
}

/// `profileContext` as `!!js` expressions read it.
struct ProfileContext(Value);

impl ServiceBridge for ProfileContext {
    fn project(&self) -> Option<Value> {
        Some(self.0.clone())
    }
}

// thread-policy: the main current_thread runtime and its block_on (the single loop).
#[allow(clippy::disallowed_methods)]
fn run(
    name: &str,
    template: Option<&str>,
    patches: &[String],
    args: &[String],
) -> Result<(), String> {
    let profile = profile::load(name, template, patches)?;
    for warning in &profile.warnings {
        eprintln!("dsh: {warning}");
    }
    // thread-policy: allow(runtime, block_on) the main runtime: its block_on is the single loop.
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| error.to_string())?;
    // Host state is touched only on this thread (thread policy, layer D).
    crate::host_thread::enter();
    // The host mailbox loop runs as a local task beside the profile: other
    // threads hand their results to the runtime thread through it.
    let local = tokio::task::LocalSet::new();
    local.block_on(&runtime, async move {
        let ctx = Root::new(profile.facts());
        let (mailbox, lane) = crate::mailbox::mailbox("host");
        ctx.provide("hostMailbox", Arc::new(mailbox.clone()), None)?;
        let host =
            tokio::task::spawn_local(lane.run(crate::mailbox::HostCx::new(Some(ctx.clone()))));
        let facts = json!({
            "name": profile.name,
            "cwd": profile.cwd,
            "home": profile.home.to_string_lossy(),
        });
        ctx.provide(
            "profileContext",
            Arc::new(()),
            Some(Arc::new(ProfileContext(facts))),
        )?;
        ctx.provide("cmdlineArgs", Arc::new(CmdlineArgs(args.to_vec())), None)?;
        ctx.provide("loader", Arc::new(()), Some(Arc::new(Opaque)))?;
        let catalog = Arc::new(SdkCatalog {
            js: OnceLock::new(),
        });
        // The tree stays a live Loader (asks 51/53): its entries are read by
        // the plugin inventory and recomposed in place by HMR.
        let (live, report) =
            loader::LiveLoader::mount(&ctx, &profile.rows, catalog, Some(&profile.base_url));
        ctx.provide("liveLoader", live, None)?;
        for error in &report.errors {
            eprintln!("dsh: {error}");
        }
        if std::env::var_os("DSH_PLUGIN_HOST_REPORT").is_some() {
            for unsupported in &report.unsupported {
                eprintln!("dsh: not started: {unsupported}");
            }
            for diagnostic in ctx.root().diagnostics() {
                eprintln!("dsh: {diagnostic}");
            }
        }
        let Some(server) = ctx.get::<server::SdkServer>("sdkServer") else {
            for diagnostic in ctx.root().diagnostics() {
                eprintln!("dsh: {diagnostic}");
            }
            return Err(format!(
                "profile \"{name}\" composes no front end the Rust runtime serves"
            ));
        };
        let served = server.serve().await;
        shut_down_host(&mailbox, &ctx, host).await;
        served
    })
}

/// The launcher's end, in the original's single-loop order (spine7
/// review): close the mailbox (late posts are refused loudly) and run the
/// jobs queued so far, then dispose the root, then join the loop and the
/// `request_async` futures still running.
async fn shut_down_host(
    mailbox: &crate::mailbox::Mailbox,
    ctx: &Context,
    host: tokio::task::JoinHandle<()>,
) {
    mailbox.shutdown();
    mailbox.stopped().await;
    ctx.dispose_all().await;
    mailbox.tasks_settled().await;
    let _ = host.await;
}

#[cfg(test)]
mod shutdown_tests {
    use super::*;
    use crate::plugin_host::context::Scope;
    use crate::plugin_host::RootFacts;
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicU8, Ordering};

    struct Provider;
    impl Plugin for Provider {
        fn name(&self) -> &str {
            "provider"
        }
        fn apply(&self, ctx: &Context, _config: serde_json::Value) -> Result<(), String> {
            ctx.provide("svc", Arc::new(()), None).map(drop)
        }
    }

    /// spine7 review: jobs queued before shutdown run before the root
    /// starts disposing (they still see live services).
    #[test]
    fn queued_jobs_run_before_root_disposal() {
        std::thread::Builder::new()
            .name("sdk_cli::shutdown_tests".into())
            .spawn(|| {
                crate::host_thread::enter();
                let runtime = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                    .unwrap();
                tokio::task::LocalSet::new().block_on(&runtime, async {
                    let ctx = Root::new(RootFacts {
                        home: std::env::temp_dir(),
                        cwd: "/".into(),
                        env: HashMap::new(),
                        platform: "darwin",
                        resolve_package: Box::new(|_| None),
                    });
                    ctx.plugin(
                        Arc::new(Provider),
                        serde_json::Value::Null,
                        Scope::default(),
                    )
                    .unwrap();
                    let (mailbox, lane) = crate::mailbox::mailbox("host");
                    let host = tokio::task::spawn_local(
                        lane.run(crate::mailbox::HostCx::new(Some(ctx.clone()))),
                    );
                    // 1 = the job saw the service, 2 = it ran after teardown.
                    let seen = Arc::new(AtomicU8::new(0));
                    let record = seen.clone();
                    mailbox
                        .post(move |cx| {
                            let live = cx
                                .context()
                                .is_some_and(|ctx| ctx.get::<()>("svc").is_some());
                            record.store(if live { 1 } else { 2 }, Ordering::SeqCst);
                        })
                        .unwrap();
                    shut_down_host(&mailbox, &ctx, host).await;
                    assert_eq!(seen.load(Ordering::SeqCst), 1);
                    assert!(ctx.get::<()>("svc").is_none());
                });
            })
            .unwrap()
            .join()
            .unwrap();
    }
}
