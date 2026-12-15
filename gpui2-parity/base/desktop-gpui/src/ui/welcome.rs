//! The welcome window (original renderer/welcome.html + WelcomePage.tsx)
//! over [`WelcomeFlow`]. Saving a key or "Set up later" enters the
//! workspace through the app (`app::enter_workspace`).
use crate::host::ShellHost;
use crate::model::welcome::{Attempt, Button, ButtonId, Effect, Page, WelcomeFlow};
use crate::ui::text_input::{TextInput, TextInputEvent};
use crate::ui::theme;
use gpui::{
    Context, Entity, FocusHandle, Focusable, IntoElement, Render, Role, Subscription, Task, Window, div, prelude::*, px, rgb,
};
use ported_runtime::desktop_locale::DesktopLocale;
use std::{sync::Arc, time::Duration};

/// The welcome window's size (the original's Windows welcome window).
pub const SIZE: (f32, f32) = (600., 700.);

pub struct Welcome {
    host: Arc<ShellHost>,
    pub locale: DesktopLocale,
    pub flow: WelcomeFlow,
    pub key: Entity<TextInput>,
    focus: FocusHandle,
    tasks: Vec<Task<()>>,
    _subscriptions: Vec<Subscription>,
}

impl Welcome {
    pub fn new(host: Arc<ShellHost>, locale: DesktopLocale, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let m = locale.messages;
        let key = cx.new(|cx| TextInput::new(m.welcomeKeyPlaceholder, m.welcomeKeyPlaceholder, cx).masked());
        let subscription = cx.subscribe_in(&key, window, |this, _, event: &TextInputEvent, window, cx| match event {
            TextInputEvent::Changed(text) => {
                this.flow.edit(text.clone());
                cx.notify();
            }
            TextInputEvent::Submit(_) => this.press(ButtonId::SaveKey, window, cx),
            TextInputEvent::Cancel => {}
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        window.set_window_title(m.welcomeTitle);
        Self { host, locale, flow: WelcomeFlow::default(), key, focus, tasks: Vec::new(), _subscriptions: vec![subscription] }
    }

    /// A button of the current page (also what clicks call).
    pub fn press(&mut self, id: ButtonId, window: &mut Window, cx: &mut Context<Self>) {
        let enabled = self.flow.buttons(self.locale.messages).iter().any(|button| button.id == id && !button.disabled);
        if !enabled {
            return;
        }
        let effect = match id {
            ButtonId::SignIn | ButtonId::AuthRetry => self.flow.sign_in(),
            ButtonId::ApiKey | ButtonId::AuthApiKey => self.flow.open_key(),
            ButtonId::SaveKey => self.flow.save(),
            ButtonId::SkipKey => self.flow.skip(),
            ButtonId::BackToLogin => {
                self.flow.back();
                self.key.update(cx, |key, cx| key.clear(window, cx));
                window.focus(&self.focus, cx);
                Effect::Nothing
            }
            ButtonId::AuthCancel => self.flow.cancel(),
            ButtonId::AuthCopy => self.flow.copy_link(),
            ButtonId::AuthLoading => Effect::Nothing,
        };
        self.run(effect, window, cx);
        cx.notify();
    }

    fn run(&mut self, effect: Effect, window: &mut Window, cx: &mut Context<Self>) {
        match effect {
            Effect::Nothing => {}
            Effect::FocusInput => {
                let handle = self.key.focus_handle(cx);
                window.focus(&handle, cx);
            }
            Effect::Save(value) => {
                let saved = self.host.save_api_key(value);
                self.tasks.push(cx.spawn_in(window, async move |this, cx| {
                    let ok = saved.await.unwrap_or(false);
                    this.update_in(cx, |this, window, cx| {
                        this.flow.saved(ok);
                        if ok {
                            this.key.update(cx, |key, cx| key.clear(window, cx));
                            crate::ui::app::enter_workspace(cx);
                        }
                        cx.notify();
                    })
                    .ok();
                }));
            }
            Effect::Skip => {
                self.flow.skipped(true);
                crate::ui::app::enter_workspace(cx);
            }
            // The Tauri port's welcome has no account sign-in service yet
            // (desktop/src/welcome_flow.rs `Action::Start`): the start fails
            // and the page offers retry and the API key, as the original does
            // when `startSignIn` rejects.
            Effect::StartSignIn(revision) => {
                self.flow.sign_in_answered(revision, Err(()));
            }
            Effect::Cancel { revision, .. } => {
                let view = self.host.account_view();
                self.tasks.push(cx.spawn(async move |this, cx| {
                    let answer = view.await.map(|view| Attempt::from_view(&view)).map_err(drop);
                    this.update(cx, |this, cx| {
                        this.flow.cancel_answered(revision, answer);
                        cx.notify();
                    })
                    .ok();
                }));
            }
            Effect::CopyLink(id) => {
                // No sign-in link exists without the sign-in service.
                self.flow.copy_answered(&id, false);
                self.tasks.push(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(Duration::from_secs(2)).await;
                    this.update(cx, |this, cx| {
                        this.flow.copy_feedback_done();
                        cx.notify();
                    })
                    .ok();
                }));
            }
        }
    }

