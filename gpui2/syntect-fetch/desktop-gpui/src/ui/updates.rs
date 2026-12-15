//! The update checks, the ordinary update prompt and the blocking mandatory
//! screen (original main.ts `openUpdatePrompt`, mandatory-update-window.ts,
//! renderer/mandatory-update.js) over `crate::update` and the toolkit-free
//! `crate::model::update`. The state is app-wide ([`UpdateCenter`] inside
//! `ShellApp`); every window re-renders when it changes.
//!
//! Downloading and installing a release are not part of this slice: the
//! Download action reports a download failure (see handoff/gpui.md).
use crate::model::update::{
    self, Action, AfterCheck, CopyOutcome, Dialog, MandatoryScreen, MandatoryView, Navigation, Opening, Operation, PolicyState, UpdateState,
};
use crate::ui::app::ShellApp;
use crate::ui::theme;
use crate::update::{Sources, feed, policy};
use gpui::{AnyElement, App, AsyncApp, ClipboardItem, IntoElement, PromptLevel, Role, Window, div, prelude::*, px, rgb};
use std::sync::Arc;

/// Why Download cannot run here.
pub const DOWNLOAD_UNAVAILABLE: &str = "Downloading updates is not available in this build";

#[derive(Default)]
pub struct UpdateCenter {
    pub sources: Option<Arc<Sources>>,
    pub state: UpdateState,
    pub policy: PolicyState,
    /// The screen's own fields of `MandatoryUpdateView`.
    pub error: Option<String>,
    pub navigation: Option<(Navigation, Option<CopyOutcome>)>,
    /// An action of the mandatory screen is running.
    pub busy: bool,
    /// The screen's local failure line (`localError`).
    pub local_error: Option<String>,
    /// Consecutive policy failures (backoff).
    pub failures: u32,
    /// A prompt is open (`promptOperation`).
    pub prompting: bool,
    /// The policy timer generation (a newer check replaces the timer).
    timer: u64,
}

impl UpdateCenter {
    pub fn mandatory(&self) -> bool {
        self.policy.blocking
    }

    pub fn view(&self) -> MandatoryView {
        MandatoryView {
            policy: self.policy.clone(),
            update: self.state.clone(),
            error: self.error.clone(),
            confirmation: None,
            deferred: false,
            restart: None,
            navigation: self.navigation,
        }
    }

    pub fn screen(&self, locale: &ported_runtime::desktop_locale::DesktopLocale) -> MandatoryScreen {
        update::mandatory_screen(&self.view(), self.busy, self.local_error.as_deref(), locale.messages)
    }
}

fn center(cx: &mut App) -> &mut UpdateCenter {
    &mut cx.global_mut::<ShellApp>().updates
}

fn changed(cx: &mut App) {
    cx.refresh_windows();
}

/// Resolve the sources, then the startup checks (policy first, as the
/// original's `automaticCheck` after `reconcileBackend`).
pub fn start(cx: &mut App) {
    let (host, home, locale) = {
        let app = cx.global::<ShellApp>();
        (app.host.clone(), app.options.home.clone(), app.locale.id)
    };
    let paths = crate::host::ShellHost::paths(&home);
    let resolve = host.background(async move { Sources::resolve(&paths.resources, &paths.data, locale) });
    cx.spawn(async move |cx| {
        let Ok(sources) = resolve.await else { return };
        for error in &sources.errors {
            eprintln!("desktop updates: {error}");
        }
        let sources = Arc::new(sources);
        cx.update(|cx| {
            // Sources installed meanwhile (tests) win.
            if center(cx).sources.is_some() {
                return;
            }
            center(cx).sources = Some(sources);
            check_policy("startup", cx);
            check_feed(cx);
        });
    })
    .detach();
}

/// Install a source set directly (tests).
pub fn set_sources(sources: Sources, cx: &mut App) {
    center(cx).sources = Some(Arc::new(sources));
}

fn channel(cx: &App) -> String {
    cx.global::<ShellApp>().updates.sources.as_ref().and_then(|sources| sources.feed.as_ref().map(|feed| feed.channel.clone())).unwrap_or_else(|| "nightly".into())
}

