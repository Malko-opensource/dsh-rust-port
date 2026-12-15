//! One Session's conversation in the dock: the transcript (live from
//! `session/follow`), the composer (send and stop through desktop_sessions,
//! the read-only model seat) and the approval card that takes the
//! composer's place while the Host waits for an answer.
//!
//! The logic lives in toolkit-free models: [`Transcript`] (frame folding),
//! [`tool_card`] (cards), [`markdown`] (blocks), [`composer`] (submit
//! machine, primary action), [`approval`] (pending requests) and
//! [`ScrollFollow`] (tail pinning). This view wires them to GPUI.
use crate::host::ShellHost;
use crate::model::{
    approval::{self, Answer, Desk},
    composer::{self, BarFacts, Effect, Primary, Settled, SubmitMachine},
    highlight,
    markdown,
    scroll_follow::{Metrics, ScrollFollow, TRANSCRIPT_THRESHOLD},
    tool_card::{self, RowState},
    transcript::{self, Row, Transcript},
};
use crate::ui::{markdown_view, text_input::{TextInput, TextInputEvent}, theme};
use gpui::{
    AnyElement, App, Context, Entity, EventEmitter, FocusHandle, Focusable, FontWeight, IntoElement, KeyBinding, Render, Role,
    ScrollHandle, ScrollEvent, SharedString, Subscription, Task, Window, div, prelude::*, px,
};
use serde_json::Value;
use std::{collections::HashSet, sync::Arc};

gpui::actions!(dsh_conversation, [AllowApproval, RejectApproval]);

/// The approval card's keys (context `ApprovalCard`, deeper than the
/// Shell's Escape): Enter allows once, Escape rejects.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("enter", AllowApproval, Some("ApprovalCard")),
        KeyBinding::new("escape", RejectApproval, Some("ApprovalCard")),
    ]);
}

/// The window's pending approvals, shared by every conversation.
#[derive(Default)]
pub struct Approvals {
    pub desk: Desk,
    /// The window's listener generation (see `ShellHost::approvals`).
    pub generation: u64,
}

impl EventEmitter<()> for Approvals {}

/// Copy of this slice (`en`).
pub mod copy {
    pub const TRANSCRIPT: &str = "Transcript";
    pub const PROMPT: &str = "Prompt";
    pub const THINK: &str = "Think";
    pub const RUNNING: &str = "Running";
    pub const MODEL: &str = "Model";
    pub const INPUT: &str = "IN";
    pub const OUTPUT: &str = "OUT";
    pub const EARLIER: &str = "Earlier messages are not shown.";
}

pub struct Conversation {
    host: Arc<ShellHost>,
    pub session_id: String,
    pub transcript: Transcript,
    pub composer: Entity<TextInput>,
    pub machine: SubmitMachine,
    /// A stop request is in flight.
    pub stopping: bool,
    /// The last error or information notice.
    pub notice: Option<(bool, String)>,
    pub follow: ScrollFollow,
    pub scroll: ScrollHandle,
    /// A reader gesture moved the transcript since the last sample.
    reader_moved: bool,
    /// Rows the reader opened (reasoning, tool cards), by row key.
    pub expanded: HashSet<String>,
    approvals: Entity<Approvals>,
    /// `session/modelCatalog` (the read-only model seat's names).
    pub catalog: Option<Value>,
    /// The Session left the Host.
    pub removed: bool,
    /// The follow stream failed or ended.
    pub stream_error: Option<String>,
    card_focus: FocusHandle,
    focused_card: Option<u64>,
    stream: Option<Task<()>>,
    /// Request tasks this view owns (dropped with it); each removes itself.
    tasks: std::collections::HashMap<u64, Task<()>>,
    next_task: u64,
    _subscriptions: Vec<Subscription>,
}

