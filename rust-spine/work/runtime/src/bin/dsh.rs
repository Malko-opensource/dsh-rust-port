#[path = "dsh/installed_bin.rs"]
mod installed_bin;

fn main() -> std::process::ExitCode {
    // The Windows ACL runner (`--sandbox-acl-runner`) runs before any other init.
    if let Some(code) = ported_runtime::plugins::permissions::windows_acl::runner::dispatch() {
        std::process::exit(code);
    }
    installed_bin::run()
}