/// One policy check (`DesktopMandatoryUpdatePolicy.check`), then the next
/// periodic one after the interval (with backoff and jitter).
pub fn check_policy(scenario: &'static str, cx: &mut App) {
    let Some(sources) = center(cx).sources.clone() else { return };
    if sources.policy.is_none() {
        return;
    }
    let channel = channel(cx);
    let host = cx.global::<ShellApp>().host.clone();
    let started = {
        let center = center(cx);
        center.policy.checking = true;
        center.timer += 1;
        center.timer
    };
    changed(cx);
    let checked = {
        let sources = sources.clone();
        host.background(async move { sources.policy.as_ref().expect("checked above").check(&channel, scenario).await })
    };
    cx.spawn(async move |cx| {
        let answer = checked.await.unwrap_or(Err(update::PolicyError::Unavailable));
        let next = cx.update(|cx| {
            // A newer check started meanwhile: its answer decides (an older
            // "no force" must not clear a block a later check established).
            if center(cx).timer != started {
                return None;
            }
            let was_blocking = center(cx).policy.blocking;
            let center = center(cx);
            center.failures = if answer.is_ok() { 0 } else { center.failures + 1 };
            center.policy = policy::settle(&center.policy, answer);
            center.policy.checking = false;
            let blocking = center.policy.blocking;
            let failures = center.failures;
            let generation = center.timer;
            changed(cx);
            if blocking && !was_blocking {
                crate::ui::app::focus_primary(cx);
            }
            Some((failures, generation))
        });
        let Some((failures, generation)) = next else { return };
        let Some(delay) = sources.policy.as_ref().map(|policy| policy.config.next_delay(failures, jitter())) else { return };
        cx.background_executor().timer(delay).await;
        cx.update(|cx| {
            if center(cx).timer == generation && !cx.global::<ShellApp>().quitting() {
                check_policy("periodic", cx);
            }
        });
    })
    .detach();
}

/// A jitter sample in [0, 1) without a random crate.
fn jitter() -> f64 {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    f64::from(nanos % 1_000_000) / 1_000_000.0
}

/// One feed check; its answer becomes the update state.
pub fn check_feed(cx: &mut App) {
    if let Some(check) = feed_check(cx) {
        check.detach();
    }
}

fn feed_check(cx: &mut App) -> Option<gpui::Task<()>> {
    let sources = center(cx).sources.clone()?;
    sources.feed.as_ref()?;
    if matches!(center(cx).state.phase, update::Phase::Checking | update::Phase::Downloading | update::Phase::Verifying | update::Phase::Installing) {
        return None;
    }
    center(cx).state = UpdateState::checking();
    changed(cx);
    let host = cx.global::<ShellApp>().host.clone();
    let checked = host.background(async move { feed::check(sources.feed.as_ref().expect("checked above")).await });
    Some(cx.spawn(async move |cx| {
        let answer = checked.await.and_then(|answer| answer);
        cx.update(|cx| {
            center(cx).state = match answer {
                Ok(Some(version)) => UpdateState::available(version),
                Ok(None) => UpdateState::default(),
                Err(message) => UpdateState::failed(Operation::Check, message),
            };
            changed(cx);
        });
    }))
}

/// Show one message box on the main (or welcome) window; the button index.
async fn show(dialog: Dialog, cx: &mut AsyncApp) -> Option<usize> {
    let answer = cx.update(|cx| {
        let app = cx.global::<ShellApp>();
        let window = app.main.map(|main| *main).or(app.welcome.map(|welcome| *welcome))?;
        window
            .update(cx, |_, window, cx| {
                let level = if dialog.error { PromptLevel::Critical } else { PromptLevel::Info };
                let detail = (!dialog.detail.is_empty()).then_some(dialog.detail.as_str());
                let buttons: Vec<&str> = dialog.buttons.iter().map(String::as_str).collect();
                window.prompt(level, &format!("{}\n\n{}", dialog.title, dialog.message), detail, &buttons, cx)
            })
            .ok()
    })?;
    answer.await.ok()
}

