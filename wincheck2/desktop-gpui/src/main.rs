//! `dsh-desktop-gpui [--home DIR] [--loopback]`
//!
//! Opens the GPUI shell over the desktop profile under DIR (default: the
//! profile `$DSH_HOME` or `~/.dsh` names, as the Tauri shell resolves it).
//! `--loopback` registers the scripted loopback model (no network model).
//! A second launch on the same profile hands its arguments to the first and
//! exits.
use desktop_gpui::{
    host::{MountOptions, ShellHost},
    platform::single_instance::{self, Instance},
    ui::app::{self, AppOptions},
};

fn main() {
    let raw: Vec<String> = std::env::args().skip(1).collect();
    let mut args = raw.iter();
    let mut home: Option<std::path::PathBuf> = None;
    let mut mount = MountOptions::default();
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--home" => home = Some(args.next().expect("--home DIR").into()),
            "--loopback" => mount.loopback = true,
            // Anything else (deep links, file paths) is for the running shell.
            _ => {}
        }
    }
    let os_home = std::env::home_dir().expect("a home directory");
    let env_home = std::env::var_os("DSH_HOME").map(std::path::PathBuf::from);
    let home = match home {
        Some(home) => home,
        None => ported_runtime::home_paths::resolve_home(&os_home, None, env_home.as_deref()).unwrap_or_else(|error| {
            eprintln!("The profile directory is invalid: {error}");
            std::process::exit(2)
        }),
    };
    std::fs::create_dir_all(&home).expect("the profile directory");
    let home = dunce::canonicalize(&home).expect("the profile directory");
    // The Host's plugins read `$DSH_HOME` from the process environment.
    // SAFETY: no other thread exists yet.
    unsafe { std::env::set_var("DSH_HOME", &home) };
    // One shell per profile.
    let instance = match single_instance::acquire(&ShellHost::paths(&home).data, &raw) {
        Ok(Instance::Primary(primary)) => Some(primary),
        Ok(Instance::Secondary) => return,
        Err(error) => {
            eprintln!("Single-instance check failed ({error}); starting anyway");
            None
        }
    };
    let host = ShellHost::start().expect("the shell runtime");
    app::run(AppOptions { home, mount }, host, instance);
}
