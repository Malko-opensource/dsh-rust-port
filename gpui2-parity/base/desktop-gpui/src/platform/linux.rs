//! Linux windowing for webview islands (gpui-migration.md section 11).
//!
//! wry's inline island (`build_as_child`) is X11-only, and a GTK widget can
//! never join GPUI's own Wayland surface. So when islands are enabled and the
//! session offers XWayland (`WAYLAND_DISPLAY` and `DISPLAY` both set), GPUI
//! starts on its X11 backend and GTK is forced to X11 too (option A); on a
//! Wayland-only session, or with "Prefer native Wayland", GPUI stays on
//! Wayland and islands open detached in their own GTK windows (option B).
//! WebKitGTK also needs GLib's main context pumped on the UI thread: GPUI's
//! calloop loop has no hook for foreign sources, so [`GlibPump`] iterates it
//! from a foreground timer while an island exists.
//!
//! The choice ([`choose`]) is plain data and is tested on every OS; the GTK
//! and GLib calls compile only on Linux.

/// The display variables the choice reads.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DisplayEnv {
    pub wayland_display: bool,
    pub x11_display: bool,
}

impl DisplayEnv {
    pub fn detect() -> Self {
        let set = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
        Self { wayland_display: set("WAYLAND_DISPLAY"), x11_display: set("DISPLAY") }
    }
}

/// The settings that weigh in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IslandSettings {
    /// Web islands are enabled (default on).
    pub islands: bool,
    /// "Prefer native Wayland (web views open in separate windows)".
    pub prefer_native_wayland: bool,
}

impl Default for IslandSettings {
    fn default() -> Self {
        Self { islands: true, prefer_native_wayland: false }
    }
}

/// Which display server GPUI connects to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Backend {
    /// GPUI's default: Wayland first, then X11, else headless.
    Default,
    /// Force X11 (XWayland on a Wayland session).
    X11,
}

/// How webview islands present.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IslandPresentation {
    /// A child view inside the GPUI window (wry `build_as_child`).
    Inline,
    /// A top-level GTK window parented through xdg-foreign (wry `build_gtk`).
    Detached,
    /// No display server at all.
    Unavailable,
}

/// The startup choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Windowing {
    pub backend: Backend,
    /// `gdk::set_allowed_backends("x11")` before `gtk::init` (wry's X11
    /// downcast panics otherwise).
    pub gtk_x11: bool,
    pub islands: IslandPresentation,
}

/// Decide the backend before `Application::run` (section 11, recommendation 1-2).
pub fn choose(env: &DisplayEnv, settings: IslandSettings) -> Windowing {
    match (env.wayland_display, env.x11_display) {
        (_, true) if !env.wayland_display => {
            Windowing { backend: Backend::Default, gtk_x11: true, islands: IslandPresentation::Inline }
        }
        (true, true) if settings.islands && !settings.prefer_native_wayland => {
            Windowing { backend: Backend::X11, gtk_x11: true, islands: IslandPresentation::Inline }
        }
        (true, _) => Windowing { backend: Backend::Default, gtk_x11: false, islands: IslandPresentation::Detached },
        _ => Windowing { backend: Backend::Default, gtk_x11: false, islands: IslandPresentation::Unavailable },
    }
}

/// The GPUI application for a choice.
#[cfg(target_os = "linux")]
pub fn application(windowing: Windowing) -> gpui::Application {
    use gpui::{GraphicalEnvironment, WindowingModes, WindowingRequest};
    match windowing.backend {
        Backend::Default => gpui_platform::application(),
        Backend::X11 => {
            let mut environment = GraphicalEnvironment::detect();
            // Without a Wayland socket to try first, GPUI connects to X11.
            environment.wayland_display = None;
            gpui_platform::linux(WindowingModes::X11 | WindowingModes::HEADLESS)
                .with_windowing(WindowingRequest::Windowed(environment))
        }
    }
}

/// Prepare GTK for an island (once, on the UI thread, before the first one).
#[cfg(target_os = "linux")]
pub fn init_gtk(windowing: Windowing) -> Result<(), String> {
    if windowing.gtk_x11 {
        gdk::set_allowed_backends("x11");
    }
    gtk::init().map_err(|error| error.to_string())
}

/// Pumps GLib's default main context from GPUI's foreground executor while
/// it is alive (drop it when the last island closes).
#[cfg(target_os = "linux")]
pub struct GlibPump {
    _task: gpui::Task<()>,
}

#[cfg(target_os = "linux")]
impl GlibPump {
    /// Iterate GLib about once a frame; each turn drains what is ready
    /// without blocking GPUI's loop.
    pub fn start(cx: &gpui::App) -> Self {
        let executor = cx.background_executor().clone();
        let task = cx.spawn(async move |_| {
            loop {
                let context = glib::MainContext::default();
                while context.iteration(false) {}
                executor.timer(std::time::Duration::from_millis(16)).await;
            }
        });
        Self { _task: task }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(wayland: bool, x11: bool) -> DisplayEnv {
        DisplayEnv { wayland_display: wayland, x11_display: x11 }
    }

    #[test]
    fn xwayland_hosts_inline_islands_by_default() {
        let choice = choose(&env(true, true), IslandSettings::default());
        assert_eq!(choice, Windowing { backend: Backend::X11, gtk_x11: true, islands: IslandPresentation::Inline });
    }

    #[test]
    fn plain_x11_changes_nothing_but_gtk() {
        let choice = choose(&env(false, true), IslandSettings::default());
        assert_eq!(choice, Windowing { backend: Backend::Default, gtk_x11: true, islands: IslandPresentation::Inline });
    }

    #[test]
    fn native_wayland_detaches_islands() {
        let preferred = IslandSettings { islands: true, prefer_native_wayland: true };
        for (choice_env, settings) in [(env(true, false), IslandSettings::default()), (env(true, true), preferred)] {
            let choice = choose(&choice_env, settings);
            assert_eq!(choice.backend, Backend::Default);
            assert!(!choice.gtk_x11);
            assert_eq!(choice.islands, IslandPresentation::Detached);
        }
        // Islands off: no reason to leave native Wayland.
        let off = IslandSettings { islands: false, prefer_native_wayland: false };
        assert_eq!(choose(&env(true, true), off).backend, Backend::Default);
    }

    #[test]
    fn no_display_server_has_no_islands() {
        assert_eq!(choose(&env(false, false), IslandSettings::default()).islands, IslandPresentation::Unavailable);
    }
}
