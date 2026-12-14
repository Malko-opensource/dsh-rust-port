//! Probe: print the follow frames of one loopback turn (spike development aid).
use gpui_spike::host::SpikeHost;

#[test]
fn print_frames() {
    let dir = tempfile::tempdir_in(env!("CARGO_MANIFEST_DIR").to_owned() + "/work").unwrap();
    let home = dunce::canonicalize(dir.path()).unwrap();
    // SAFETY: the only test in this binary; set before any Host thread starts.
    unsafe { std::env::set_var("DSH_HOME", &home) };
    let host = SpikeHost::start().unwrap();
    let rt = tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap();
    rt.block_on(async {
        let facts = host.mount(home.clone(), true).await.unwrap();
        eprintln!("facts {facts:?}");
        let id = host.create_session(home.join("project")).await.unwrap();
        let mut frames = host.follow(id.clone()).await.unwrap();
        host.prompt(id.clone(), "r1".into(), "안녕 hello".into()).await.unwrap();
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(10);
        while let Ok(Some(frame)) = tokio::time::timeout_at(deadline, frames.recv()).await {
            eprintln!("FRAME {}", frame.unwrap());
        }
        eprintln!("LIST {}", host.call("session/list".into(), "{}".into()).await.unwrap());
        host.shutdown().await;
    });
}
