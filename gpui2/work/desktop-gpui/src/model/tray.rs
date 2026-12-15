//! The Windows tray and the one-time background notice (original
//! apps/desktop/src/tray.ts and background-notice.ts). Toolkit-free.
//!
//! The original creates a tray only on Windows, for the whole run: a click
//! opens the main window, the menu has Open, a separator and Quit (the same
//! quit as every other entry). Closing the main window hides it on every
//! platform; on Windows the first hide asks once ("still running in the
//! tray") and records the acknowledgement in a marker file. macOS and Linux
//! have no tray (a later launch or the Dock brings the window back).
use ported_runtime::desktop_locale::DesktopLocale;
use std::path::{Path, PathBuf};

/// Whether this platform shows a tray (`process.platform === 'win32'`).
pub const PLATFORM_HAS_TRAY: bool = cfg!(windows);

/// The marker file under the shell's data directory (`background-close-confirmed`).
pub const MARKER: &str = "background-close-confirmed";

/// A tray menu entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Item {
    Command { command: Command, label: String },
    Separator,
}

/// What a tray entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Show and focus the primary window (`focusPrimaryWindow`).
    Open,
    /// Quit through the shell's quit sequence (`app.quit()`).
    Quit,
}

/// The tray's tooltip and menu in a locale (`DesktopTray.relabel`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrayMenu {
    pub tooltip: String,
    pub items: Vec<Item>,
}

pub fn menu(locale: &DesktopLocale) -> TrayMenu {
    let messages = locale.messages;
    TrayMenu {
        tooltip: messages.aboutProduct.to_owned(),
        items: vec![
            Item::Command { command: Command::Open, label: messages.openApplication.to_owned() },
            Item::Separator,
            Item::Command { command: Command::Quit, label: messages.quitApplication.to_owned() },
        ],
    }
}

/// A click on the icon itself opens the window.
pub const CLICK: Command = Command::Open;

/// The notice dialog's copy (an info box with one button).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoticeCopy {
    pub title: String,
    pub message: String,
    pub confirm: String,
}

pub fn notice_copy(locale: &DesktopLocale) -> NoticeCopy {
    let messages = locale.messages;
    NoticeCopy {
        title: messages.aboutProduct.to_owned(),
        message: messages.backgroundNoticeBody.to_owned(),
        confirm: messages.backgroundNoticeConfirm.to_owned(),
    }
}

/// What a close request does (`DesktopBackgroundNotice.close`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseStep {
    /// Hide the window now.
    Hide,
    /// Show the notice; hide after [`BackgroundNotice::answered`] says so.
    Ask,
    /// A notice is already open: bring it forward.
    FocusNotice,
    /// Shutting down: nothing.
    Nothing,
}

/// The one-time notice before the first hide. Only an explicit
/// acknowledgement permits the first hide; a cancelled prompt asks again.
#[derive(Debug)]
pub struct BackgroundNotice {
    marker: PathBuf,
    acknowledged: bool,
    pending: bool,
    disposed: bool,
}

impl BackgroundNotice {
    pub fn new(data: &Path) -> Self {
        Self { marker: data.join(MARKER), acknowledged: false, pending: false, disposed: false }
    }

    pub fn close(&mut self) -> CloseStep {
        if self.disposed {
            return CloseStep::Nothing;
        }
        if self.pending {
            return CloseStep::FocusNotice;
        }
        if self.acknowledged || self.marker.exists() {
            return CloseStep::Hide;
        }
        self.pending = true;
        CloseStep::Ask
    }

    /// The notice's answer: `Some(0)` is the confirm button, anything else
    /// (dismissed, failed) a cancel. Returns whether to hide now.
    pub fn answered(&mut self, response: Option<i32>) -> bool {
        self.pending = false;
        if self.disposed || response != Some(0) {
            return false;
        }
        self.acknowledged = true;
        // Recorded for later runs; a failed write only means asking again next run.
        if let Some(parent) = self.marker.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(error) = std::fs::write(&self.marker, "") {
            eprintln!("desktop tray: could not record background confirmation: {error}");
        }
        true
    }

    /// Late answers after the quit began are ignored.
    pub fn dispose(&mut self) {
        self.disposed = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ported_runtime::desktop_locale;

    #[test]
    fn the_menu_is_open_separator_quit_in_the_locale() {
        let en = menu(&desktop_locale::resolve("en"));
        assert_eq!(en.tooltip, "DeepSeek Harness");
        assert_eq!(
            en.items,
            vec![
                Item::Command { command: Command::Open, label: "Open DeepSeek Harness".into() },
                Item::Separator,
                Item::Command { command: Command::Quit, label: "Quit DeepSeek Harness".into() },
            ]
        );
        let zh = menu(&desktop_locale::resolve("zh-CN"));
        assert_eq!(zh.tooltip, desktop_locale::ZH.aboutProduct);
        assert_eq!(zh.items[0], Item::Command { command: Command::Open, label: desktop_locale::ZH.openApplication.into() });
        assert_eq!(CLICK, Command::Open);
        assert_eq!(PLATFORM_HAS_TRAY, cfg!(windows));
    }

    #[test]
    fn the_first_hide_asks_once_and_is_remembered() {
        let dir = tempfile::tempdir().unwrap();
        let mut notice = BackgroundNotice::new(dir.path());
        assert_eq!(notice.close(), CloseStep::Ask);
        // A second close while the notice is open focuses it.
        assert_eq!(notice.close(), CloseStep::FocusNotice);
        // Dismissed: no hide, and the next close asks again.
        assert!(!notice.answered(None));
        assert!(!dir.path().join(MARKER).exists());
        assert_eq!(notice.close(), CloseStep::Ask);
        assert!(notice.answered(Some(0)));
        assert!(dir.path().join(MARKER).exists());
        assert_eq!(notice.close(), CloseStep::Hide);
        // A later run reads the marker.
        let mut later = BackgroundNotice::new(dir.path());
        assert_eq!(later.close(), CloseStep::Hide);
        later.dispose();
        assert_eq!(later.close(), CloseStep::Nothing);
    }

    #[test]
    fn an_answer_after_shutdown_does_not_hide() {
        let dir = tempfile::tempdir().unwrap();
        let mut notice = BackgroundNotice::new(dir.path());
        assert_eq!(notice.close(), CloseStep::Ask);
        notice.dispose();
        assert!(!notice.answered(Some(0)));
        assert!(!dir.path().join(MARKER).exists());
    }

    #[test]
    fn the_notice_copy_comes_from_the_locale() {
        let copy = notice_copy(&desktop_locale::resolve("en"));
        assert_eq!(copy.title, desktop_locale::EN.aboutProduct);
        assert_eq!(copy.message, desktop_locale::EN.backgroundNoticeBody);
        assert_eq!(copy.confirm, desktop_locale::EN.backgroundNoticeConfirm);
    }
}
