//! Headless GPUI flows over the real desktop root (loopback model): the live
//! Session sidebar and dock, the Workspace picker, the Settings shell, the
//! quit order, and what a screen reader sees.
use desktop_gpui::{
    host::{MountOptions, ShellHost},
    model::workspaces::Phase,
    ui::{
        app::{self, AppOptions, Quit, ShellApp},
        shell::{CloseOverlay, NewSession, OpenSettings, Shell, TogglePicker},
    },
};
use gpui::{Entity, TestAppContext, VisualContext, VisualTestContext};
use std::{path::PathBuf, sync::Arc, time::Duration};

struct Fixture {
    _dir: tempfile::TempDir,
    home: PathBuf,
    host: Arc<ShellHost>,
    /// The Host reads `$DSH_HOME` from the process environment: one fixture at a time.
    _home_env: std::sync::MutexGuard<'static, ()>,
}

static HOME_ENV: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn block_on<T>(future: impl std::future::Future<Output = T>) -> T {
    tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(future)
}

fn fixture() -> Fixture {
    let home_env = HOME_ENV.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let dir = tempfile::Builder::new().prefix("headless-").tempdir_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let home = dunce::canonicalize(dir.path()).unwrap();
    // SAFETY: fixtures are serialized by HOME_ENV and the previous Host has shut down.
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = ShellHost::start().unwrap();
    let facts = block_on(host.mount(home.clone(), MountOptions { loopback: true })).unwrap();
    assert!(facts.root_errors.is_empty(), "{:?}", facts.root_errors);
    Fixture { _dir: dir, home, host, _home_env: home_env }
}

/// A project directory under the profile.
fn project(fixture: &Fixture, name: &str) -> PathBuf {
    let path = fixture.home.join(name);
    std::fs::create_dir_all(&path).unwrap();
    path
}

