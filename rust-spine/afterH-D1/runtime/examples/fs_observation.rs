//! Replay the same owner, actor, and context lifetimes as the pinned event bus.
use ported_runtime::{
    fs_observation::{
        self as policy, Actor, Agent, Binding, Listener, Mount, Observation, ObservationEvents,
        Registrar, SessionOwner,
    },
    patch_tool::{FsIssue, SourceIntent, Target, Version, WriteIntent},
    wire::WireText,
};
use serde::{Deserialize, Serialize};
use serde_json::value::{to_raw_value, RawValue};
use std::{
    collections::HashMap,
    future::Future,
    io,
    pin::pin,
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    task::{Context, Poll, Waker},
};

#[derive(Deserialize)]
struct During {
    version: Option<Version>,
}
#[derive(Deserialize)]
struct Action {
    op: String,
    #[serde(default)]
    context: u32,
    #[serde(default)]
    id: u32,
    actor: Option<String>,
    key: Option<WireText>,
    display: Option<WireText>,
    version: Option<Version>,
    during: Option<During>,
}
#[derive(Serialize)]
struct Guard {
    version: Version,
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut pinned = pin!(future);
    match pinned
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(value) => value,
        Poll::Pending => panic!("observation decisions only read session memory"),
    }
}
fn raw(value: impl Serialize) -> Box<RawValue> {
    to_raw_value(&value).unwrap()
}
fn observation(version: Option<Version>) -> Observation {
    version.map_or_else(Observation::from_absent, Observation::from_present)
}

fn tap(events: &ObservationEvents, hits: &Arc<AtomicUsize>) -> Mount {
    events.register(|ctx| {
        let count = Arc::clone(hits);
        ctx.on(
            "fs/write-intent",
            Listener::Write(Arc::new(move |_, _| {
                count.fetch_add(1, Ordering::SeqCst);
                Box::pin(async { Ok(Some(WriteIntent::from_createIfAbsent())) })
            })),
        );
        for event in ["fs/edit-intent", "fs/delete-intent"] {
            let count = Arc::clone(hits);
            ctx.on(
                event,
                Listener::Source(Arc::new(move |_, _| {
                    count.fetch_add(1, Ordering::SeqCst);
                    Box::pin(async { Ok(Some(Version::new("tap".into()))) })
                })),
            );
        }
        let count = Arc::clone(hits);
        ctx.on(
            "fs/observed",
            Listener::Observed(Arc::new(move |_, _, _| {
                count.fetch_add(1, Ordering::SeqCst);
            })),
        );
    })
}

fn scene(actions: Vec<Action>) -> Vec<Box<RawValue>> {
    let mut contexts = HashMap::<u32, ObservationEvents>::new();
    let mut mounts = HashMap::<u32, Mount>::new();
    let mut sessions = HashMap::<String, SessionOwner>::new();
    let hits = Arc::new(AtomicUsize::new(0));
    let mut answers = Vec::new();
    for a in actions {
        let owner = a.actor.as_deref().unwrap_or("A");
        let ctx = contexts.entry(a.context).or_default();
        let target = Target {
            f_targetKey: a.key.unwrap_or_else(|| "key".into()).into(),
            f_displayPath: a.display.unwrap_or_else(|| "file.txt".into()),
        };
        let actor = match owner {
            "none" => None,
            "noAgent" => Some(Actor::default()),
            "noSession" => Some(Actor {
                agent: Some(Agent::default()),
            }),
            name => Some(Actor {
                agent: Some(Agent {
                    session: Some(sessions.entry(name.to_owned()).or_default()),
                }),
            }),
        };
        let binding = Binding { events: ctx, actor };
        let during = || {
            if let Some(step) = &a.during {
                binding.observed(&target, &observation(step.version.clone()));
            }
        };
        let decision: Result<Box<RawValue>, FsIssue> = match a.op.as_str() {
            "mount" => {
                mounts.insert(a.id, ctx.mount());
                Ok(raw(()))
            }
            "tap" => {
                mounts.insert(a.id, tap(ctx, &hits));
                Ok(raw(()))
            }
            "dispose" => {
                drop(mounts.remove(&a.id).expect("active mount"));
                Ok(raw(()))
            }
            "forget" => {
                sessions.remove(owner);
                Ok(raw(()))
            }
            "observed" => {
                binding.observed(&target, &observation(a.version));
                Ok(raw(()))
            }
            "write" => {
                let pending = binding.write_intent(&target);
                during();
                ready(pending).map(raw)
            }
            "edit" | "delete" => {
                let intent = if a.op == "edit" {
                    SourceIntent::Edit
                } else {
                    SourceIntent::Delete
                };
                let pending = binding.source_intent(&target, intent);
                during();
                ready(pending).map(|value| raw(value.map(|version| Guard { version })))
            }
            _ => panic!("unknown observation action"),
        };
        let count = hits.load(Ordering::SeqCst);
        answers.push(match decision {
            Ok(value) => raw(("ok", value, count)),
            Err(issue) => raw(("error", issue.code.as_str(), issue.error.message, count)),
        });
    }
    answers
}

#[derive(Default)]
struct RegistrationLog(Vec<(&'static str, &'static str)>);
impl Registrar for RegistrationLog {
    fn on(&mut self, event: &'static str, _handler: Listener) {
        self.0.push(("on", event));
    }
    fn effect(&mut self, label: &'static str, _cleanup: Box<dyn FnOnce() + Send + Sync>) {
        self.0.push(("effect", label));
    }
}
#[derive(Serialize)]
struct Output {
    name: &'static str,
    registrations: Vec<(&'static str, &'static str)>,
    scenes: Vec<Vec<Box<RawValue>>>,
}
fn main() -> serde_json::Result<()> {
    let scenes: Vec<Vec<Action>> = serde_json::from_reader(io::stdin().lock())?;
    let mut log = RegistrationLog::default();
    policy::apply(&mut log);
    serde_json::to_writer(
        io::stdout().lock(),
        &Output {
            name: policy::PLUGIN_NAME,
            registrations: log.0,
            scenes: scenes.into_iter().map(scene).collect(),
        },
    )
}