impl Conversation {
    pub fn new(
        host: Arc<ShellHost>,
        session_id: String,
        approvals: Entity<Approvals>,
        catalog: Option<Value>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let composer = cx.new(|cx| TextInput::new(copy::PROMPT, composer::copy::PLACEHOLDER, cx).multiline());
        let input = cx.subscribe_in(&composer, window, |this, _, event: &TextInputEvent, window, cx| match event {
            TextInputEvent::Submit(text) => this.submit(text.clone(), window, cx),
            TextInputEvent::Changed(_) => cx.notify(),
            TextInputEvent::Cancel => {}
        });
        let pending = cx.observe_in(&approvals, window, |this, _, window, cx| this.approvals_changed(window, cx));
        let mut conversation = Conversation {
            host,
            transcript: Transcript::new(session_id.clone()),
            session_id,
            composer,
            machine: SubmitMachine::default(),
            stopping: false,
            notice: None,
            follow: ScrollFollow::new(true, TRANSCRIPT_THRESHOLD),
            scroll: ScrollHandle::new(),
            reader_moved: false,
            expanded: HashSet::new(),
            approvals,
            catalog,
            removed: false,
            stream_error: None,
            card_focus: cx.focus_handle(),
            focused_card: None,
            stream: None,
            tasks: Default::default(),
            next_task: 0,
            _subscriptions: vec![input, pending],
        };
        conversation.open(cx);
        conversation.follow_highlights(cx);
        conversation.approvals_changed(window, cx);
        conversation
    }

    /// Re-render when the highlight thread publishes code-block colours
    /// (blocks render plain until theirs arrive).
    fn follow_highlights(&mut self, cx: &mut Context<Self>) {
        let mut updates = highlight::updates();
        let id = self.next_task;
        self.next_task += 1;
        self.tasks.insert(id, cx.spawn(async move |this, cx| {
            while updates.changed().await.is_ok() {
                if this.update(cx, |_, cx| cx.notify()).is_err() {
                    break;
                }
            }
        }));
    }

