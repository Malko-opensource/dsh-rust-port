use ported_runtime::launch_environment::{
    launch_environment_of, HostEnvironment, Layer, Snapshot, Source,
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{env, io, path::PathBuf, process::Command};

#[derive(Deserialize)]
struct Query {
    name: String,
    sources: Option<Vec<Source>>,
}
#[derive(Deserialize)]
struct InputLayer {
    source: Source,
    path: Option<PathBuf>,
    values: Vec<(String, String)>,
}
#[derive(Deserialize)]
struct Case {
    cwd: PathBuf,
    home: PathBuf,
    inherited: Vec<(String, String)>,
    queries: Vec<Query>,
    layers: Option<Vec<InputLayer>>,
}

fn answers(snapshot: &Snapshot, queries: &[Query]) -> Value {
    let values: Vec<_> = queries
        .iter()
        .map(|q| match &q.sources {
            Some(sources) => snapshot.get_from(&q.name, sources),
            None => snapshot.get(&q.name),
        })
        .collect();
    json!({"values": values, "ssh": snapshot.launched_through_ssh()})
}

fn capture(case: Case) -> Value {
    if let Some(layers) = case.layers {
        let inputs = layers.into_iter().map(|layer| Layer {
            source: layer.source,
            path: layer.path,
            values: layer.values,
        });
        let snapshot = Snapshot::from_layers(inputs, cfg!(windows));
        return answers(&launch_environment_of(Some(&snapshot)), &case.queries);
    }
    let mut warnings = Vec::new();
    let inherited = case
        .inherited
        .into_iter()
        .map(|(k, v)| (k.into(), v.into()))
        .collect();
    let host = HostEnvironment::from_inherited("dsh", &case.cwd, &case.home, inherited, |line| {
        warnings.push(line.to_owned())
    });
    let host = match host {
        Ok(host) => host,
        Err(error) => return json!({"error": error, "warnings": warnings}),
    };
    let mut child = Command::new(env::current_exe().expect("probe executable"));
    host.configure_child(&mut child);
    child
        .arg("--read-child")
        .args(case.queries.iter().map(|q| &q.name));
    let output = child.output().expect("start isolated environment probe");
    assert!(
        output.status.success(),
        "child process failed: {}",
        output.status
    );
    let child: Value = serde_json::from_slice(&output.stdout).expect("probe result");
    json!({"snapshot": answers(&host.snapshot, &case.queries), "child":child, "warnings":warnings})
}

fn main() {
    let mut args = env::args().skip(1);
    if args.next().as_deref() == Some("--read-child") {
        let snapshot = launch_environment_of(None);
        let values: Vec<_> = args
            .map(|name| snapshot.get(&name).map(|v| v.value.to_owned()))
            .collect();
        println!("{}", json!(values));
        return;
    }
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock()).expect("cases");
    serde_json::to_writer(
        io::stdout().lock(),
        &cases.into_iter().map(capture).collect::<Vec<_>>(),
    )
    .expect("answers");
}
