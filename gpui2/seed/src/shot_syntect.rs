//! `gpui-syntect-shot HOME OUTDIR` (farm-only): the real app on a seeded
//! profile, one turn whose echoed reply holds Rust, Python and TypeScript
//! fences, saved once every block's highlighting has landed:
//! gpui-syntect.png.
//! Each frame is drawn right before it is read (gpui2b: a stopped display
//! link otherwise returns an old frame); then the shell's Quit.
use desktop_gpui::{
    host::{MountOptions, ShellHost},
    model::{highlight, transcript::Row},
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

const PROMPT: &str = "Highlight check\n```rust\n// Sum the even numbers.\nfn even_sum(values: &[i64]) -> i64 {\n    values.iter().filter(|v| *v % 2 == 0).sum()\n}\n```\n```python\ndef greet(name: str) -> str:\n    \"\"\"Say hello.\"\"\"\n    return f\"Hello, {name}!\"\n```\n```ts\nexport const answer: number = 42\nconsole.log(`answer=${answer}`, true)\n```";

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
            let id = host.create_session(None, Some(project.clone())).await.unwrap();
            cx.update(|cx| {
                let main = cx.global::<ShellApp>().main.unwrap();
                main.update(cx, |shell, _, cx| shell.select_session(&id, cx)).unwrap();
            });
            until(cx, "the conversation", |cx| conversation(cx, &id).is_some_and(|c| c.read(cx).transcript.opened)).await;
            cx.update(|cx| {
                let main = cx.global::<ShellApp>().main.unwrap();
                main.update(cx, |shell, window, cx| {
                    let conversation = shell.conversations.get(&id).unwrap().clone();
                    conversation.update(cx, |c, cx| c.submit(PROMPT.into(), window, cx));
                })
                .unwrap();
            });
            until(cx, "the turn", |cx| conversation(cx, &id).is_some_and(|c| {
                let c = c.read(cx);
                c.transcript.opened && !c.transcript.running && !c.machine.sending() && c.transcript.echoes().is_empty() && c.transcript.rows().len() == 2
            }))
            .await;
            let key = cx.update(|cx| match conversation(cx, &id).unwrap().read(cx).transcript.rows()[1].clone() {
                Row::Text { key, .. } => key,
                other => panic!("{other:?}"),
            });
            // Blocks 1..=3 of the reply are the fences; wait until each is coloured.
            until(cx, "the highlighting", |cx| {
                if let Some(w) = main_window(cx) { let _ = w.update(cx, |_, window, cx| { window.refresh(); window.draw(cx).clear(cx) }); }
                (1..=3).all(|at| highlight::latest(&format!("{key}.{at}")).is_some_and(|r| !r.spans.is_empty() && !r.text.contains("```")))
            })
            .await;
            pause(800).await;
            cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui-syntect.png") });
            pause(300).await;
            cx.update(|cx| { let w = main_window(cx).unwrap(); save(cx, w, &out, "gpui-syntect-again.png") });

            cx.update(|cx| cx.dispatch_action(&Quit));
            until(cx, "the quit", |cx| cx.global::<ShellApp>().quit_after_close.is_some()).await;
            cx.update(|cx| println!("quit: backend closed first = {:?}", cx.global::<ShellApp>().quit_after_close));
        })
        .detach();
    });
}
