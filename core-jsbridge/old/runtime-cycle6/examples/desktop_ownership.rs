use ported_runtime::desktop_ownership::{with_profile_lock, DesktopPaths};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{fs, io, path::PathBuf};
#[derive(Deserialize)]
struct Case {
    home: PathBuf,
    fail: bool,
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let rows:Vec<Value>=cases.into_iter().map(|c|{
        let paths=DesktopPaths::from_home(&c.home);
        let mut ran=false;let mut own_pid=false;let mut nested=None;
        let outcome=with_profile_lock(&paths,||{
            ran=true;
            own_pid=fs::read_to_string(&paths.lock).ok()==Some(format!("{}\n",std::process::id()));
            nested=with_profile_lock(&paths,||Ok(())).err();
            if c.fail{Err("operation refused".into())}else{Ok(())}
        });
        json!({"profile":paths.profile.strip_prefix(&c.home).unwrap(),"lock":paths.lock.strip_prefix(&c.home).unwrap(),
            "ran":ran,"ownPid":own_pid,"nested":nested,"error":outcome.err()})
    }).collect();
    serde_json::to_writer(io::stdout().lock(), &rows).unwrap();
}
