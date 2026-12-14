//! The GPUI views: session list, transcript, composer, webview island.
//!
//! How the two executors meet (thread policy): GPUI owns the main thread and
//! its foreground executor; the runtime owns the `dsh-host` thread. Views
//! never touch Host state. A view calls a [`SpikeHost`] method, which posts a
//! job to the host mailbox and returns a future; the view awaits it inside
//! `cx.spawn` (GPUI's foreground executor), then updates itself with
//! `this.update`. Live frames arrive through an unbounded channel the host
//! thread fills; a `cx.spawn` task drains it. Neither side blocks the other.
use crate::composer::{Composer, ComposerEvent};
use crate::host::SpikeHost;
use crate::island::Island;
use crate::model::{SessionRow, Transcript};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, IntoElement, Render, SharedString, Subscription, Task, Window,
    div, prelude::*, px, rgb,
};
use std::sync::Arc;

pub struct Shell {
    host: Arc<SpikeHost>,
    home: std::path::PathBuf,
    pub sessions: Vec<SessionRow>,
    pub selected: Option<String>,
    pub transcript: Transcript,
    pub composer: Entity<Composer>,
    pub status: SharedString,
    island: Option<Island>,
    follow: Option<Task<()>>,
    focus: FocusHandle,
    next_request: u64,
    /// A Session is being created for the first prompt(s).
    creating: bool,
    /// Prompts waiting for that Session.
    queued: Vec<String>,
    _subscriptions: Vec<Subscription>,
}

impl Shell {
    /// `island`: mount the wry webview island (needs a real platform window).
    /// `mount`: mount the desktop root first (loopback model), then list.
    pub fn new(
        host: Arc<SpikeHost>,
        home: std::path::PathBuf,
        island: bool,
        mount: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let composer = cx.new(Composer::new);
        let subscription = cx.subscribe_in(&composer, window, |this, _, event: &ComposerEvent, window, cx| match event {
            ComposerEvent::Submit(text) => this.send(text.clone(), window, cx),
        });
        let island = if island {
            match Island::mount(window, host.clone(), cx) {
                Ok(island) => Some(island),
                Err(error) => {
                    eprintln!("webview island: {error}");
                    None
                }
            }
        } else {
            None
        };
        window.focus(&composer.focus_handle(cx), cx);
        let mut shell = Self {
            host,
            home,
            sessions: Vec::new(),
            selected: None,
            transcript: Transcript::default(),
            composer,
            status: "".into(),
            island,
            follow: None,
            focus: cx.focus_handle(),
            next_request: 0,
            creating: false,
            queued: Vec::new(),
            _subscriptions: vec![subscription],
        };
        if mount {
            let (host, home) = (shell.host.clone(), shell.home.clone());
            cx.spawn(async move |this, cx| {
                let mounted = host.mount(home, true).await;
                this.update(cx, |this, cx| {
                    match mounted {
                        Ok(facts) => {
                            crate::timing::mark("root mounted");
                            if !facts.root_errors.is_empty() {
                                this.status = format!("root rows failed: {:?}", facts.root_errors).into();
                            }
                            this.refresh(cx);
                            if let Some(text) = crate::timing::AUTO_PROMPT.get() {
                                this.send_text(text.clone(), cx);
                            }
                        }
                        Err(error) => this.status = format!("mount failed: {error}").into(),
                    }
                    cx.notify();
                })
                .ok();
            })
            .detach();
        } else {
            shell.refresh(cx);
        }
        shell
    }

