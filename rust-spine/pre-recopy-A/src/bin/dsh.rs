#[path = "dsh/installed_bin.rs"]
mod installed_bin;

fn main() -> std::process::ExitCode {
    installed_bin::run()
}
