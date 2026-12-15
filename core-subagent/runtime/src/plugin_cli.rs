use crate::{
    atomic_write::{with_file_lock, LockOptions},
    desktop_profile::init_profile,
    home_paths::resolve_home,
    package_resources::official_bundles,
    profile_compatibility::{read_profile, runtime_version, set_version_exemption, ExemptionError},
};
use serde_json::Value;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    time::Duration,
};

enum Command<'a> {
    List,
    Change {
        package: &'a str,
        runtime: &'a str,
        allow: bool,
        accept_risk: bool,
    },
}
fn command<'a>(args: &'a [String]) -> Result<Command<'a>, String> {
    let (name, rest) = args
        .split_first()
        .ok_or("plugin needs pnpm arguments to forward (e.g. add <package>)")?;
    if !matches!(
        name.as_str(),
        "allow-version" | "revoke-version" | "version-exemptions"
    ) {
        return Err(format!("plugin operation {name:?} has not been ported"));
    }
    let allow = name == "allow-version";
    let mut package = None;
    let mut runtime = None;
    let mut accept_risk = false;
    let mut args = rest.iter().map(String::as_str);
    while let Some(arg) = args.next() {
        if arg == "--accept-risk" && allow && !accept_risk {
            accept_risk = true;
        } else if arg == "--dsh-version" && runtime.is_none() {
            runtime = args.next();
        } else if arg.starts_with("--dsh-version=") && runtime.is_none() {
            runtime = arg.strip_prefix("--dsh-version=");
        } else if !arg.starts_with('-') && package.is_none() {
            package = Some(arg);
        } else {
            return Err(format!("unexpected argument {}", Value::from(arg)));
        }
    }
    if name == "version-exemptions" {
        return if rest.is_empty() {
            Ok(Command::List)
        } else {
            Err("usage: dsh plugin version-exemptions".into())
        };
    }
    let (Some(package), Some(runtime)) = (package, runtime) else {
        return Err(format!(
            "usage: dsh plugin {name} <package@version> --dsh-version <exact>{}",
            if allow { " --accept-risk" } else { "" }
        ));
    };
    Ok(Command::Change {
        package,
        runtime,
        allow,
        accept_risk,
    })
}

pub(crate) fn profile_dir(home: &Path, name: &str) -> Result<PathBuf, String> {
    if matches!(name, "" | "." | ".." | "node_modules") || name.contains(['/', '\\']) {
        return Err(format!("dsh: invalid profile name {}", Value::from(name)));
    }
    let home = crate::workspaces::path_units(home)?;
    let name: Vec<u16> = name.encode_utf16().collect();
    crate::workspaces::input_path(&crate::node_path::generated::profile_directory(
        crate::node_path::Flavor::native(), &home, &name,
    ))
}

fn initialized_desktop(manifest: &Path) -> Result<(), String> {
    manifest.exists().then_some(()).ok_or_else(||"Open DeepSeek Harness Desktop once to initialize its profile, then fully quit it before running dsh plugin --profile desktop.".into())
}

fn run_plugin(
    home: &Path,
    profile: &str,
    args: &[String],
    out: &mut impl Write,
    err: &mut impl Write,
) -> Result<(), ExemptionError> {
    let dir = profile_dir(home, profile)?;
    let manifest = dir.join("package.json");
    if profile == "desktop" {
        initialized_desktop(&manifest)?;
    }
    let request = command(args)?;
    if matches!(request, Command::Change { allow: true, .. }) {
        writeln!(err,"dsh: warning: allowing incompatible plugin versions can break the application or corrupt data. Approval applies only to the exact package and DSH versions.").map_err(|e|e.to_string())?;
    }
    if profile != "desktop" {
        fs::create_dir_all(&dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    with_file_lock(
        &manifest,
        LockOptions {
            wait: Some(Duration::from_secs(120)),
            ..Default::default()
        },
        || {
            if profile == "desktop" {
                initialized_desktop(&manifest)?;
            } else if !manifest.exists() {
                let defaults = official_bundles();
                init_profile(
                    &dir,
                    profile,
                    defaults
                        .profile_templates
                        .get(profile)
                        .map_or(&defaults.default_profile_bundles, |template| {
                            &template.bundles
                        }),
                )?;
            }
            match request {
                Command::List => {
                    let policy = read_profile(&dir);
                    for warning in policy.warnings {
                        writeln!(err, "dsh: warning: {warning}").map_err(|e| e.to_string())?;
                    }
                    serde_json::to_writer_pretty(&mut *out, &policy.exemptions)
                        .map_err(|e| e.to_string())?;
                    writeln!(out).map_err(|e| ExemptionError::Message(e.to_string()))
                }
                Command::Change {
                    package,
                    runtime,
                    allow,
                    accept_risk,
                } => {
                    set_version_exemption(&dir, package, runtime, allow, accept_risk)?;
                    writeln!(
                        out,
                        "dsh: {} {package} for DSH {runtime}",
                        if allow { "allowed" } else { "revoked" }
                    )
                    .map_err(|e| ExemptionError::Message(e.to_string()))
                }
            }
        },
    )
}

fn launcher_home() -> Result<PathBuf, String> {
    let os_home = env::home_dir().ok_or("cannot resolve the home directory")?;
    let configured = env::var_os("DSH_HOME").map(PathBuf::from);
    resolve_home(&os_home, None, configured.as_deref())
}

pub fn entry(desktop_carrier: bool) -> std::process::ExitCode {
    use crate::launcher_args::{parse, Invocation};
    let args: Vec<String> = env::args_os()
        .skip(1)
        .map(|s| s.to_string_lossy().into_owned())
        .collect();
    // Profile boot owns stdout for its protocol across threads, so it runs
    // before this entry takes the process-wide stdout lock.
    if let Ok(Invocation::Profile {
        profile,
        template,
        patches,
        args: rest,
    }) = parse(&args, desktop_carrier)
    {
        return crate::sdk_cli::entry(profile, template, &patches, rest);
    }
    let mut out = io::stdout().lock();
    let mut err = io::stderr().lock();
    let result = parse(&args, desktop_carrier).and_then(|invocation| match invocation {
        Invocation::Help(help) => out.write_all(help.as_bytes()).map_err(|e| e.to_string()),
        Invocation::Version => writeln!(out, "{}", runtime_version()?).map_err(|e| e.to_string()),
        Invocation::Plugin { profile, args } => {
            run_plugin(&launcher_home()?, profile, args, &mut out, &mut err)
                .map_err(|e| format!("dsh: {}: {e}", e.name()))
        }
        Invocation::Dump {
            profile,
            template,
            patches,
            default_only,
        } => crate::config_dump::run(
            &launcher_home()?,
            profile,
            default_only,
            template,
            &patches,
            &mut out,
            &mut err,
        ),
        Invocation::Schema { .. } => Err("dsh: schema discovery has not been ported".into()),
        Invocation::Profile { .. } => Err("dsh: profile boot has not been ported".into()),
    });
    match result {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(err, "{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
