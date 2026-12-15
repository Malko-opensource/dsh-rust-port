//! Windows differential driver. Input is a workspace storage unit and decoded calls.
use ported_runtime::{
    host_stream::HostStreams,
    wire::WireText,
    workspaces::{self, WorkspaceFeed, WorkspaceFile},
};
use serde::Deserialize;
use serde_json::{json, value::RawValue, Value};
use std::{fs, io, sync::Arc};
use uuid::Uuid;

#[derive(Deserialize)]
struct Call {
    endpoint: String,
    payload: Box<RawValue>,
    source: bool,
    workspace: bool,
}
#[derive(Deserialize)]
struct Input {
    home: WireText,
    storage: Box<RawValue>,
    calls: Vec<Call>,
}

async fn frame(streams: &HostStreams, id: Uuid) -> Value {
    serde_json::from_str(&streams.next(id).await.unwrap().expect("frame")).unwrap()
}
fn ready(mut value: Value) -> (Uuid, Value) {
    let id = Uuid::parse_str(value["clientId"].as_str().unwrap()).unwrap();
    assert_eq!(id.get_version_num(), 4);
    value.as_object_mut().unwrap().remove("clientId");
    (id, value)
}

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let input: Input = serde_json::from_reader(io::stdin().lock()).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let store = dir.path().join("workspaces.json");
    fs::write(&store, input.storage.get()).unwrap();
    let file = WorkspaceFeed::observe(WorkspaceFile::Json(store));
    let WorkspaceFile::Observed(feed) = &file else {
        unreachable!()
    };

    let mut failures = Vec::new();
    for call in input.calls {
        let streams = HostStreams::new(input.home.clone(), true, call.source);
        let result = streams.open(
            0,
            &call.endpoint,
            call.payload.get(),
            call.workspace.then(|| feed.clone()),
        );
        failures.push(serde_json::from_str::<Value>(&result.unwrap_err()).unwrap());
    }
    let streams = Arc::new(HostStreams::new(input.home, true, true));
    let open = |endpoint: &str| {
        streams
            .open(
                streams.generation(),
                endpoint,
                r#"{"args":{}}"#,
                Some(feed.clone()),
            )
            .unwrap()
    };
    let a = open("$events");
    let b = open("$events");
    let (aid, ar) = ready(frame(&streams, a).await);
    let (bid, br) = ready(frame(&streams, b).await);
    let args: Vec<_> = serde_json::from_str(r#"["session",{"x":[1,true,null]}]"#).unwrap();
    streams.emit("commands/change", &args).unwrap();
    let a_item = frame(&streams, a).await;
    let b_item = frame(&streams, b).await;

    let close_idle = streams.next(a);
    tokio::pin!(close_idle);
    tokio::select! { biased; _ = &mut close_idle => panic!("idle should block"), _ = std::future::ready(()) => {} }
    streams.close(a).unwrap();
    let closed = close_idle.await.unwrap().is_none();
    streams.emit("settings/document-updated", &[]).unwrap();
    let remaining = frame(&streams, b).await;
    let invalid: Vec<_> = serde_json::from_str("[-0]").unwrap();
    let lossless = streams.emit("commands/change", &invalid).unwrap_err();

    let ws = open("workspace/follow");
    let baseline = frame(&streams, ws).await;
    workspaces::unregister(&file, "b").unwrap();
    let order = frame(&streams, ws).await;
    let remove = frame(&streams, ws).await;
    let idle = streams.next(ws);
    tokio::pin!(idle);
    tokio::select! { biased; _ = &mut idle => panic!("idle should block"), _ = std::future::ready(()) => {} }
    let previous = streams.generation();
    streams.reset();
    let reset = idle.await.unwrap().is_none();
    let stale: Value = serde_json::from_str(
        &streams
            .open(previous, "$events", r#"{"args":{}}"#, None)
            .unwrap_err(),
    )
    .unwrap();
    let current = open("$events");
    let (cid, cr) = ready(frame(&streams, current).await);
    streams.retire();
    let retired: Value = serde_json::from_str(
        &streams
            .open(streams.generation(), "$events", r#"{"args":{}}"#, None)
            .unwrap_err(),
    )
    .unwrap();
    println!(
        "{}",
        json!({"failures":failures,"ready":[ar,br,cr],"distinct":aid!=bid && bid!=cid && aid!=cid,
        "events":[a_item,b_item,remaining],"closed":closed, "lossless":lossless,
        "workspace":[baseline,order,remove],"reset":reset,"stale":stale,"retired":retired})
    );
}
