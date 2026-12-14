use ported_runtime::{
    desktop_locale,
    desktop_profile::DesktopProfile,
    desktop_recovery::{self, Report},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{io, path::PathBuf};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
enum Case {
    Repair {
        dir: PathBuf,
        bundles: Vec<String>,
        timestamp: i64,
    },
    Boot {
        home: PathBuf,
    },
    Dialog {
        language: String,
        error: String,
        status: String,
        path: Option<PathBuf>,
    },
}
fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let rows:Vec<Value>=cases.into_iter().map(|case|match case{
        Case::Repair{dir,bundles,timestamp}=>match desktop_recovery::sanitize_profile("test",&dir,&bundles,timestamp){
            Ok(backup)=>json!({"ok":true,"backup":backup.and_then(|p|p.file_name().map(|s|s.to_string_lossy().into_owned()))}),
            Err(_)=>json!({"ok":false}),
        },
        Case::Boot{home}=>json!(DesktopProfile::open_for_host(&home).is_ok()),
        Case::Dialog{language,error,status,path}=>{
            let m=desktop_locale::resolve(&language).messages;
            let report=match status.as_str(){"ready"=>Report::Ready(path.unwrap()),"pending"=>Report::Pending,"failed"=>Report::Failed,_=>panic!("unknown fixture state")};
            let d=desktop_recovery::dialog(&error,m,m.fatalSummary,&report);
            json!({"title":d.title,"message":d.message,"detail":d.detail,"buttons":d.buttons.iter().map(|(label,_)|label).collect::<Vec<_>>(),"defaultId":desktop_recovery::DEFAULT_BUTTON,"cancelId":desktop_recovery::CANCEL_BUTTON})
        }
    }).collect();
    serde_json::to_writer(io::stdout().lock(), &rows).unwrap();
}
