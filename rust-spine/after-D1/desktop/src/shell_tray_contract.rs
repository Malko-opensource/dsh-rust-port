// Generated from the pinned desktop menu, close notice and dictionaries.
#[derive(Clone, Copy)]
pub enum Close { Ignore, Focus, Hide, Ask }
pub const CLOSE: [Close;16] = [Close::Ask, Close::Ignore, Close::Focus, Close::Ignore, Close::Hide, Close::Ignore, Close::Focus, Close::Ignore, Close::Hide, Close::Ignore, Close::Focus, Close::Ignore, Close::Hide, Close::Ignore, Close::Focus, Close::Ignore];
pub const LEGACY_PRODUCT: &str = "DeepSeek Harness";
pub const MARKER: &str = "background-close-confirmed";
pub const ACCEPT: i32 = 0;
pub const CANCEL: i32 = -1;
#[derive(Clone, Copy, serde::Serialize)]
pub struct Copy { pub id: &'static str, pub title: &'static str, pub open: &'static str, pub quit: &'static str, pub message: &'static str, pub confirm: &'static str, pub close: &'static str }
pub const LANGUAGES: &[Copy] = &[
    Copy { id: "en", title: ported_runtime::desktop_locale::EN.aboutProduct, open: ported_runtime::desktop_locale::EN.openApplication, quit: ported_runtime::desktop_locale::EN.quitApplication, message: ported_runtime::desktop_locale::EN.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::EN.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::EN.updateClose },
    Copy { id: "zh-CN", title: ported_runtime::desktop_locale::ZH.aboutProduct, open: ported_runtime::desktop_locale::ZH.openApplication, quit: ported_runtime::desktop_locale::ZH.quitApplication, message: ported_runtime::desktop_locale::ZH.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::ZH.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::ZH.updateClose },
    Copy { id: "ja", title: ported_runtime::desktop_locale::JA.aboutProduct, open: ported_runtime::desktop_locale::JA.openApplication, quit: ported_runtime::desktop_locale::JA.quitApplication, message: ported_runtime::desktop_locale::JA.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::JA.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::JA.updateClose },
    Copy { id: "es", title: ported_runtime::desktop_locale::ES.aboutProduct, open: ported_runtime::desktop_locale::ES.openApplication, quit: ported_runtime::desktop_locale::ES.quitApplication, message: ported_runtime::desktop_locale::ES.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::ES.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::ES.updateClose },
    Copy { id: "fr", title: ported_runtime::desktop_locale::FR.aboutProduct, open: ported_runtime::desktop_locale::FR.openApplication, quit: ported_runtime::desktop_locale::FR.quitApplication, message: ported_runtime::desktop_locale::FR.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::FR.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::FR.updateClose },
    Copy { id: "de", title: ported_runtime::desktop_locale::DE.aboutProduct, open: ported_runtime::desktop_locale::DE.openApplication, quit: ported_runtime::desktop_locale::DE.quitApplication, message: ported_runtime::desktop_locale::DE.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::DE.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::DE.updateClose },
    Copy { id: "ru", title: ported_runtime::desktop_locale::RU.aboutProduct, open: ported_runtime::desktop_locale::RU.openApplication, quit: ported_runtime::desktop_locale::RU.quitApplication, message: ported_runtime::desktop_locale::RU.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::RU.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::RU.updateClose },
    Copy { id: "pt", title: ported_runtime::desktop_locale::PT.aboutProduct, open: ported_runtime::desktop_locale::PT.openApplication, quit: ported_runtime::desktop_locale::PT.quitApplication, message: ported_runtime::desktop_locale::PT.backgroundNoticeBody, confirm: ported_runtime::desktop_locale::PT.backgroundNoticeConfirm, close: ported_runtime::desktop_locale::PT.updateClose },
];
