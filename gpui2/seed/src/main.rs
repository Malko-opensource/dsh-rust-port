//! `gpui2-seed HOME`: two Workspaces, three Sessions (two prompted through
//! the loopback model), then a clean Host shutdown.
use desktop_gpui::host::{MountOptions, ShellHost};
use std::time::Duration;

fn main() {
    // A timeout or failed capture prints its reason and exits 1: a panic
    // inside the AppKit run loop would abort (SIGABRT) and raise the macOS
    // crash dialog in front of the user.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("FAILED: {info}");
        std::process::exit(1);
    }));
    let home = std::path::PathBuf::from(std::env::args().nth(1).expect("HOME"));
    std::fs::create_dir_all(&home).unwrap();
    let home = std::fs::canonicalize(home).unwrap();
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = ShellHost::start().unwrap();
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        host.mount(home.clone(), MountOptions { loopback: true }).await.unwrap();
        // A stored key: the app opens the workspace, not the welcome window.
        assert!(host.save_api_key("sk-gpui2b-seed".into()).await.unwrap());
        let mut spaces = Vec::new();
        for name in ["atlas-app", "notes"] {
            let dir = home.join("projects").join(name);
            std::fs::create_dir_all(&dir).unwrap();
            spaces.push(host.create_workspace(dir).await.unwrap());
        }
        for (space, text) in [(0, "README 정리해줘"), (0, "Fix the login flow"), (1, "Weekly notes summary")] {
            let id = host.create_session(Some(spaces[space].clone()), None).await.unwrap();
            host.prompt(id.clone(), format!("seed-{id}"), text.into()).await.unwrap();
            tokio::time::sleep(Duration::from_millis(1500)).await;
        }
        tokio::time::sleep(Duration::from_millis(1500)).await;
        host.shutdown().await;
    });
    println!("seeded {}", home.display());
}
