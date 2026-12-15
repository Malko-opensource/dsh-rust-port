//! Deep links and later launches (original apps/desktop/src/main.ts:
//! `setAsDefaultProtocolClient('dsh')`, `open-url`, `claimDesktopSingleInstance`
//! and `focusPrimaryWindow`). Toolkit-free.
//!
//! - macOS hands a `dsh:` link to the running app (`open-url`); only the two
//!   spellings of `dsh://open` bring the app forward, anything else is
//!   ignored.
//! - Windows and Linux start a new process with the link in its arguments;
//!   the single-instance owner hears a later launch and focuses, whatever
//!   the arguments were (Electron's `second-instance` handler ignores argv).

/// The URL scheme the packaged app registers (electron-builder `protocols`).
pub const SCHEME: &str = "dsh";

/// The only links the original acts on.
pub const OPEN_LINKS: [&str; 2] = ["dsh://open", "dsh://open/"];

/// Registration opt-in for unpackaged builds (`DSH_DESKTOP_DEV_APP=1`).
pub const DEVELOPMENT_FLAG: &str = "DSH_DESKTOP_DEV_APP";

/// What the shell does with an activation.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// `focusPrimaryWindow()`.
    Focus,
    /// Nothing.
    Ignore,
}

/// A link the OS delivered to the running app (macOS `open-url`).
pub fn route_url(url: &str) -> Route {
    if OPEN_LINKS.contains(&url) { Route::Focus } else { Route::Ignore }
}

/// Several links at once (`application:openURLs:`): one focus at most.
pub fn route_urls(urls: &[String]) -> Route {
    if urls.iter().any(|url| route_url(url) == Route::Focus) { Route::Focus } else { Route::Ignore }
}

/// A later launch of the app (its arguments, without the program path).
pub fn route_launch(_args: &[String]) -> Route {
    Route::Focus
}

/// Whether this build registers the scheme with the OS (original:
/// `app.isPackaged || DSH_DESKTOP_DEV_APP === '1'`).
pub fn registers(packaged: bool, development_flag: Option<&str>) -> bool {
    packaged || development_flag == Some("1")
}

/// The Windows registry values that point `scheme:` links at `exe`
/// (Electron's `setAsDefaultProtocolClient`): (subkey under HKCU, value
/// name or the default value, data).
pub fn windows_registration(scheme: &str, exe: &str) -> Vec<(String, Option<&'static str>, String)> {
    let root = format!("Software\\Classes\\{scheme}");
    vec![
        (root.clone(), None, format!("URL:{scheme}")),
        (root.clone(), Some("URL Protocol"), String::new()),
        (format!("{root}\\shell\\open\\command"), None, format!("\"{exe}\" \"%1\"")),
    ]
}

/// What exists when a focus request arrives.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Windows {
    pub quitting: bool,
    /// A mandatory update blocks the app.
    pub mandatory: bool,
    pub welcome: bool,
    pub main: bool,
    /// The main window shows the workspace (not a startup or sign-out state).
    pub entered_workspace: bool,
}

/// Which window a focus request raises (`focusPrimaryWindow`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusTarget {
    Nothing,
    Mandatory,
    Welcome,
    Main,
    /// No window: create the main one.
    CreateMain,
}

pub fn focus_target(windows: Windows) -> FocusTarget {
    if windows.quitting {
        return FocusTarget::Nothing;
    }
    if windows.mandatory {
        return FocusTarget::Mandatory;
    }
    if windows.welcome {
        return FocusTarget::Welcome;
    }
    if !windows.main {
        return FocusTarget::CreateMain;
    }
    // Startup and sign-out select the visible window before activation may reveal the workspace.
    if !windows.entered_workspace {
        return FocusTarget::Nothing;
    }
    FocusTarget::Main
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_open_link_focuses() {
        // main.ts: `if (url === 'dsh://open' || url === 'dsh://open/') focusPrimaryWindow()`.
        assert_eq!(route_url("dsh://open"), Route::Focus);
        assert_eq!(route_url("dsh://open/"), Route::Focus);
        for other in ["dsh://open?tab=1", "dsh://other", "DSH://open", "dsh://open//", "dsh:open", "https://open"] {
            assert_eq!(route_url(other), Route::Ignore, "{other}");
        }
        assert_eq!(route_urls(&["dsh://x".into(), "dsh://open".into()]), Route::Focus);
        assert_eq!(route_urls(&["dsh://x".into()]), Route::Ignore);
        assert_eq!(route_urls(&[]), Route::Ignore);
    }

    #[test]
    fn the_bundle_declares_the_scheme_and_names_the_binary() {
        let plist = include_str!("../../macos/Info.plist");
        let schemes = plist.split("<key>CFBundleURLSchemes</key>").nth(1).expect("a URL type");
        let first = schemes.split("<string>").nth(1).and_then(|rest| rest.split("</string>").next());
        assert_eq!(first, Some(SCHEME));
        assert!(plist.contains("<key>CFBundleExecutable</key>\n\t<string>dsh-desktop-gpui</string>"));
        // bundle.sh substitutes exactly this line for a test scheme.
        assert_eq!(plist.matches("<string>dsh</string>").count(), 1);
    }

    #[test]
    fn a_later_launch_always_focuses() {
        // single-instance.ts: `application.on('second-instance', focusOwner)` (argv unused).
        assert_eq!(route_launch(&[]), Route::Focus);
        assert_eq!(route_launch(&["dsh://other".into()]), Route::Focus);
    }

    #[test]
    fn registration_follows_packaging_or_the_development_flag() {
        assert!(registers(true, None));
        assert!(registers(false, Some("1")));
        assert!(!registers(false, Some("true")));
        assert!(!registers(false, None));
    }

    #[test]
    fn windows_registration_points_the_scheme_at_the_executable() {
        let entries = windows_registration(SCHEME, r"C:\Program Files\DSH\dsh.exe");
        assert_eq!(
            entries,
            vec![
                (r"Software\Classes\dsh".to_owned(), None, "URL:dsh".to_owned()),
                (r"Software\Classes\dsh".to_owned(), Some("URL Protocol"), String::new()),
                (r"Software\Classes\dsh\shell\open\command".to_owned(), None, r#""C:\Program Files\DSH\dsh.exe" "%1""#.to_owned()),
            ]
        );
    }

    #[test]
    fn focus_prefers_mandatory_then_welcome_then_main() {
        let base = Windows { main: true, entered_workspace: true, ..Default::default() };
        assert_eq!(focus_target(base), FocusTarget::Main);
        assert_eq!(focus_target(Windows { quitting: true, mandatory: true, ..base }), FocusTarget::Nothing);
        assert_eq!(focus_target(Windows { mandatory: true, welcome: true, ..base }), FocusTarget::Mandatory);
        assert_eq!(focus_target(Windows { welcome: true, ..base }), FocusTarget::Welcome);
        assert_eq!(focus_target(Windows { main: false, ..Default::default() }), FocusTarget::CreateMain);
        assert_eq!(focus_target(Windows { entered_workspace: false, ..base }), FocusTarget::Nothing);
    }
}