/// `openUpdatePrompt(manual)`: the indicator's click and "Check for Updates…".
pub fn open_prompt(manual: bool, cx: &mut App) {
    if center(cx).prompting {
        return;
    }
    let m = cx.global::<ShellApp>().locale.messages;
    let opening = {
        let center = center(cx);
        update::opening(&center.state, manual, center.mandatory(), m)
    };
    match opening {
        Opening::FocusMandatory => {
            crate::ui::app::focus_primary(cx);
            if manual {
                check_policy("manual", cx);
                check_feed(cx);
            }
        }
        Opening::Show(dialog) => {
            center(cx).prompting = true;
            cx.spawn(async move |cx| {
                show(dialog, cx).await;
                cx.update(|cx| center(cx).prompting = false);
            })
            .detach();
        }
        // The original also shows a "Checking for updates…" box meanwhile;
        // GPUI cannot dismiss a native box it opened, so the check runs
        // without it and only its outcome is shown.
        Opening::Check { checking: _ } => {
            center(cx).prompting = true;
            let check = feed_check(cx);
            cx.spawn(async move |cx| {
                if let Some(check) = check {
                    check.await;
                }
                decide(manual, cx).await;
                cx.update(|cx| center(cx).prompting = false);
            })
            .detach();
        }
        Opening::Decide => {
            center(cx).prompting = true;
            cx.spawn(async move |cx| {
                decide(manual, cx).await;
                cx.update(|cx| center(cx).prompting = false);
            })
            .detach();
        }
    }
}

async fn decide(manual: bool, cx: &mut AsyncApp) {
    let after = cx.update(|cx| {
        let app = cx.global::<ShellApp>();
        let version = desktop_core::client_metadata::desktop_client_version().unwrap_or("0.0.0");
        update::after_check(&app.updates.state, manual, app.updates.mandatory(), version, cfg!(windows), app.locale.messages)
    });
    match after {
        AfterCheck::Nothing => {}
        AfterCheck::FocusMandatory => cx.update(crate::ui::app::focus_primary),
        AfterCheck::Show(dialog) => {
            show(dialog, cx).await;
        }
        AfterCheck::Offer { dialog, version } => {
            if show(dialog, cx).await == Some(0) {
                download(version, cx).await;
            }
        }
        AfterCheck::Download(version) => download(version, cx).await,
        AfterCheck::Install { dialog, .. } => {
            show(dialog, cx).await;
        }
    }
}

/// The download step of this slice: it reports that downloads are not available.
async fn download(version: String, cx: &mut AsyncApp) {
    let failure = cx.update(|cx| {
        let state = UpdateState { version: Some(version), ..UpdateState::failed(Operation::Download, DOWNLOAD_UNAVAILABLE) };
        center(cx).state = state.clone();
        changed(cx);
        update::failure_dialog(&state, cx.global::<ShellApp>().locale.messages)
    });
    if !cx.update(|cx| center(cx).mandatory()) {
        show(failure, cx).await;
    }
}

/// A mandatory screen action (`MandatoryUpdateAction`).
pub fn act(action: Action, cx: &mut App) {
    if !center(cx).mandatory() {
        return;
    }
    match action {
        Action::Page => {
            let page = center(cx).policy.page.clone();
            if let Some(page) = page {
                cx.open_url(&page);
                let copy = center(cx).navigation.and_then(|(_, copy)| copy);
                center(cx).navigation = Some((Navigation::Requested, copy));
            }
        }
        Action::Copy => {
            let page = center(cx).policy.page.clone();
            if let Some(page) = page {
                cx.write_to_clipboard(ClipboardItem::new_string(page));
                let opened = center(cx).navigation.map_or(Navigation::Requested, |(page, _)| page);
                center(cx).navigation = Some((opened, Some(CopyOutcome::Copied)));
            }
        }
        Action::Refresh => {
            center(cx).local_error = None;
            center(cx).error = None;
            check_policy("manual", cx);
            check_feed(cx);
        }
        Action::Download => {
            if center(cx).busy {
                return;
            }
            center(cx).busy = true;
            let version = center(cx).state.version.clone().unwrap_or_default();
            cx.spawn(async move |cx| {
                download(version, cx).await;
                cx.update(|cx| {
                    center(cx).busy = false;
                    changed(cx);
                });
            })
            .detach();
        }
        Action::Install | Action::Later => {}
    }
    changed(cx);
}

