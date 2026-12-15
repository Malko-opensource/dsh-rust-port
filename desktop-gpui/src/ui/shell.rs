//! The main window's root view: Session sidebar, dock, Workspace picker and
//! Settings shell over the toolkit-free models.
//!
//! How the executors meet (thread policy): GPUI owns the main thread; the
//! runtime owns `dsh-host`. A view calls a [`ShellHost`] method (a mailbox
//! job) and awaits its future inside `cx.spawn`, then updates itself. Live
//! Host streams (`$events`, `session/control`, the Workspace feed) arrive on
//! runtime-agnostic channels drained by `cx.spawn` tasks the view owns, so
//! dropping the view ends them.
use crate::host::{Frame, MountOptions, ShellHost};
use crate::model::{
    dock::DockPane,
    picker::{self, PickerEffect, PickerState, PickerView},
    settings::{self, SectionLedger, SectionRow, SettingsShell},
    sidebar::{self, Expansion, GroupNode, SessionList, UNGROUPED_KEY},
    workspaces::{Phase, WorkspaceSnapshot},
};
use crate::host::ApprovalEvent;
use crate::ui::conversation::{Approvals, Conversation};
use crate::ui::text_input::{TextInput, TextInputEvent};
use crate::ui::theme;
use gpui::{
    App, AsyncApp, AsyncWindowContext, Context, WeakEntity, Entity, FocusHandle, Focusable, IntoElement, KeyBinding, PathPromptOptions, Render, SharedString,
    Subscription, Task, Window, actions, div, prelude::*, px,
};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::mpsc::UnboundedReceiver;

actions!(dsh_shell, [OpenSettings, CloseOverlay, NewSession, TogglePicker]);

/// English copy (the original's `en` dictionaries); localization is a later step.
pub mod copy {
    pub const DEFAULT_WORKSPACE: &str = "Default workspace";
    pub const NEW_SESSION_ROW: &str = "New Session";
    pub const NEW_SESSION: &str = "New session";
    pub const UNTITLED: &str = "Untitled";
    pub const UNGROUPED: &str = "Ungrouped";
    pub const ADD_WORKSPACE: &str = "Add workspace…";
    pub const SEARCH_WORKSPACES: &str = "Search workspaces";
    pub const NO_MATCHES: &str = "No matching workspaces";
    pub const LOADING: &str = "Loading workspaces…";
    pub const FOLDER_ERROR: &str = "Couldn’t open folder";
    pub const CHOOSE_AGAIN: &str = "Choose again";
    pub const CANCEL: &str = "Cancel";
    pub const SETTINGS: &str = "Settings";
    pub const CLOSE: &str = "Close";
    pub const NO_WORKSPACE: &str = "Choose a workspace";
}

/// The window-level key bindings (context `Shell`).
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new(crate::primary!(","), OpenSettings, None),
        KeyBinding::new(crate::primary!("n"), NewSession, Some("Shell")),
        KeyBinding::new("escape", CloseOverlay, Some("Shell")),
    ]);
}

pub struct Shell {
    host: Arc<ShellHost>,
    pub sessions: SessionList,
    pub workspaces: WorkspaceSnapshot,
    pub expansion: Expansion,
    pub dock: DockPane,
    pub picker: PickerState,
    pub selected_workspace: Option<String>,
    pub settings: SettingsShell,
    pub sections: SectionLedger,
    pub status: SharedString,
    /// The picker's search field.
    pub search: Entity<TextInput>,
    /// The live streams are running (after the mount).
    pub live: bool,
    focus: FocusHandle,
    streams: Vec<Task<()>>,
    /// Request tasks this view started, owned so that dropping the view
    /// (window closed, app quitting) drops them and the Host admissions
    /// their requests hold. Each removes itself when done.
    tasks: std::collections::HashMap<u64, Task<()>>,
    next_task: u64,
    creating: bool,
    /// The pending approvals of every Session (the cards read them).
    pub approvals: Entity<Approvals>,
    /// The conversation of each open dock tab.
    pub conversations: std::collections::HashMap<String, Entity<Conversation>>,
    /// `session/modelCatalog` (the model seat's names).
    pub catalog: Option<serde_json::Value>,
    _subscriptions: Vec<Subscription>,
}