    fn render_button(&self, button: Button, cx: &mut Context<Self>) -> gpui::AnyElement {
        let id = button.id;
        let element = div()
            .id(format!("welcome-{id:?}"))
            .role(Role::Button)
            .aria_label(button.label)
            .w_full()
            .h(px(44.))
            .flex()
            .items_center()
            .justify_center()
            .rounded(px(12.))
            .text_size(px(15.))
            .child(button.label);
        let element = if button.primary {
            element.bg(rgb(0x0f1115)).text_color(rgb(0xffffff))
        } else if id == ButtonId::BackToLogin {
            element.text_color(theme::muted())
        } else {
            element.bg(rgb(0xffffff)).border_1().border_color(rgb(0xd5d8dc)).text_color(rgb(0x0f1115))
        };
        if button.disabled {
            element.opacity(0.45).into_any_element()
        } else {
            element
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, window, cx| this.press(id, window, cx)))
                .into_any_element()
        }
    }
}

impl Focusable for Welcome {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Welcome {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let m = self.locale.messages;
        let flow = &self.flow;
        let heading = match flow.page {
            Page::Entry => div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .id("welcome-heading-1").role(Role::Heading)
                        .text_size(px(26.))
                        .child(format!("{}{}{}", m.welcomeTaglineBefore, m.welcomeTaglineBrand, m.welcomeTaglineAfter)),
                )
                .child(div().text_color(theme::muted()).child(m.welcomeDescription)),
            Page::Key => {
                let error = flow.error.map(|error| error.text(m));
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .w_full()
                    .child(div().id("welcome-heading-2").role(Role::Heading).text_size(px(22.)).child(m.welcomeKeyTitle))
                    .child(div().text_color(theme::muted()).child(m.welcomeKeyDescription))
                    .child(div().mt_3().rounded(px(10.)).border_1().border_color(rgb(0xd5d8dc)).overflow_hidden().child(self.key.clone()))
                    .children(error.map(|error| div().id("welcome-alert-3").role(Role::Alert).text_color(theme::danger()).text_size(px(13.)).child(error)))
            }
            Page::Account => div()
                .flex()
                .flex_col()
                .items_center()
                .gap_2()
                .child(div().id("welcome-heading-4").role(Role::Heading).text_size(px(22.)).child(flow.account_title(m)))
                .children(flow.account_description(m).map(|text| div().text_color(theme::muted()).child(text))),
        };
        let buttons = flow.buttons(m);
        div()
            .id("welcome")
            .key_context("Welcome")
            .track_focus(&self.focus)
            .role(Role::Main)
            .aria_label(m.welcomeTitle)
            .size_full()
            .bg(rgb(0xf7f8fa))
            .text_color(theme::TEXT)
            .flex()
            .flex_col()
            .items_center()
            .px(px(56.))
            .pt(px(120.))
            .pb(px(40.))
            .child(
                div()
                    .id("welcome-image-5").role(Role::Image)
                    .aria_label(m.welcomeBrand)
                    .text_size(px(34.))
                    .font_weight(gpui::FontWeight::BOLD)
                    .child(m.welcomeBrand),
            )
            .child(div().mt(px(36.)).w_full().flex().flex_col().items_center().child(heading))
            .child(div().flex_1())
            .child(div().w_full().flex().flex_col().gap_3().children(buttons.into_iter().map(|button| self.render_button(button, cx))))
            .relative()
            .children(cx.try_global::<crate::ui::app::ShellApp>().is_some().then(|| crate::ui::updates::render_mandatory(window, cx)).flatten())
    }
}