/// Run GPUI until `done` holds; the host thread wakes GPUI tasks from outside.
fn wait(cx: &mut VisualTestContext, shell: &Entity<Shell>, what: &str, done: impl Fn(&Shell) -> bool) {
    for _ in 0..1500 {
        cx.run_until_parked();
        if shell.read_with(cx, |shell, _| done(shell)) {
            return;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let state = shell.read_with(cx, |shell, _| {
        format!(
            "status={} sessions={:?} workspaces={:?} dock={:?} picker={:?}",
            shell.status, shell.sessions.by_id, shell.workspaces, shell.dock, shell.picker
        )
    });
    panic!("timed out waiting for {what}: {state}");
}

/// Close the Host while GPUI keeps running (UI tasks parked on a request
/// hold admissions the teardown drains).
fn shutdown(host: &Arc<ShellHost>, cx: &mut VisualTestContext) {
    let mut finished = host.shutdown_in_background();
    for _ in 0..2000 {
        if finished.try_recv().is_ok() {
            return;
        }
        cx.run_until_parked();
        std::thread::sleep(Duration::from_millis(10));
    }
    panic!("the Host did not shut down");
}

fn open_shell<'a>(fixture: &Fixture, cx: &'a mut TestAppContext) -> (Entity<Shell>, &'a mut VisualTestContext) {
    cx.executor().allow_parking();
    let host = fixture.host.clone();
    let options = AppOptions { home: fixture.home.clone(), mount: MountOptions { loopback: true } };
    cx.update(|cx| app::install(host.clone(), options, cx));
    let (shell, cx) = cx.add_window_view(|window, cx| Shell::new(host, None, window, cx));
    let handle = cx.window_handle().downcast::<Shell>().unwrap();
    cx.update(|_, cx| cx.global_mut::<ShellApp>().main = Some(handle));
    (shell, cx)
}

fn group_rows(shell: &Entity<Shell>, cx: &mut VisualTestContext) -> Vec<(String, Vec<(String, bool, bool)>)> {
    shell.update(cx, |shell, _| {
        shell
            .groups()
            .into_iter()
            .map(|group| (group.label, group.sessions.into_iter().map(|row| (row.id, row.blank, row.running)).collect()))
            .collect()
    })
}

fn a11y_tree(cx: &mut VisualTestContext) -> String {
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    cx.update(|window, _| window.debug_a11y_tree_json()).unwrap_or_default()
}

#[gpui::test]
fn the_sidebar_lists_sessions_live_and_the_dock_follows(cx: &mut TestAppContext) {
    let fixture = fixture();
    let alpha = block_on(fixture.host.create_workspace(project(&fixture, "alpha"))).unwrap();
    let (shell, cx) = open_shell(&fixture, cx);
    wait(cx, &shell, "the first list and workspaces", |shell| {
        shell.sessions.ready && shell.workspaces.phase == Phase::Ready && shell.selected_workspace.is_some()
    });
    assert_eq!(shell.read_with(cx, |shell, _| shell.selected_workspace.clone()), Some(alpha.clone()));
    assert_eq!(group_rows(&shell, cx), [("alpha".to_string(), vec![])], "one folded, empty group");

    // New session (secondary-n): a blank Session in the selected Workspace,
    // shown in the dock and as the current "New Session" row.
    cx.dispatch_action(NewSession);
    wait(cx, &shell, "the new Session", |shell| shell.dock.active_session().is_some());
    let first = shell.read_with(cx, |shell, _| shell.dock.active_session().unwrap().to_owned());
    wait(cx, &shell, "the blank row", |shell| shell.sessions.by_id.contains_key(&first));
    let rows = group_rows(&shell, cx);
    assert_eq!(rows[0].1, [(first.clone(), true, false)], "{rows:?}");
    assert_eq!(shell.read_with(cx, |shell, _| shell.session_label(&first)), "New Session");

    // A Session created and prompted elsewhere appears without a re-list
    // (Host events), runs, then settles.
    let second = block_on(fixture.host.create_session(Some(alpha.clone()), None)).unwrap();
    block_on(fixture.host.prompt(second.clone(), "r1".into(), "안녕".into())).unwrap();
    wait(cx, &shell, "the running row", |shell| shell.sessions.by_id.get(&second).is_some_and(|s| s.running));
    wait(cx, &shell, "the settled row", |shell| shell.sessions.by_id.get(&second).is_some_and(|s| !s.running && !s.blank));
    let rows = group_rows(&shell, cx);
    let ids: Vec<&str> = rows[0].1.iter().map(|(id, _, _)| id.as_str()).collect();
    // The current blank leads, then the others by recency.
    assert_eq!(ids, [first.as_str(), second.as_str()]);

    // Selecting the second opens a tab after the first; closing it focuses
    // its previous neighbour and the main view follows.
    shell.update(cx, |shell, cx| shell.select_session(&second, cx));
    let tabs = shell.read_with(cx, |shell, _| shell.dock.tabs.iter().map(|t| t.id.clone()).collect::<Vec<_>>());
    assert_eq!(tabs, [format!("session:{first}"), format!("session:{second}")]);
    // The first (blank, no longer current) leaves the list; it comes back with its tab.
    let rows = group_rows(&shell, cx);
    assert_eq!(rows[0].1.iter().map(|(id, _, _)| id.as_str()).collect::<Vec<_>>(), [second.as_str()]);
    shell.update(cx, |shell, cx| shell.close_tab(&format!("session:{second}"), cx));
    assert_eq!(shell.read_with(cx, |shell, _| shell.sessions.main_view().map(str::to_owned)), Some(first.clone()));

    // What a screen reader sees.
    let tree = a11y_tree(cx);
    for label in ["Sessions", "New session", "Workspace: alpha", "alpha (2 sessions)", "Open sessions", "Settings", "\"selected\": true"] {
        assert!(tree.contains(label), "a11y tree lacks {label}");
    }
    drop(shell);
    shutdown(&fixture.host, cx);
}

#[gpui::test]
fn the_workspace_picker_adopts_a_picked_folder_and_searches(cx: &mut TestAppContext) {
    let fixture = fixture();
    let (shell, cx) = open_shell(&fixture, cx);
    wait(cx, &shell, "an empty, settled registry", |shell| shell.workspaces.phase == Phase::Ready && shell.sessions.ready);
    assert!(shell.read_with(cx, |shell, _| shell.workspaces.items.is_empty()));

    // Nothing listed: the picker gesture opens the folder dialog directly.
    cx.dispatch_action(TogglePicker);
    cx.run_until_parked();
    assert!(cx.did_prompt_for_paths(), "the folder dialog opened");
    assert!(shell.read_with(cx, |shell, _| shell.picker.flow_busy() && !shell.picker_view().menu_open));
    let beta = project(&fixture, "beta");
    cx.simulate_path_prompt_response(|options| {
        assert!(options.directories && !options.files && !options.multiple);
        Some(vec![beta.clone()])
    });
    wait(cx, &shell, "the adopted Workspace selected", |shell| {
        shell.selected_workspace.as_ref().is_some_and(|id| shell.workspaces.get(id).is_some()) && !shell.picker.flow_busy()
    });

    // A second Workspace (registered elsewhere) arrives through the feed.
    block_on(fixture.host.create_workspace(project(&fixture, "gamma"))).unwrap();
    wait(cx, &shell, "two Workspaces", |shell| shell.workspaces.items.len() == 2);

    // Two listed: the menu opens with search; typing filters, Enter picks.
    cx.dispatch_action(TogglePicker);
    cx.run_until_parked();
    let view = shell.read_with(cx, |shell, _| shell.picker_view());
    assert!(view.menu_open && view.show_search && view.add_pinned);
    assert_eq!(view.rows.len(), 2);
    cx.simulate_input("gam");
    let view = shell.read_with(cx, |shell, _| shell.picker_view());
    assert_eq!(view.rows.iter().map(|row| row.title.as_str()).collect::<Vec<_>>(), ["gamma"]);
    cx.simulate_keystrokes("enter");
    let (selected, open, gamma) = shell.read_with(cx, |shell, _| {
        let gamma = shell.workspaces.items.iter().find(|w| w.title == "gamma").unwrap().workspace_id.clone();
        (shell.selected_workspace.clone(), shell.picker.open, gamma)
    });
    assert_eq!(selected, Some(gamma));
    assert!(!open && shell.read_with(cx, |shell, _| shell.picker.query.is_empty()));

    // A folder the Host refuses: the error dialog, Escape closes it.
    cx.dispatch_action(TogglePicker);
    shell.update_in(cx, |shell, window, cx| shell.picker_select(None, window, cx));
    cx.run_until_parked();
    cx.simulate_path_prompt_response(|_| Some(vec![PathBuf::from("/nonexistent/dsh-gpui-test")]));
    wait(cx, &shell, "the folder error", |shell| shell.picker.error.is_some());
    let tree = a11y_tree(cx);
    assert!(tree.contains("Couldn’t open folder"), "the error dialog is announced");
    cx.dispatch_action(CloseOverlay);
    assert!(shell.read_with(cx, |shell, _| shell.picker.error.is_none() && !shell.picker.flow_busy()));
    drop(shell);
    shutdown(&fixture.host, cx);
}

#[gpui::test]
fn settings_navigates_its_sections(cx: &mut TestAppContext) {
    let fixture = fixture();
    let (shell, cx) = open_shell(&fixture, cx);
    cx.dispatch_action(OpenSettings);
    cx.run_until_parked();
    let (open, active) = shell.read_with(cx, |shell, _| {
        let rows = shell.section_rows();
        (shell.settings.open, shell.settings.active(&rows).map(|row| row.id.clone()))
    });
    assert!(open);
    assert_eq!(active.as_deref(), Some("general"));
    let tree = a11y_tree(cx);
    for label in ["General", "Models", "Plugins", "Agent presets", "Remote connection", "Close"] {
        assert!(tree.contains(label), "a11y tree lacks {label}");
    }
    shell.update(cx, |shell, cx| {
        shell.settings.select("plugins");
        cx.notify();
    });
    assert_eq!(shell.read_with(cx, |shell, _| shell.settings.active(&shell.section_rows()).unwrap().id.clone()), "plugins");
    // Escape closes and forgets the section; the shortcut toggles.
    cx.dispatch_action(CloseOverlay);
    assert!(shell.read_with(cx, |shell, _| !shell.settings.open && shell.settings.active_id.is_none()));
    cx.dispatch_action(OpenSettings);
    cx.dispatch_action(OpenSettings);
    assert!(!shell.read_with(cx, |shell, _| shell.settings.open));
    drop(shell);
    shutdown(&fixture.host, cx);
}

#[gpui::test]
fn quit_closes_the_backend_before_the_app_quits(cx: &mut TestAppContext) {
    let fixture = fixture();
    let (shell, cx) = open_shell(&fixture, cx);
    wait(cx, &shell, "the first list", |shell| shell.sessions.ready);
    // A request is in flight when the quit starts (a view task holding an admission).
    shell.update(cx, |shell, cx| shell.refresh_list(cx));
    drop(shell);
    cx.dispatch_action(Quit);
    for _ in 0..2000 {
        cx.run_until_parked();
        if (**cx).update(|cx| cx.global::<ShellApp>().quit_after_close.is_some()) {
            break;
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    let quit_after_close = (**cx).update(|cx| cx.global::<ShellApp>().quit_after_close);
    assert_eq!(quit_after_close, Some(true), "cx.quit() ran only after the Backend closed");
    assert!(fixture.host.is_closed());
    assert!((**cx).update(|cx| cx.windows().is_empty()), "the windows went first");
}