    /// Follow the Session: snapshot, then live frames.
    fn open(&mut self, cx: &mut Context<Self>) {
        let host = self.host.clone();
        let session = self.session_id.clone();
        self.stream = Some(cx.spawn(async move |this, cx| {
            let frames = host.follow(session).await;
            let mut frames = match frames {
                Ok(frames) => frames,
                Err(error) => {
                    this.update(cx, |this, cx| {
                        this.stream_error = Some(error);
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            while let Some(frame) = frames.recv().await {
                let alive = this.update(cx, |this, cx| match frame {
                    Ok(frame) => this.apply(&frame, cx),
                    Err(error) => {
                        this.stream_error = Some(error);
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    return;
                }
            }
        }));
    }

    /// One follow frame.
    pub fn apply(&mut self, frame: &str, cx: &mut Context<Self>) {
        match self.transcript.apply(frame) {
            Ok(true) => {
                if !self.transcript.running {
                    self.stopping = false;
                }
                self.content_changed();
                cx.notify();
            }
            Ok(false) => {}
            Err(error) => {
                self.notice = Some((true, error));
                cx.notify();
            }
        }
    }

    /// Content grew or changed: a following reader stays at the tail.
    fn content_changed(&mut self) {
        if self.follow.active() {
            self.scroll.scroll_to_bottom();
        }
    }

    pub fn set_catalog(&mut self, catalog: Option<Value>, cx: &mut Context<Self>) {
        self.catalog = catalog;
        cx.notify();
    }

    pub fn mark_removed(&mut self, cx: &mut Context<Self>) {
        self.removed = true;
        self.machine.release();
        cx.notify();
    }

    /// The pending approval this Session's composer shows.
    pub fn pending_approval(&self, cx: &App) -> Option<approval::Pending> {
        self.approvals.read(cx).desk.current(&self.session_id).cloned()
    }

    fn approvals_changed(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.pending_approval(cx).map(|pending| pending.request.key);
        if current != self.focused_card {
            self.focused_card = current;
            // The card takes the composer's place, and its keyboard focus.
            if current.is_some() && self.composer.focus_handle(cx).is_focused(window) {
                window.focus(&self.card_focus, cx);
            } else if current.is_none() && self.card_focus.is_focused(window) {
                window.focus(&self.composer.focus_handle(cx), cx);
            }
        }
        cx.notify();
    }

    /// The input bar's facts.
    pub fn bar_facts(&self, cx: &App) -> BarFacts {
        BarFacts {
            live: self.transcript.opened && self.stream_error.is_none(),
            removed: self.removed,
            blocked: self.pending_approval(cx).is_some(),
            running: self.transcript.running,
            empty: self.composer.read(cx).text().trim().is_empty(),
            sending: self.machine.sending(),
            stopping: self.stopping,
        }
    }

    pub fn bar(&self, cx: &App) -> composer::Bar {
        composer::bar(self.bar_facts(cx))
    }

    /// Enter or the send button.
    pub fn submit(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        let bar = self.bar(cx);
        if !bar.editable || text.trim().is_empty() {
            return;
        }
        for effect in self.machine.enter(&text) {
            let Effect::Send(attempt) = effect else { continue };
            let request_id = uuid::Uuid::new_v4().to_string();
            self.transcript.echo(&request_id, &attempt.draft);
            self.notice = None;
            // Own input lands at the tail.
            self.follow.set_following(true);
            self.content_changed();
            let host = self.host.clone();
            let session = self.session_id.clone();
            let id = self.next_task;
            self.next_task += 1;
            self.tasks.insert(id, cx.spawn_in(window, async move |this, cx| {
                let sent = host.prompt(session, request_id.clone(), attempt.draft.clone()).await;
                this.update_in(cx, |this, window, cx| {
                    let outcome = match &sent {
                        Ok(()) => Settled::Accepted(None),
                        Err(error) => Settled::Failed(error.clone()),
                    };
                    if sent.is_err() {
                        this.transcript.retire_echo(&request_id);
                    }
                    for effect in this.machine.settled(&attempt, outcome) {
                        match effect {
                            Effect::CommitDraft => this.composer.update(cx, |input, cx| input.clear(window, cx)),
                            Effect::Notice { error, text } => this.notice = Some((error, text)),
                            Effect::Send(_) => {}
                        }
                    }
                    this.release(id);
                    cx.notify();
                })
                .ok();
            }));
        }
        cx.notify();
    }

    /// The primary button.
    pub fn primary(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let bar = self.bar(cx);
        if bar.primary_disabled {
            return;
        }
        match bar.primary {
            Primary::Stop => self.stop(cx),
            Primary::Send => {
                let text = self.composer.read(cx).text().to_owned();
                self.submit(text, window, cx);
            }
        }
    }

    /// Stop the running turn (`session/cancel`).
    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if self.stopping || !self.transcript.running {
            return;
        }
        self.stopping = true;
        let host = self.host.clone();
        let session = self.session_id.clone();
        let id = self.next_task;
        self.next_task += 1;
        self.tasks.insert(id, cx.spawn(async move |this, cx| {
            let stopped = host.cancel(session).await;
            this.update(cx, |this, cx| {
                this.release(id);
                if let Err(error) = stopped {
                    this.stopping = false;
                    this.notice = Some((true, error));
                }
                cx.notify();
            })
            .ok();
        }));
        cx.notify();
    }

    /// Answer the pending approval (click or key).
    pub fn answer(&mut self, key: u64, answer: Answer, cx: &mut Context<Self>) {
        let host = self.host.clone();
        self.approvals.update(cx, |approvals, cx| {
            if !approvals.desk.answer(key) {
                return;
            }
            // Delivered or not, the request no longer waits on this card
            // (a failed delivery means the Host withdrew it).
            if let Err(error) = host.answer_approval(approvals.generation, key, answer) {
                eprintln!("approval answer not delivered: {error}");
            }
            approvals.desk.settled(key);
            cx.notify();
        });
    }

    /// A finished request task: forget it (detached, it is in its last poll).
    fn release(&mut self, id: u64) {
        if let Some(task) = self.tasks.remove(&id) {
            task.detach();
        }
    }

    /// Request tasks still running (tests).
    pub fn pending_tasks(&self) -> usize {
        self.tasks.len()
    }

    /// A bound key on the focused card (modified keys have no binding;
    /// a repeat finds the card locked).
    fn key(&mut self, request: u64, key: &str, cx: &mut Context<Self>) {
        let composing = self.composer.read(cx).marked().is_some();
        if let Some(answer) = approval::key_answer(key, false, false, composing) {
            self.answer(request, answer, cx);
        }
    }

    pub fn toggle(&mut self, key: &str, cx: &mut Context<Self>) {
        if !self.expanded.remove(key) {
            self.expanded.insert(key.to_owned());
        }
        cx.notify();
    }

    /// The read-only model seat's label: the Session's selection, else the
    /// catalog's default, by its display name.
    pub fn model_label(&self) -> Option<String> {
        let catalog = self.catalog.as_ref();
        let default = catalog.map(|catalog| &catalog["default"]);
        let model = self.transcript.model.model.clone().or_else(|| default.and_then(|d| d["model"].as_str()).map(str::to_owned))?;
        let name = catalog
            .and_then(|catalog| catalog["groups"].as_array())
            .into_iter()
            .flatten()
            .flat_map(|group| group["models"].as_array().into_iter().flatten())
            .find(|entry| entry["id"].as_str() == Some(model.as_str()))
            .and_then(|entry| entry["name"].as_str())
            .map(str::to_owned);
        Some(name.unwrap_or(model))
    }

    /// Sample the scroll position after a reader gesture (wheel).
    fn sample_scroll(&mut self) {
        let offset = self.scroll.offset();
        let max = self.scroll.max_offset();
        let bounds = self.scroll.bounds();
        let metrics = Metrics { top: -f32::from(offset.y), floor: f32::from(max.y).max(0.), height: f32::from(bounds.size.height) };
        let moved = std::mem::take(&mut self.reader_moved);
        self.follow.sample(metrics, Some(moved));
    }

    fn render_row(&self, row: &Row, cx: &mut Context<Self>) -> AnyElement {
        match row {
            Row::User { key, text, pending } => div()
                .id(SharedString::from(key.clone()))
                .flex()
                .flex_row()
                .justify_end()
                .child(
                    div()
                        .id(SharedString::from(format!("{key}.text")))
                        .role(Role::Paragraph)
                        .aria_label(SharedString::from(format!("You: {text}")))
                        .max_w(px(560.))
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .bg(theme::user_bubble())
                        .when(*pending, |bubble| bubble.opacity(0.6))
                        .child(SharedString::from(text.clone())),
                )
                .into_any_element(),
            Row::Text { key, markdown: source, .. } => div()
                .id(SharedString::from(key.clone()))
                .flex()
                .flex_col()
                .gap_2()
                .children(markdown_view::blocks(key, &markdown::parse(source)))
                .into_any_element(),
            Row::Reasoning { key, text, running } => {
                let open = self.expanded.contains(key);
                let summary = transcript::reasoning_summary(text, *running);
                let toggle_key = key.clone();
                div()
                    .id(SharedString::from(key.clone()))
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .id(SharedString::from(format!("{key}:toggle")))
                            .role(Role::Button)
                            .aria_label(SharedString::from(copy::THINK))
                            .aria_expanded(open)
                            .flex()
                            .flex_row()
                            .gap_2()
                            .cursor_pointer()
                            .text_color(theme::muted())
                            .child(div().child(if open { "▾" } else { "▸" }))
                            .child(div().font_weight(FontWeight::MEDIUM).child(copy::THINK))
                            .when(!open && !summary.is_empty(), |row| {
                                row.child(div().overflow_hidden().whitespace_nowrap().text_ellipsis().child(SharedString::from(summary)))
                            })
                            .when(*running, |row| row.child(div().child(copy::RUNNING)))
                            .on_click(cx.listener(move |this, _, _, cx| this.toggle(&toggle_key, cx))),
                    )
                    .when(open, |row| {
                        row.child(
                            div()
                                .pl_5()
                                .flex()
                                .flex_col()
                                .gap_2()
                                .text_color(theme::muted())
                                .children(markdown_view::blocks(key, &markdown::parse(transcript::reasoning_text(text)))),
                        )
                    })
                    .into_any_element()
            }
            Row::Tool { key, call_id } => self.render_tool(key, call_id, cx),
            Row::Notice { key, notice } => div()
                .id(SharedString::from(key.clone()))
                .role(Role::Status)
                .text_color(if matches!(notice, transcript::Notice::Stopped) { theme::muted() } else { theme::danger() })
                .child(SharedString::from(notice.text()))
                .into_any_element(),
            Row::Working { key } => div()
                .id(SharedString::from(key.clone()))
                .role(Role::Status)
                .aria_label(SharedString::from(copy::RUNNING))
                .text_color(theme::muted())
                .child(format!("{}…", copy::RUNNING))
                .into_any_element(),
        }
    }

    fn render_tool(&self, key: &str, call_id: &str, cx: &mut Context<Self>) -> AnyElement {
        let Some(state) = self.transcript.tool(call_id) else { return div().into_any_element() };
        let row = tool_card::tool_row(&state.name, call_id, &state.phase(), self.transcript.cwd.as_deref(), None);
        let waiting = self.transcript.awaiting_approval(call_id);
        let open = self.expanded.contains(key);
        let toggle_key = key.to_owned();
        let dot = match row.state {
            RowState::Preparing | RowState::Running => theme::running(),
            RowState::Ok => theme::muted(),
            RowState::Error => theme::danger(),
            RowState::Stopped => theme::muted(),
        };
        let status = if waiting { approval::copy::WAITING } else { row.state.label() };
        let section = |label: &'static str, text: String| {
            div()
                .flex()
                .flex_col()
                .gap_1()
                .child(div().text_size(px(11.)).text_color(theme::muted()).child(label))
                .child(
                    div()
                        .font_family(markdown_view::mono_family())
                        .text_size(px(12.))
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(theme::code_background())
                        .child(SharedString::from(text)),
                )
        };
        div()
            .id(SharedString::from(key.to_owned()))
            .flex()
            .flex_col()
            .rounded_md()
            .border_1()
            .border_color(theme::border())
            .child(
                div()
                    .id(SharedString::from(format!("{key}:toggle")))
                    .role(Role::Button)
                    .aria_label(SharedString::from(format!("{} {}", row.title, row.summary)))
                    .aria_description(SharedString::from(status))
                    .aria_expanded(open)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py_2()
                    .cursor_pointer()
                    .child(div().size(px(8.)).rounded_full().bg(dot).flex_none())
                    .child(div().font_weight(FontWeight::SEMIBOLD).flex_none().child(row.title))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .whitespace_nowrap()
                            .text_ellipsis()
                            .text_color(theme::muted())
                            .child(SharedString::from(row.summary.clone())),
                    )
                    .child(
                        div()
                            .flex_none()
                            .text_size(px(11.))
                            .text_color(if row.state == RowState::Error { theme::danger() } else { theme::muted() })
                            .child(status),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| this.toggle(&toggle_key, cx))),
            )
            .when_some(row.error_summary.clone().filter(|_| !open), |card, error| {
                card.child(div().px_3().pb_2().text_color(theme::danger()).child(SharedString::from(error)))
            })
            .when(open, |card| {
                card.child(
                    div()
                        .px_3()
                        .pb_2()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .when_some(row.body.clone(), |body, text| body.child(section(copy::INPUT, text)))
                        .when_some(row.output.clone(), |body, text| body.child(section(copy::OUTPUT, text))),
                )
            })
            .into_any_element()
    }

    fn render_approval(&self, pending: &approval::Pending, cx: &mut Context<Self>) -> AnyElement {
        let request = &pending.request;
        let key = request.key;
        let detail = request.call_id.as_deref().and_then(|call| {
            let state = self.transcript.tool(call)?;
            let row = tool_card::tool_row(&state.name, call, &state.phase(), self.transcript.cwd.as_deref(), None);
            Some(format!("{} · {}", row.title, row.summary))
        });
        let action = |id: &'static str, label: &'static str, primary: bool| {
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(label)
                .px_3()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(if primary { theme::accent() } else { theme::border() })
                .when(primary, |button| button.bg(theme::accent()).text_color(theme::SURFACE))
                .when(pending.answered, |button| button.opacity(0.5))
                .when(!pending.answered, |button| button.cursor_pointer())
                .child(label)
        };
        div()
            .id("approval-card")
            .key_context("ApprovalCard")
            .track_focus(&self.card_focus)
            .role(Role::Group)
            .aria_label(approval::copy::DETAIL)
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded_lg()
            .border_1()
            .border_color(theme::warning())
            .bg(theme::panel())
            .on_action(cx.listener(move |this, _: &AllowApproval, _, cx| this.key(key, "enter", cx)))
            .on_action(cx.listener(move |this, _: &RejectApproval, _, cx| this.key(key, "escape", cx)))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .text_size(px(11.))
                    .text_color(theme::muted())
                    .child(div().size(px(8.)).rounded_full().bg(if pending.answered { theme::running() } else { theme::warning() }))
                    .child(approval::copy::WAITING),
            )
            .child(div().font_weight(FontWeight::SEMIBOLD).child(SharedString::from(request.title(&["en"]))))
            .when_some(detail, |card, detail| {
                card.child(
                    div()
                        .font_family(markdown_view::mono_family())
                        .text_size(px(12.))
                        .px_2()
                        .py_1()
                        .rounded_sm()
                        .bg(theme::code_background())
                        .child(SharedString::from(detail)),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_end()
                    .gap_2()
                    .child(action("approval-reject", approval::copy::REJECT, false).on_click(cx.listener(move |this, _, _, cx| {
                        this.answer(key, Answer::Rejected, cx)
                    })))
                    .child(action("approval-allow", approval::copy::ALLOW_ONCE, true).on_click(cx.listener(move |this, _, _, cx| {
                        this.answer(key, Answer::AllowedOnce, cx)
                    }))),
            )
            .into_any_element()
    }

    fn render_composer(&self, cx: &mut Context<Self>) -> AnyElement {
        let bar = self.bar(cx);
        let model = self.model_label();
        let primary = |id: &'static str, label: &'static str, stop: bool, disabled: bool| {
            div()
                .id(id)
                .role(Role::Button)
                .aria_label(label)
                .size(px(30.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(if disabled { theme::hover() } else { theme::TEXT })
                .text_color(theme::SURFACE)
                .when(!disabled, |button| button.cursor_pointer())
                .child(if stop { "■" } else { "↑" })
        };
        div()
            .id("composer-card")
            .flex()
            .flex_col()
            .gap_1()
            .p_2()
            .rounded_lg()
            .border_1()
            .border_color(theme::border())
            .bg(theme::panel())
            .child(self.composer.clone())
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .id("model-seat")
                            .role(Role::Label)
                            .aria_label(SharedString::from(format!("{}: {}", copy::MODEL, model.clone().unwrap_or_default())))
                            .text_size(px(12.))
                            .text_color(theme::muted())
                            .child(SharedString::from(model.unwrap_or_default())),
                    )
                    .child(div().flex_1())
                    .when(bar.interrupt, |row| {
                        row.child(primary("composer-interrupt", composer::copy::STOP, true, self.stopping).on_click(
                            cx.listener(|this, _, _, cx| this.stop(cx)),
                        ))
                    })
                    .child(
                        primary("composer-primary", bar.primary_label, bar.primary == Primary::Stop, bar.primary_disabled)
                            .aria_description(SharedString::from(if bar.primary_disabled { "disabled" } else { "" }))
                            .on_click(cx.listener(|this, _, window, cx| this.primary(window, cx))),
                    ),
            )
            .into_any_element()
    }
}

impl Focusable for Conversation {
    fn focus_handle(&self, cx: &App) -> FocusHandle {
        self.composer.focus_handle(cx)
    }
}

impl Render for Conversation {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.reader_moved {
            self.sample_scroll();
        }
        let editable = self.bar(cx).editable;
        self.composer.update(cx, |input, cx| input.set_disabled(!editable, cx));
        let rows = self.transcript.rows();
        let pending = self.pending_approval(cx);
        let footer = match &pending {
            Some(pending) => self.render_approval(pending, cx),
            None => self.render_composer(cx),
        };
        let body: Vec<AnyElement> = rows.iter().map(|row| self.render_row(row, cx)).collect();
        div()
            .id("conversation")
            .role(Role::TabPanel)
            .flex()
            .flex_col()
            .flex_1()
            .size_full()
            .min_h_0()
            .child(
                div()
                    .id("transcript")
                    .role(Role::Log)
                    .aria_label(copy::TRANSCRIPT)
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .on_scroll(cx.listener(|this, _: &ScrollEvent, _, cx| {
                        this.reader_moved = true;
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_3()
                            .px_6()
                            .py_4()
                            .max_w(px(820.))
                            .mx_auto()
                            .w_full()
                            .line_height(px(21.))
                            .when(self.transcript.has_more, |column| {
                                column.child(div().text_color(theme::muted()).text_size(px(11.)).child(copy::EARLIER))
                            })
                            .children(body),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .px_6()
                    .pb_4()
                    .max_w(px(820.))
                    .mx_auto()
                    .w_full()
                    .when_some(self.notice.clone().or(self.stream_error.clone().map(|error| (true, error))), |footer, (error, text)| {
                        footer.child(
                            div()
                                .id("conversation-notice")
                                .role(Role::Alert)
                                .text_size(px(12.))
                                .text_color(if error { theme::danger() } else { theme::muted() })
                                .child(SharedString::from(text)),
                        )
                    })
                    .child(footer),
            )
    }
}
