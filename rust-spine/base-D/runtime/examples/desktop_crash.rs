// Windows comparison runner. Both implementations receive the same observed process facts.
use ported_runtime::desktop_recovery::{
    prune_reports_to, CrashApp, CrashPhase, CrashReport, CrashSource, RendererConsoleTail,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{io, path::PathBuf};

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
enum Case {
    Console {
        limit: usize,
        lines: Vec<String>,
    },
    Report {
        dir: PathBuf,
        time: String,
        source: CrashSource,
        phase: CrashPhase,
        pid: u32,
        diagnostic: String,
        host: Option<String>,
        console: Vec<String>,
        planned: bool,
    },
    Prune {
        dir: PathBuf,
        retained: usize,
    },
}

fn main() {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).unwrap();
    let output: Vec<Value> = cases
        .into_iter()
        .map(|case| match case {
            Case::Console { limit, lines } => {
                let mut tail = RendererConsoleTail::new(limit);
                json!(lines
                    .into_iter()
                    .map(|line| {
                        tail.push(line);
                        tail.snapshot()
                    })
                    .collect::<Vec<_>>())
            }
            Case::Report {
                dir,
                time,
                source,
                phase,
                pid,
                diagnostic,
                host,
                console,
                planned,
            } => {
                let report = CrashReport {
                    time: time.parse().unwrap(),
                    source,
                    phase,
                    error: &diagnostic,
                    host_diagnostic: host.as_deref(),
                    renderer_console: &console,
                    operation_history_planned: planned,
                    app: CrashApp {
                        name: "Atlas",
                        version: "1.2.3",
                        platform: "win32",
                        arch: "x64",
                        shell: "Tauri fixture",
                        runtime: "Rust fixture",
                        locale: "ko",
                        pid,
                    },
                };
                json!({ "name": report.file_name(), "saved": report.write(&dir).is_ok() })
            }
            Case::Prune { dir, retained } => json!(prune_reports_to(&dir, retained).is_ok()),
        })
        .collect();
    serde_json::to_writer(io::stdout().lock(), &output).unwrap();
}