impl Shell {
    /// `mount`: mount the desktop profile first (the app); `None` when the
    /// Host is already mounted (tests).
    pub fn new(host: Arc<ShellHost>, mount: Option<(PathBuf, MountOptions)>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let search = cx.new(|cx| TextInput::new(copy::SEARCH_WORKSPACES, copy::SEARCH_WORKSPACES, cx));
        let subscription = cx.subscribe_in(&search, window, |this, _, event: &TextInputEvent, window, cx| match event {
            TextInputEvent::Changed(text) => {
                this.picker.query = text.clone();
                cx.notify();
            }
            TextInputEvent::Submit(_) => {
                // Enter picks the best match.
                let first = this.picker_view().rows.first().map(|row| row.id.clone());
                if let Some(id) = first {
                    this.picker_select(Some(id), window, cx);
                }
            }
            TextInputEvent::Cancel => this.close_overlay(window, cx),
        });
        let focus = cx.focus_handle();
        window.focus(&focus, cx);
        let mut shell = Self {
            host,
            sessions: SessionList::default(),
            workspaces: WorkspaceSnapshot::default(),
            expansion: Expansion::default(),
            dock: DockPane::default(),
            picker: PickerState { flow_available: true, ..Default::default() },
            selected_workspace: None,
            settings: SettingsShell::default(),
            sections: settings::product_ledger(false),
            status: "".into(),
            search,
            live: false,
            focus,
            streams: Vec::new(),
            tasks: Default::default(),
            next_task: 0,
            creating: false,
            approvals: cx.new(|_| Approvals::default()),
            conversations: Default::default(),
            catalog: None,
            _subscriptions: vec![subscription],
        };
        if let Some(error) = cx.try_global::<crate::ui::app::ShellApp>().and_then(|app| app.startup_error.clone()) {
            shell.status = error.into();
        }
        match mount {
            Some((home, options)) => {
                let host = shell.host.clone();
                cx.spawn(async move |this, cx| {
                    let mounted = host.mount(home, options).await;
                    this.update(cx, |this, cx| {
                        match mounted {
                            Ok(facts) => {
                                if !facts.root_errors.is_empty() {
                                    this.status = format!("Some plugins failed to start: {:?}", facts.root_errors).into();
                                }
                                this.start_live(cx);
                            }
                            Err(error) => this.status = format!("The desktop Host did not start: {error}").into(),
                        }
                        cx.notify();
                    })
                    .ok();
                })
                // The mount must finish even if this window closes first.
                .detach();
            }
            None => shell.start_live(cx),
        }
        shell
    }

    /// Start a request task the view owns (see `tasks`).
    fn hold(&mut self, cx: &mut Context<Self>, work: impl AsyncFnOnce(WeakEntity<Self>, &mut AsyncApp) + 'static) {
        let id = self.next_task;
        self.next_task += 1;
        let task = cx.spawn(async move |this, cx| {
            work(this.clone(), cx).await;
            this.update(cx, |this, _| this.release(id)).ok();
        });
        self.tasks.insert(id, task);
    }

    /// [`Shell::hold`] for work that needs the window.
    fn hold_in(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
        work: impl AsyncFnOnce(WeakEntity<Self>, &mut AsyncWindowContext) + 'static,
    ) {
        let id = self.next_task;
        self.next_task += 1;
        let task = cx.spawn_in(window, async move |this, cx| {
            work(this.clone(), cx).await;
            this.update(cx, |this, _| this.release(id)).ok();
        });
        self.tasks.insert(id, task);
    }

    /// A held task finished: forget it (detached, as it is still running
    /// its last poll).
    fn release(&mut self, id: u64) {
        if let Some(task) = self.tasks.remove(&id) {
            task.detach();
        }
    }

    /// Request tasks still running (tests).
    pub fn pending_tasks(&self) -> usize {
        self.tasks.len()
    }

