// Generated from the pinned system Documents resolver.
pub const PRODUCT_DIRECTORY: &str = "deepseek-harness";
pub fn lookup(platform: &str) -> Option<(&'static str, &'static [&'static str])> {
    match platform {
        "darwin" => Some(("osascript", &["-e", "POSIX path of (path to documents folder from user domain without folder creation)"])),
        "win32" => Some(("powershell.exe", &["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new($false); [Environment]::GetFolderPath([Environment+SpecialFolder]::MyDocuments, [Environment+SpecialFolderOption]::DoNotVerify)"])),
        "linux" => Some(("xdg-user-dir", &["DOCUMENTS"])),
        _ => None,
    }
}
