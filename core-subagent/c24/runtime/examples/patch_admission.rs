//! Replay the responses captured from the pinned TS executor. The Windows
//! verifier compares our actual calls (including arguments) and report.
use ported_runtime::{
    fs_observation::{Actor, Agent, Binding, Mount, Observation, ObservationEvents, SessionOwner},
    fs_patch::PatchHunk,
    patch_tool::*,
    wire::WireText,
};
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::value::{to_raw_value, RawValue};
use std::{
    cell::RefCell,
    collections::VecDeque,
    future::Future,
    io,
    pin::pin,
    task::{Context, Poll, Waker},
};

#[derive(Deserialize)]
struct Case {
    patch: WireText,
    tape: VecDeque<Step>,
    binding: Option<BindingInput>,
}
#[derive(Deserialize)]
struct Seed {
    target: Target,
    observation: Observation,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct BindingInput {
    mounted: bool,
    owner: bool,
    other_session: bool,
    seeds: Vec<Seed>,
}
struct Policy {
    events: ObservationEvents,
    _mount: Option<Mount>,
    owner: Option<SessionOwner>,
}
impl Policy {
    fn new(input: BindingInput) -> Self {
        let events = ObservationEvents::default();
        let mount = input.mounted.then(|| events.mount());
        let seed_owner = SessionOwner::default();
        let seed_binding = Binding {
            events: &events,
            actor: Some(Actor {
                agent: Some(Agent {
                    session: Some(&seed_owner),
                }),
            }),
        };
        for seed in input.seeds {
            seed_binding.observed(&seed.target, &seed.observation);
        }
        let owner = input.owner.then(|| {
            if input.other_session {
                SessionOwner::default()
            } else {
                seed_owner
            }
        });
        Self {
            events,
            _mount: mount,
            owner,
        }
    }
    fn binding(&self) -> Binding<'_> {
        Binding {
            events: &self.events,
            actor: self.owner.as_ref().map(|owner| Actor {
                agent: Some(Agent {
                    session: Some(owner),
                }),
            }),
        }
    }
}
#[derive(Deserialize)]
struct Step {
    op: String,
    value: Option<Box<RawValue>>,
    fault: Option<Fault>,
    defect: Option<WireText>,
}
#[derive(Deserialize)]
struct Fault {
    code: FsCode,
    message: WireText,
}
#[derive(Serialize)]
struct Invocation {
    op: String,
    args: Box<RawValue>,
}
struct Host {
    policy: Option<Policy>,
    tape: RefCell<VecDeque<Step>>,
    log: RefCell<Vec<Invocation>>,
}

impl Host {
    fn call<T: DeserializeOwned>(&self, op: &str, args: impl Serialize) -> Call<T, WireText> {
        self.log.borrow_mut().push(Invocation {
            op: op.into(),
            args: to_raw_value(&args).unwrap(),
        });
        let step = self
            .tape
            .borrow_mut()
            .pop_front()
            .expect("unexpected native service call");
        assert_eq!(step.op, op, "provider dispatch order");
        if let Some(err) = step.fault {
            return Err(FsIssue::new(err.code, err.message).into());
        }
        if let Some(err) = step.defect {
            return Err(HostError::Other(err));
        }
        let raw = step.value.as_deref().map_or("null", RawValue::get);
        Ok(serde_json::from_str(raw).unwrap_or_else(|e| panic!("{op}: {e}")))
    }
}