    /// Open the live streams, then pull the list. Events first, so nothing
    /// that happens after the pull's cut is missed.
    pub fn start_live(&mut self, cx: &mut Context<Self>) {
        let host = self.host.clone();
        self.streams.push(cx.spawn(async move |this, cx| {
            let events = host.events().await;
            let ok = this
                .update(cx, |this, cx| match &events {
                    Ok(_) => {
                        this.refresh_list(cx);
                        true
                    }
                    Err(error) => {
                        // The list still shows, without live updates.
                        this.status = format!("Session events unavailable: {error}").into();
                        this.refresh_list(cx);
                        cx.notify();
                        false
                    }
                })
                .unwrap_or(false);
            if let (true, Ok(events)) = (ok, events) {
                drain(events, this, cx, |this, frame, cx| this.on_event(frame, cx)).await;
            }
        }));
        let host = self.host.clone();
        self.streams.push(cx.spawn(async move |this, cx| match host.control().await {
            Ok(frames) => {
                drain(frames, this, cx, |this, frame, cx| {
                    if let Ok(true) = this.sessions.apply_control(&frame) {
                        cx.notify();
                    }
                })
                .await
            }
            Err(error) => {
                this.update(cx, |this, cx| {
                    this.status = format!("Session titles unavailable: {error}").into();
                    cx.notify();
                })
                .ok();
            }
        }));
        let host = self.host.clone();
        self.streams.push(cx.spawn(async move |this, cx| match host.workspaces().await {
            Ok(frames) => {
                drain(frames, this, cx, |this, frame, cx| {
                    match this.workspaces.apply(&frame) {
                        Ok(()) => this.workspaces_changed(),
                        Err(error) => this.status = format!("Workspace update failed: {error}").into(),
                    }
                    cx.notify();
                })
                .await
            }
            Err(error) => {
                this.update(cx, |this, cx| {
                    // The list waits no longer: show it empty.
                    this.workspaces.phase = Phase::Ready;
                    this.status = format!("Workspaces unavailable: {error}").into();
                    cx.notify();
                })
                .ok();
            }
        }));
        // Approval requests from the Host's answerer.
        let listener = self.host.approvals();
        let mut asked = listener.events;
        self.approvals.update(cx, |approvals, _| approvals.generation = listener.generation);
        let approvals = self.approvals.downgrade();
        self.streams.push(cx.spawn(async move |_, cx| {
            while let Some(event) = asked.recv().await {
                let alive = approvals.update(cx, |approvals, cx| {
                    match event {
                        ApprovalEvent::Asked(request) => approvals.desk.push(request),
                        ApprovalEvent::Withdrawn(key) => approvals.desk.withdraw(key),
                    }
                    cx.notify();
                });
                if alive.is_err() {
                    break;
                }
            }
        }));
        let host = self.host.clone();
        self.hold(cx, async move |this, cx| {
            let catalog = host.model_catalog().await.ok();
            this.update(cx, |this, cx| {
                this.catalog = catalog.clone();
                for conversation in this.conversations.values() {
                    conversation.update(cx, |conversation, cx| conversation.set_catalog(catalog.clone(), cx));
                }
                cx.notify();
            })
            .ok();
        });
        self.live = true;
    }

    /// A conversation for every open Session tab (created when its tab
    /// opens, dropped with it).
    fn sync_conversations(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let open: std::collections::HashSet<String> =
            self.dock.tabs.iter().map(|tab| { let crate::model::dock::TabContent::Session(id) = &tab.content; id.clone() }).collect();
        self.conversations.retain(|id, _| open.contains(id));
        for id in open {
            if !self.conversations.contains_key(&id) {
                let (host, approvals, catalog) = (self.host.clone(), self.approvals.clone(), self.catalog.clone());
                let conversation = cx.new(|cx| Conversation::new(host, id.clone(), approvals, catalog, window, cx));
                self.conversations.insert(id, conversation);
            }
        }
    }

    /// `session/list`; Host events seen meanwhile replay over its answer.
    pub fn refresh_list(&mut self, cx: &mut Context<Self>) {
        self.sessions.begin_pull();
        let host = self.host.clone();
        self.hold(cx, async move |this, cx| {
            let listed = host.call("session/list".into(), "{}".into()).await;
            this.update(cx, |this, cx| {
                if let Err(error) = listed.and_then(|packet| this.sessions.apply_list(&packet)) {
                    this.sessions.abandon_pull();
                    this.status = format!("The Session list failed: {error}").into();
                }
                this.reconcile_selection();
                cx.notify();
            })
            .ok();
        });
    }

    fn on_event(&mut self, frame: String, cx: &mut Context<Self>) {
        // A removed Session's tab closes (only on the Host's word: a list
        // pull may predate a Session created meanwhile).
        if let Some(id) = removed_session(&frame) {
            self.dock.forget_session(&id);
            if let Some(conversation) = self.conversations.get(&id) {
                conversation.update(cx, |conversation, cx| conversation.mark_removed(cx));
            }
            // Its pending requests delegate when their replies drop.
            self.approvals.update(cx, |approvals, cx| {
                approvals.desk.forget_session(&id);
                cx.notify();
            });
        }
        match self.sessions.apply_event(&frame) {
            Ok(true) => {
                self.reconcile_selection();
                cx.notify();
            }
            Ok(false) => {}
            Err(error) => {
                self.status = format!("A Session event failed: {error}").into();
                cx.notify();
            }
        }
    }

    /// The main view follows the dock (a Session the list learns about
    /// later is marked once it lands).
    fn reconcile_selection(&mut self) {
        let active = self.dock.active_session().map(str::to_owned);
        self.sessions.set_main_view(active.as_deref());
    }

