//! `gpui3-shot HOME OUTDIR` (farm-only): the real app on a seeded profile
//! (gpui2-seed), the conversation of the GPUI step-3 first slice:
//! - gpui3-korean.png: a Korean turn with reasoning and markdown;
//! - gpui3-approval.png: a tool card waiting, the approval card in the composer's place;
//! - gpui3-english.png: the allowed tool card (expanded) and an English markdown turn.
//! Each frame is drawn right before it is read (gpui2b: a stopped display
//! link otherwise returns an old frame); then the shell's Quit.
use desktop_gpui::{
    host::{MountOptions, ShellHost},
    model::approval::Answer,
    ui::{app::{self, AppOptions, Quit, ShellApp}, conversation::Conversation},
};
use gpui::{AnyWindowHandle, App, AppContext, AsyncApp, Entity};
use std::{path::PathBuf, time::Duration};

fn save(cx: &mut App, window: AnyWindowHandle, out: &PathBuf, name: &str) {
    let image = window
        .update(cx, |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
            window.render_to_image()
        })
        .unwrap()
        .unwrap();
    image.save(out.join(name)).unwrap();
    println!("saved {}", out.join(name).display());
}

async fn until(cx: &mut AsyncApp, what: &str, done: impl Fn(&mut App) -> bool) {
    for _ in 0..400 {
        if cx.update(|cx| done(cx)) {
            return;
        }
        cx.background_executor().timer(Duration::from_millis(50)).await;
    }
    panic!("timed out: {what}");
}

fn main_window(cx: &mut App) -> Option<AnyWindowHandle> {
    let main = cx.global::<ShellApp>().main?;
    main.update(cx, |_, _, _| ()).ok().map(|_| *main)
}

fn conversation(cx: &mut App, session: &str) -> Option<Entity<Conversation>> {
    let main = cx.global::<ShellApp>().main?;
    main.update(cx, |shell, _, _| shell.conversations.get(session).cloned()).ok().flatten()
}

fn main() {
    // A timeout or failed capture prints its reason and exits 1: a panic
    // inside the AppKit run loop would abort (SIGABRT) and raise the macOS
    // crash dialog in front of the user.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("FAILED: {info}");
        std::process::exit(1);
    }));
    let mut args = std::env::args().skip(1);
    let home = std::fs::canonicalize(args.next().unwrap()).unwrap();
    let out = PathBuf::from(args.next().unwrap());
    std::fs::create_dir_all(&out).unwrap();
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = ShellHost::start().unwrap();
    let project = home.join("projects").join("atlas-app");
    gpui_platform::application().run(move |cx: &mut App| {
        app::install(host.clone(), AppOptions { home: home.clone(), mount: MountOptions { loopback: true } }, cx);
        app::start(cx);
        let out = out.clone();
        let host = host.clone();
        let project = project.clone();
        cx.spawn(async move |cx| {
            let executor = cx.background_executor().clone();
            let pause = |ms| executor.timer(Duration::from_millis(ms));
            until(cx, "the main window", |cx| main_window(cx).is_some()).await;
            until(cx, "the live shell", |cx| {
                let main = cx.global::<ShellApp>().main.unwrap();
                main.update(cx, |shell, _, _| shell.live && shell.catalog.is_some()).unwrap_or(false)
            })
            .await;
            // One Session per language in the first Workspace's directory.
            let mut sessions = Vec::new();
            for _ in 0..2 {
                sessions.push(host.create_session(None, Some(project.clone())).await.unwrap());
            }
            let open = |cx: &mut AsyncApp, id: String| {
                cx.update(|cx| {
                    let main = cx.global::<ShellApp>().main.unwrap();
                    main.update(cx, |shell, _, cx| shell.select_session(&id, cx)).unwrap();
                })
            };
            let send = |cx: &mut AsyncApp, id: String, text: &'static str| {
                cx.update(|cx| {
                    let main = cx.global::<ShellApp>().main.unwrap();
                    main.update(cx, |shell, window, cx| {
                        let conversation = shell.conversations.get(&id).unwrap().clone();
                        conversation.update(cx, |c, cx| c.submit(text.into(), window, cx));
                    })
                    .unwrap();
                })
            };
            let settled = |cx: &mut App, id: &str| conversation(cx, id).is_some_and(|c| {
                let c = c.read(cx);
                c.transcript.opened && !c.transcript.running && !c.machine.sending() && c.transcript.echoes().is_empty() && !c.transcript.rows().is_empty()
            });

            // Korean.
            let korean = sessions[0].clone();
            open(cx, korean.clone());
            until(cx, "the Korean conversation", |cx| conversation(cx, &korean).is_some_and(|c| c.read(cx).transcript.opened)).await;
            send(cx, korean.clone(), "README를 정리해줘 #think\n\n## 해야 할 일\n- **설치** 방법 정리\n- `cargo test` 실행 결과 확인\n\n```sh\ncargo build --release\n```");
            until(cx, "the Korean turn", |cx| settled(cx, &korean)).await;
            cx.update(|cx| conversation(cx, &korean).unwrap().update(cx, |c, cx| {
                let key = c.transcript.rows().iter().find_map(|row| match row {
                    desktop_gpui::model::transcript::Row::Reasoning { key, .. } => Some(key.clone()),
                    _ => None,
                });
                if let Some(key) = key { c.toggle(&key, cx); }
            }));
            pause(800).await;
            cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui3-korean.png") });

            // English: a tool call that waits for approval.
            let english = sessions[1].clone();
            open(cx, english.clone());
            until(cx, "the English conversation", |cx| conversation(cx, &english).is_some_and(|c| c.read(cx).transcript.opened)).await;
            send(cx, english.clone(), r#"#tool loopback_command {"description":"Run the test suite","command":"cargo test --workspace"}"#);
            until(cx, "the approval card", |cx| conversation(cx, &english).is_some_and(|c| c.read(cx).pending_approval(cx).is_some())).await;
            pause(800).await;
            cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui3-approval.png") });
            cx.update(|cx| conversation(cx, &english).unwrap().update(cx, |c, cx| {
                let key = c.pending_approval(cx).unwrap().request.key;
                c.answer(key, Answer::AllowedOnce, cx);
            }));
            until(cx, "the tool turn", |cx| settled(cx, &english)).await;
            send(cx, english.clone(), "Summarize the results:\n1. **Unit tests** passed\n2. *Docs* need `README.md` updates\n\n> Keep the changelog short.");
            until(cx, "the English turn", |cx| settled(cx, &english) && conversation(cx, &english).unwrap().read(cx).transcript.rows().len() >= 5).await;
            cx.update(|cx| conversation(cx, &english).unwrap().update(cx, |c, cx| c.toggle("tool:call-1", cx)));
            pause(800).await;
            cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui3-english.png") });

            cx.update(|cx| cx.dispatch_action(&Quit));
            until(cx, "the quit", |cx| cx.global::<ShellApp>().quit_after_close.is_some()).await;
            cx.update(|cx| println!("quit: backend closed first = {:?}", cx.global::<ShellApp>().quit_after_close));
        })
        .detach();
    });
}