/// The blocking screen over a window's content, when a mandatory update is in force.
pub fn render_mandatory(_window: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let app = cx.global::<ShellApp>();
    if !app.updates.mandatory() {
        return None;
    }
    let screen = app.updates.screen(&app.locale);
    let button = |id: &'static str, label: String, action: Action, primary: bool, disabled: bool| {
        let element = div()
            .id(id)
            .role(Role::Button)
            .aria_label(label.clone())
            .px_4()
            .py_2()
            .rounded(px(8.))
            .child(label);
        let element = if primary { element.bg(rgb(0x0f1115)).text_color(rgb(0xffffff)) } else { element.border_1().border_color(theme::border()) };
        if disabled {
            element.opacity(0.45)
        } else {
            element.cursor_pointer().on_click(move |_, _, cx| act(action, cx))
        }
    };
    let mut actions = div().flex().gap_2().mt_4();
    if let Some((label, action)) = screen.primary.clone() {
        actions = actions.child(button("mandatory-update", label, action, true, screen.primary_disabled));
    }
    if let Some(label) = screen.refresh.clone() {
        actions = actions.child(button("mandatory-refresh", label, Action::Refresh, false, screen.refresh_disabled));
    }
    if let Some(label) = screen.page.clone() {
        actions = actions.child(button("mandatory-page", label, Action::Page, false, false));
    }
    if let Some(label) = screen.later.clone() {
        actions = actions.child(button("mandatory-later", label, Action::Later, false, false));
    }
    let fallback = screen.fallback.clone().map(|fallback| {
        div()
            .mt_3()
            .flex()
            .flex_col()
            .gap_1()
            .text_size(px(13.))
            .child(div().flex().gap_2().items_center().child(fallback.message).child(button("mandatory-copy", fallback.copy, Action::Copy, false, false)))
            .child(div().id("updates-status-1").role(Role::Status).child(fallback.copy_message))
            .children(fallback.address.map(|(label, address)| div().child(label).child(div().text_color(theme::muted()).child(address))))
    });
    let card = div()
        .id("mandatory-update")
        .role(Role::AlertDialog)
        .aria_label(screen.title.clone())
        .w(px(460.))
        .p_6()
        .rounded(px(14.))
        .bg(theme::panel())
        .shadow_lg()
        .flex()
        .flex_col()
        .gap_2()
        .child(div().id("updates-heading-2").role(Role::Heading).text_size(px(20.)).child(screen.title.clone()))
        .child(div().text_color(theme::muted()).child(screen.detail.clone()))
        .children((!screen.version.is_empty()).then(|| div().child(screen.version.clone())))
        .children((!screen.status.is_empty()).then(|| div().id("updates-status-3").role(Role::Status).child(screen.status.clone())))
        .children(screen.progress.map(|percent| {
            div().h(px(6.)).w_full().rounded(px(3.)).bg(theme::border()).child(div().h_full().rounded(px(3.)).bg(theme::accent()).w(gpui::relative((percent / 100.0).clamp(0.0, 1.0) as f32)))
        }))
        .children(screen.error.clone().map(|error| div().id("updates-alert-4").role(Role::Alert).text_color(theme::danger()).child(error)))
        .children(screen.technical_details.clone().map(|details| div().text_size(px(12.)).text_color(theme::muted()).child(details)))
        .child(actions)
        .children(fallback);
    Some(
        div()
            .id("mandatory-mask")
            .absolute()
            .inset_0()
            .bg(gpui::rgba(0x0000_0066))
            .flex()
            .items_center()
            .justify_center()
            // The screen blocks the window: no click reaches what is under it.
            .occlude()
            .child(card)
            .into_any_element(),
    )
}

/// The status indicator's line (`None`: nothing to show).
pub fn indicator(cx: &App) -> Option<String> {
    let app = cx.global::<ShellApp>();
    update::indicator(&app.updates.state, app.locale.messages)
}