    /// The selected Workspace stays valid: the current Session's Workspace,
    /// else the first one.
    fn workspaces_changed(&mut self) {
        let keys: Vec<String> = self
            .workspaces
            .items
            .iter()
            .map(|workspace| workspace.workspace_id.clone())
            .chain(std::iter::once(UNGROUPED_KEY.to_owned()))
            .collect();
        self.expansion.retain(&keys);
        let valid = self.selected_workspace.as_deref().is_some_and(|id| self.workspaces.get(id).is_some());
        if !valid {
            let current = sidebar::current_row_session_id(&self.sessions)
                .map(|id| sidebar::owning_group_key(&self.workspaces.items, &id))
                .filter(|key| !key.is_empty());
            self.selected_workspace = current.or_else(|| self.workspaces.items.first().map(|w| w.workspace_id.clone()));
        }
        self.picker.selected_id = self.selected_workspace.clone();
    }

    /// The sidebar groups as rendered.
    pub fn groups(&mut self) -> Vec<GroupNode> {
        sidebar::sidebar_groups(&self.sessions, &self.workspaces, &mut self.expansion)
    }

    pub fn picker_view(&self) -> PickerView {
        picker::derive(&self.workspaces, &self.picker, copy::DEFAULT_WORKSPACE)
    }

    pub fn section_rows(&self) -> Vec<SectionRow> {
        self.sections.rows()
    }

    /// Show a Session: its dock tab, the main view, its group opened.
    pub fn select_session(&mut self, id: &str, cx: &mut Context<Self>) {
        self.dock.show_session(id);
        self.sessions.set_main_view(Some(id));
        cx.notify();
    }

    pub fn close_tab(&mut self, tab_id: &str, cx: &mut Context<Self>) {
        self.dock.close_tab(tab_id);
        let active = self.dock.active_session().map(str::to_owned);
        self.sessions.set_main_view(active.as_deref());
        cx.notify();
    }

    pub fn toggle_group(&mut self, key: &str, cx: &mut Context<Self>) {
        self.expansion.toggle(key);
        cx.notify();
    }

    /// New Session in the selected Workspace (opens the picker without one).
    pub fn new_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(workspace) = self.selected_workspace.clone() else {
            self.set_picker_open(true, window, cx);
            return;
        };
        if self.creating {
            return;
        }
        self.creating = true;
        let host = self.host.clone();
        self.hold(cx, async move |this, cx| {
            let created = host.create_session(Some(workspace.clone()), None).await;
            this.update(cx, |this, cx| {
                this.creating = false;
                match created {
                    Ok(id) => {
                        this.expansion.set(&workspace, true);
                        this.select_session(&id, cx);
                    }
                    Err(error) => this.status = format!("The Session was not created: {error}").into(),
                }
                cx.notify();
            })
            .ok();
        });
    }

    pub fn set_picker_open(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.picker.set_open(open);
        if !open {
            self.search.update(cx, |search, cx| search.clear(window, cx));
            window.focus(&self.focus, cx);
        }
        let view = self.picker_view();
        if view.open_flow_directly {
            let effect = self.picker.open_flow();
            self.apply_picker_effect(effect, window, cx);
        } else if open && view.show_search {
            window.focus(&self.search.focus_handle(cx), cx);
        }
        cx.notify();
    }

    pub fn picker_select(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        let effect = self.picker.select(id.as_deref());
        self.apply_picker_effect(effect, window, cx);
    }

    pub(crate) fn apply_picker_effect(&mut self, effect: PickerEffect, window: &mut Window, cx: &mut Context<Self>) {
        match effect {
            PickerEffect::None => {}
            PickerEffect::Pick(id) => {
                self.selected_workspace = Some(id.clone());
                self.picker.selected_id = Some(id);
                self.search.update(cx, |search, cx| search.clear(window, cx));
                window.focus(&self.focus, cx);
            }
            PickerEffect::OpenFlow => {
                // The popover closed: focus returns to the window (Escape and
                // the shortcuts keep working while the dialog is up).
                self.search.update(cx, |search, cx| search.clear(window, cx));
                window.focus(&self.focus, cx);
                let answer = cx.prompt_for_paths(PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: Some(copy::ADD_WORKSPACE.trim_end_matches('…').into()),
                });
                self.hold_in(window, cx, async move |this, cx| {
                    let answer = match answer.await {
                        Ok(Ok(Some(paths))) => Ok(paths.first().map(|path| path.to_string_lossy().into_owned())),
                        Ok(Ok(None)) | Err(_) => Ok(None),
                        Ok(Err(error)) => Err(error.to_string()),
                    };
                    this.update_in(cx, |this, window, cx| {
                        let effect = this.picker.flow_answered(answer);
                        this.apply_picker_effect(effect, window, cx);
                        cx.notify();
                    })
                    .ok();
                });
            }
            PickerEffect::Adopt(path) => {
                let host = self.host.clone();
                self.hold_in(window, cx, async move |this, cx| {
                    let created = host.create_workspace(PathBuf::from(path)).await;
                    this.update_in(cx, |this, window, cx| {
                        let effect = this.picker.adopted(created);
                        this.apply_picker_effect(effect, window, cx);
                        cx.notify();
                    })
                    .ok();
                });
            }
        }
        cx.notify();
    }

    pub fn open_settings(&mut self, section: Option<&str>, cx: &mut Context<Self>) {
        match section {
            Some(id) => self.settings.open_section(id),
            None => self.settings.open(),
        }
        cx.notify();
    }

    /// Escape: the top overlay closes (error dialog, picker, Settings).
    pub fn close_overlay(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.picker.error.is_some() {
            self.picker.close_error();
        } else if self.picker.open {
            self.set_picker_open(false, window, cx);
        } else if self.settings.open {
            self.settings.close();
        }
        cx.notify();
    }

    pub(crate) fn selected_workspace_title(&self) -> String {
        self.selected_workspace
            .as_deref()
            .and_then(|id| self.workspaces.get(id))
            .map(|w| picker::display_title(&w.title, copy::DEFAULT_WORKSPACE))
            .unwrap_or_else(|| copy::NO_WORKSPACE.into())
    }

    /// The label of a Session row or tab.
    pub fn session_label(&self, id: &str) -> String {
        let list = self.sessions.effective();
        match list.by_id.get(id) {
            Some(summary) if summary.blank => copy::NEW_SESSION_ROW.into(),
            Some(summary) if !summary.title.trim().is_empty() => summary.title.trim().into(),
            _ => copy::UNTITLED.into(),
        }
    }
}