impl ReadHost for Host {
    type Error = WireText;
    fn observation_binding(&self) -> Option<Binding<'_>> {
        self.policy.as_ref().map(Policy::binding)
    }
    async fn session_cwd(&self) -> Call<Option<WireText>, WireText> {
        self.call("cwd", [] as [u8; 0])
    }
    async fn resolve(&self, path: &WireText, cwd: Option<&WireText>) -> Call<Target, WireText> {
        self.call("resolve", (path, cwd))
    }
    async fn lstat(
        &self,
        path: &WireText,
        cwd: Option<&WireText>,
    ) -> Call<Option<PathInfo>, WireText> {
        self.call("lstat", (path, cwd))
    }
    async fn stat(&self, target: &Target, signal: StatSignal) -> Call<Option<Info>, WireText> {
        self.call(
            "stat",
            (
                target,
                if signal == StatSignal::Tool {
                    "tool"
                } else {
                    "independent"
                },
            ),
        )
    }
    async fn read_text(&self, target: &Target) -> Call<WireText, WireText> {
        self.call("read", (target,))
    }
    async fn source_intent(
        &self,
        target: &Target,
        kind: SourceIntent,
    ) -> Call<Option<Version>, WireText> {
        if let Some(binding) = self.observation_binding() {
            return binding
                .source_intent(target, kind)
                .await
                .map_err(Into::into);
        }
        self.call(
            if kind == SourceIntent::Edit {
                "editIntent"
            } else {
                "deleteIntent"
            },
            (target,),
        )
    }
    async fn destination_intent(&self, target: &Target) -> Call<Option<WriteIntent>, WireText> {
        if let Some(binding) = self.observation_binding() {
            return binding.write_intent(target).await.map_err(Into::into);
        }
        self.call("writeIntent", (target,))
    }
    fn map_error(&self, issue: FsIssue) -> Result<FsIssue, WireText> {
        match self.call::<Fault>("mapError", (issue.code, &issue.error.message)) {
            Ok(v) => Ok(FsIssue::new(v.code, v.message)),
            Err(HostError::Other(e)) => Err(e),
            Err(HostError::Filesystem(_)) => panic!("unexpected mapper failure"),
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MoveReply {
    destination: WriteOutcome,
    source_before: Option<WireText>,
    source_deleted: bool,
    source_failure: Option<Fault>,
}

impl PatchHost for Host {
    fn aborted(&self) -> bool {
        self.call("aborted", [] as [u8; 0]).unwrap()
    }
    async fn write(
        &self,
        t: &Target,
        s: &WireText,
        g: Option<WriteIntent>,
    ) -> Call<WriteOutcome, WireText> {
        self.call("write", (t, s, g))
    }
    async fn edit(
        &self,
        t: &Target,
        h: &[PatchHunk],
        g: Option<Version>,
    ) -> Call<EditOutcome, WireText> {
        self.call("edit", (t, h, g))
    }
    async fn delete(&self, t: &Target, g: Option<Version>) -> Call<DeleteOutcome, WireText> {
        self.call("delete", (t, g))
    }
    async fn move_file(
        &self,
        t: &Target,
        d: &Target,
        h: &[PatchHunk],
        s: Option<Version>,
        w: Option<WriteIntent>,
    ) -> Call<Moved, WireText> {
        let r: MoveReply = self.call("move", (t, d, h, s, w))?;
        let source = if r.source_deleted {
            Ok(r.source_before)
        } else {
            let e = r.source_failure.expect("missing source failure");
            Err(FsIssue::new(e.code, e.message))
        };
        Ok(Moved {
            destination: r.destination,
            source,
        })
    }
    fn observed(&self, t: &Target, v: Option<Version>) -> Call<(), WireText> {
        if let Some(binding) = self.observation_binding() {
            binding.observed(
                t,
                &v.map_or_else(Observation::from_absent, Observation::from_present),
            );
            return Ok(());
        }
        self.call("observed", (t, v))
    }
    fn process_path(&self, t: &Target) -> Call<WireText, WireText> {
        self.call("processPath", (t,))
    }
}

#[derive(Serialize)]
struct Observed {
    calls: Vec<Invocation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    report: Option<Report>,
    #[serde(skip_serializing_if = "Option::is_none")]
    defect: Option<WireText>,
}

fn replay(case: Case) -> Observed {
    let host = Host {
        policy: case.binding.map(Policy::new),
        tape: RefCell::new(case.tape),
        log: RefCell::new(Vec::new()),
    };
    let result = {
        let mut task = pin!(execute_patch(&host, &case.patch));
        let mut cx = Context::from_waker(Waker::noop());
        match task.as_mut().poll(&mut cx) {
            Poll::Ready(r) => r,
            Poll::Pending => panic!("the replay service has no pending I/O"),
        }
    };
    assert!(
        host.tape.borrow().is_empty(),
        "missing native service calls"
    );
    let calls = host.log.into_inner();
    match result {
        Ok(report) => Observed {
            calls,
            report: Some(report),
            defect: None,
        },
        Err(e) => Observed {
            calls,
            report: None,
            defect: Some(e),
        },
    }
}

fn main() -> Result<(), serde_json::Error> {
    let cases: Vec<Case> = serde_json::from_reader(io::stdin().lock())?;
    serde_json::to_writer(
        io::stdout().lock(),
        &cases.into_iter().map(replay).collect::<Vec<_>>(),
    )
}