    /// `session/list` through the Session host's unary route.
    pub fn refresh(&mut self, cx: &mut Context<Self>) {
        let host = self.host.clone();
        cx.spawn(async move |this, cx| {
            let listed = host.call("session/list".into(), "{}".into()).await;
            this.update(cx, |this, cx| {
                match listed.and_then(|packet| crate::model::session_rows(&packet)) {
                    Ok(rows) => {
                        this.sessions = rows;
                        crate::timing::mark("session list shown");
                        if crate::timing::EXIT_WHEN_READY.load(std::sync::atomic::Ordering::Relaxed) {
                            cx.quit();
                        }
                    }
                    Err(error) => this.status = format!("list failed: {error}").into(),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Show one Session: follow its log and assistant stream live.
    pub fn select(&mut self, id: String, cx: &mut Context<Self>) {
        if self.selected.as_deref() == Some(id.as_str()) {
            return;
        }
        self.selected = Some(id.clone());
        self.transcript = Transcript::default();
        let host = self.host.clone();
        // Dropping the previous task drops its receiver: the host-side pump ends.
        self.follow = Some(cx.spawn(async move |this, cx| {
            let mut frames = match host.follow(id).await {
                Ok(frames) => frames,
                Err(error) => {
                    this.update(cx, |this, cx| {
                        this.status = format!("follow failed: {error}").into();
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            while let Some(frame) = frames.recv().await {
                let alive = this.update(cx, |this, cx| {
                    let settled = match frame.and_then(|frame| this.transcript.apply(&frame)) {
                        Ok(settled) => settled,
                        Err(error) => {
                            this.status = format!("stream failed: {error}").into();
                            false
                        }
                    };
                    if settled {
                        // The Agent leaves `running` just after its message
                        // commits: list now and once more shortly after.
                        // (Step 3: follow `session/control` list deltas instead.)
                        this.refresh(cx);
                        cx.spawn(async move |this, cx| {
                            cx.background_executor().timer(std::time::Duration::from_millis(300)).await;
                            this.update(cx, |this, cx| this.refresh(cx)).ok();
                        })
                        .detach();
                    }
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        }));
        cx.notify();
    }

    /// Composer Enter: prompt the selected Session, creating one first if none is selected.
    fn send(&mut self, text: String, _window: &mut Window, cx: &mut Context<Self>) {
        self.send_text(text, cx);
    }

    /// Prompt the selected Session; with none selected, create one first.
    /// Prompts sent while that creation is in flight wait for it (one
    /// Session, prompts in order).
    fn send_text(&mut self, text: String, cx: &mut Context<Self>) {
        if let Some(id) = self.selected.clone() {
            self.prompt(id, text, cx);
            return;
        }
        self.queued.push(text);
        if self.creating {
            return;
        }
        self.creating = true;
        let (host, cwd) = (self.host.clone(), self.home.join("project"));
        cx.spawn(async move |this, cx| {
            let created = host.create_session(cwd).await;
            this.update(cx, |this, cx| {
                this.creating = false;
                let queued = std::mem::take(&mut this.queued);
                match created {
                    Ok(id) => {
                        this.select(id.clone(), cx);
                        this.refresh(cx);
                        for text in queued {
                            this.prompt(id.clone(), text, cx);
                        }
                    }
                    Err(error) => {
                        this.status = format!("create failed: {error}").into();
                        cx.notify();
                    }
                }
            })
            .ok();
        })
        .detach();
    }

    fn prompt(&mut self, id: String, text: String, cx: &mut Context<Self>) {
        self.next_request += 1;
        let request_id = format!("gpui-{}-{}", std::process::id(), self.next_request);
        let host = self.host.clone();
        cx.spawn(async move |this, cx| {
            let sent = host.prompt(id, request_id, text).await;
            this.update(cx, |this, cx| {
                this.status = match sent {
                    Ok(()) => "".into(),
                    Err(error) => format!("prompt failed: {error}").into(),
                };
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn new_session(&mut self, cx: &mut Context<Self>) {
        let (host, cwd) = (self.host.clone(), self.home.join("project"));
        cx.spawn(async move |this, cx| {
            let created = host.create_session(cwd).await;
            this.update(cx, |this, cx| match created {
                Ok(id) => {
                    this.select(id, cx);
                    this.refresh(cx);
                }
                Err(error) => {
                    this.status = format!("create failed: {error}").into();
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }
}

impl Focusable for Shell {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::timing::first_frame(cx);
        let list = div()
            .id("session-list")
            .role(gpui::Role::List)
            .aria_label("Sessions")
            .flex()
            .flex_col()
            .w(px(240.))
            .h_full()
            .overflow_y_scroll()
            .bg(rgb(0x1f2330))
            .text_color(rgb(0xd8dee9))
            .child(
                div()
                    .id("new-session")
                    .role(gpui::Role::Button)
                    .aria_label("New session")
                    .m_2()
                    .p_2()
                    .bg(rgb(0x3b4252))
                    .rounded_md()
                    .cursor_pointer()
                    .child("+ New session")
                    .on_click(cx.listener(|this, _, _, cx| this.new_session(cx))),
            )
            .children(self.sessions.iter().enumerate().map(|(index, row)| {
                let id = row.id.clone();
                let selected = self.selected.as_deref() == Some(row.id.as_str());
                div()
                    .id(("session", index))
                    .role(gpui::Role::ListItem)
                    .aria_label(SharedString::from(row.label()))
                    .aria_selected(selected)
                    .px_2()
                    .py_1()
                    .cursor_pointer()
                    .when(selected, |row| row.bg(rgb(0x434c5e)))
                    .child(row.label())
                    .on_click(cx.listener(move |this, _, _, cx| this.select(id.clone(), cx)))
            }));
        let transcript = div()
            .id("transcript")
            .role(gpui::Role::Log)
            .aria_label("Transcript")
            .flex()
            .flex_col()
            .flex_1()
            .gap_2()
            .p_3()
            .overflow_y_scroll()
            .children(self.transcript.entries.iter().enumerate().map(|(index, entry)| {
                let text = SharedString::from(format!("{}: {}", entry.role, entry.text));
                div()
                    .id(("entry", index))
                    .role(gpui::Role::Paragraph)
                    .aria_label(text.clone())
                    .p_2()
                    .rounded_md()
                    .bg(if entry.role == "user" { rgb(0xe5e9f0) } else { rgb(0xf5f5f5) })
                    .child(text)
            }))
            .when_some(self.transcript.streaming.clone(), |list, text| {
                list.child(div().p_2().italic().child(SharedString::from(format!("assistant (streaming): {text}"))))
            });
        let main = div()
            .flex()
            .flex_col()
            .flex_1()
            .h_full()
            .bg(rgb(0xffffff))
            .text_color(rgb(0x2e3440))
            .child(transcript)
            .child(div().text_sm().text_color(rgb(0xbf616a)).px_3().child(self.status.clone()))
            .child(div().p_2().child(self.composer.clone()));
        let mut root = div().id("shell").size_full().flex().flex_row().child(list).child(main);
        if let Some(island) = &self.island {
            root = root.child(div().w(px(320.)).h_full().child(island.element()));
        }
        root
    }
}