fn removed_session(frame: &str) -> Option<String> {
    let frame: serde_json::Value = serde_json::from_str(frame).ok()?;
    (frame["type"] == "emit" && frame["event"] == "api-session/removed")
        .then(|| frame["args"][0].as_str().map(str::to_owned))
        .flatten()
}

/// Drain a live stream into the view until it ends or the view is gone.
async fn drain(
    mut frames: UnboundedReceiver<Frame>,
    this: gpui::WeakEntity<Shell>,
    cx: &mut gpui::AsyncApp,
    mut apply: impl FnMut(&mut Shell, String, &mut Context<Shell>),
) {
    while let Some(frame) = frames.recv().await {
        let alive = this.update(cx, |this, cx| match frame {
            Ok(frame) => apply(this, frame, cx),
            Err(error) => {
                this.status = format!("A live stream failed: {error}").into();
                cx.notify();
            }
        });
        if alive.is_err() {
            break;
        }
    }
}

impl Focusable for Shell {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Shell {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_conversations(window, cx);
        let groups = self.groups();
        let picker = self.picker_view();
        let sidebar = self.render_sidebar(&groups, cx);
        let dock = self.render_dock(cx);
        div()
            .id("shell")
            .key_context("Shell")
            .track_focus(&self.focus)
            .on_action(cx.listener(|this, _: &OpenSettings, _, cx| {
                // The `settings.open` command toggles while Settings is the top modal.
                this.settings.toggle();
                cx.notify();
            }))
            .on_action(cx.listener(|this, _: &CloseOverlay, window, cx| this.close_overlay(window, cx)))
            .on_action(cx.listener(|this, _: &NewSession, window, cx| this.new_session(window, cx)))
            .on_action(cx.listener(|this, _: &TogglePicker, window, cx| {
                let open = !this.picker.open;
                this.set_picker_open(open, window, cx)
            }))
            .relative()
            .size_full()
            .flex()
            .flex_row()
            .bg(theme::SURFACE)
            .text_color(theme::TEXT)
            .text_size(px(13.))
            .child(sidebar)
            .child(dock)
            .when(picker.menu_open, |root| root.child(self.render_picker(&picker, cx)))
            .when_some(self.picker.error.clone(), |root, message| root.child(self.render_folder_error(message, cx)))
            .when(self.settings.open, |root| root.child(self.render_settings(window, cx)))
            .children(cx.try_global::<crate::ui::app::ShellApp>().is_some().then(|| crate::ui::updates::render_mandatory(window, cx)).flatten())
    }
}
