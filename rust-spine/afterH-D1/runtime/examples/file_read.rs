use ported_runtime::{
    fs_observation::{Actor, Agent, Binding, Observation, ObservationEvents, SessionOwner},
    patch_tool::{Call, FsCode, FsIssue, HostError, Info, SourceIntent, Target},
    read_tool::*,
    wire::{MaybeMissing, WireNumber, WireText},
    wire_json::WireJson,
};
use serde::{Deserialize, Serialize};
use serde_json::value::{to_raw_value, RawValue};
use std::{
    cell::RefCell,
    collections::BTreeMap,
    future::Future,
    io,
    pin::pin,
    task::{Context, Poll, Waker},
};

fn raw(value: impl Serialize) -> Box<RawValue> {
    to_raw_value(&value).unwrap()
}
fn doc(value: impl Serialize) -> WireJson {
    WireJson::from_raw(&raw(value)).unwrap()
}
fn ready<T>(f: impl Future<Output = T>) -> T {
    let mut f = pin!(f);
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("file-read fixture has no outstanding I/O"),
    }
}
enum Case {
    Window {
        chunks: Vec<WireText>,
        request: ReadWindow,
        path: WireText,
    },
    Language {
        path: WireText,
    },
    Extensions,
    Meta {
        value: WireJson,
    },
    Card {
        args: WireJson,
        result: WireJson,
    },
    Execute {
        args: WireJson,
        caps: Caps,
        fixture: Fixture,
    },
}
#[derive(Deserialize)]
struct Fixture {
    display: WireText,
    path: WireText,
    text: Vec<WireText>,
    size: Option<WireNumber>,
    #[serde(rename = "type")]
    kind: Option<String>,
    #[serde(default)]
    missing: bool,
    agent: Option<bool>,
    cwd: Option<WireText>,
    fail: Option<String>,
}
struct Host {
    f: Fixture,
    events: ObservationEvents,
    session: SessionOwner,
    signal: (),
    calls: RefCell<Vec<Box<RawValue>>>,
}
impl Host {
    fn log(&self, op: &str, args: impl Serialize) -> Call<(), ()> {
        self.calls.borrow_mut().push(raw(args));
        if self.f.fail.as_deref() == Some(op) {
            return Err(FsIssue::new(
                FsCode::V_FS_IO_ERROR,
                format!("provider {op}").as_str().into(),
            )
            .into());
        }
        Ok(())
    }
    fn target(&self) -> Target {
        Target {
            f_displayPath: self.f.display.clone(),
            f_targetKey: WireText::from("f-key").into(),
        }
    }
    fn check(&self, target: &Target, signal: Option<&()>) {
        assert_eq!(
            target.f_targetKey.value(),
            self.target().f_targetKey.value()
        );
        assert!(std::ptr::eq(signal.unwrap(), &self.signal));
    }
    fn binding(&self) -> Binding<'_> {
        Binding {
            events: &self.events,
            actor: Some(Actor {
                agent: self.agent().map(|session| Agent {
                    session: Some(session),
                }),
            }),
        }
    }
}
impl ExecutionDirectory for Host {
    type Error = ();
    type Agent = SessionOwner;
    type Signal = ();
    fn agent(&self) -> Option<&SessionOwner> {
        (self.f.agent != Some(false)).then_some(&self.session)
    }
    fn signal(&self) -> Option<&()> {
        Some(&self.signal)
    }
    async fn ensure_directory(&self, a: &SessionOwner, s: Option<&()>) -> Call<WireText, ()> {
        assert!(std::ptr::eq(a, &self.session) && std::ptr::eq(s.unwrap(), &self.signal));
        self.log("ensure", ["ensure"])?;
        Ok(self.f.cwd.clone().unwrap_or_else(|| "session-dir".into()))
    }
}
impl ReadTargetHost for Host {
    async fn resolve(&self, path: &WireText, o: ResolveOptions<'_, ()>) -> Call<Target, ()> {
        assert!(std::ptr::eq(o.signal.unwrap(), &self.signal));
        self.log("resolve", ("resolve", path, o.cwd))?;
        Ok(self.target())
    }
    async fn stat(&self, t: &Target, s: Option<&()>) -> Call<Option<Info>, ()> {
        self.check(t, s);
        self.log("stat", ["stat"])?;
        if self.f.missing {
            return Ok(None);
        }
        let kind = self.f.kind.as_deref().unwrap_or("file");
        let mut info: Info = serde_json::from_str(
            raw(serde_json::json!({"type":kind,"version":"stat-version"})).get(),
        )
        .unwrap();
        info.f_size = self
            .f
            .size
            .map_or(MaybeMissing::Missing, MaybeMissing::Present);
        Ok(Some(info))
    }
    fn observation_binding(&self) -> Option<Binding<'_>> {
        Some(self.binding())
    }
    fn observed(&self, t: &Target, v: &Observation) -> Call<(), ()> {
        self.log("observed", ("observed", v))?;
        self.binding().observed(t, v);
        Ok(())
    }
}
struct Chunks<'a> {
    host: &'a Host,
    index: usize,
}
impl TextChunks for Chunks<'_> {
    type Error = ();
    async fn next_chunk(&mut self) -> Call<Option<WireText>, ()> {
        self.host
            .log(&format!("next:{}", self.index), ("next", self.index))?;
        let text = self.host.f.text.get(self.index).cloned();
        self.index += 1;
        Ok(text)
    }
}
impl TextReadHost for Host {
    type Chunks<'a> = Chunks<'a>;
    async fn read_text(&self, t: &Target, s: Option<&()>) -> Call<WireText, ()> {
        self.check(t, s);
        self.log("read", ["read"])?;
        Ok(WireText(
            self.f
                .text
                .iter()
                .flat_map(|t| t.0.iter().copied())
                .collect(),
        ))
    }
    async fn stream_text<'a>(&'a self, t: &'a Target, s: Option<&'a ()>) -> Call<Chunks<'a>, ()> {
        self.check(t, s);
        self.log("stream", ["stream"])?;
        Ok(Chunks {
            host: self,
            index: 0,
        })
    }
    fn process_path(&self, t: &Target) -> Call<WireText, ()> {
        assert_eq!(t.f_displayPath, self.f.display);
        self.log("process", ["process"])?;
        Ok(self.f.path.clone())
    }
}
#[derive(Serialize)]
struct Failure {
    name: &'static str,
    code: &'static str,
    message: WireText,
}
fn fs_error(issue: FsIssue) -> Failure {
    Failure {
        name: "FsError",
        code: issue.code.as_str(),
        message: issue.error.message,
    }
}
struct Registry(Option<ReadTool>);
impl Registrar for Registry {
    fn register(&mut self, tool: ReadTool) {
        assert!(self.0.replace(tool).is_none());
    }
}
fn execute(args: WireJson, caps: Caps, fixture: Fixture) -> Box<RawValue> {
    let host = Host {
        f: fixture,
        events: ObservationEvents::default(),
        session: SessionOwner::default(),
        signal: (),
        calls: RefCell::default(),
    };
    let _mount = host.events.mount();
    let mut registry = Registry(None);
    apply_read_tool(&mut registry, caps);
    let tool = registry.0.unwrap();
    let mut data = BTreeMap::new();
    data.insert("descriptor", raw(tool.descriptor()));
    data.insert("call", raw(tool.present_call(&args)));
    data.insert("safe", raw(tool.is_concurrency_safe(&args)));
    match ready(tool.execute(&host, &args)) {
        Ok(value) => {
            let content = tool
                .render(&validate_read_args(&args).unwrap(), &value)
                .unwrap();
            let meta = tool.presentation_meta(&value);
            let result = doc(BTreeMap::from([
                ("content", raw(&content)),
                ("meta", raw(&meta)),
                ("isError", raw(false)),
            ]));
            data.insert("card", raw(tool.present_result(&args, result.root())));
            data.insert("value", raw(value));
            data.insert("content", raw(content));
            data.insert("meta", raw(meta));
        }
        Err(ReadError::Arguments(e)) => {
            data.insert("error", raw(e));
        }
        Err(ReadError::Host(HostError::Filesystem(e))) => {
            data.insert("error", raw(fs_error(e)));
        }
        Err(ReadError::Host(HostError::Other(()))) => panic!("unexpected fixture error"),
    }
    data.insert("calls", raw(&*host.calls.borrow()));
    let target = host.target();
    let guard = match ready(host.binding().source_intent(&target, SourceIntent::Edit)) {
        Ok(Some(v)) => raw(BTreeMap::from([("version", raw(v))])),
        Ok(None) => panic!("policy should decide"),
        Err(e) => raw(BTreeMap::from([
            ("code", raw(e.code.as_str())),
            ("message", raw(e.error.message)),
        ])),
    };
    data.insert("guard", guard);
    raw(data)
}
fn run(case: Case) -> Box<RawValue> {
    match case {
        Case::Window {
            chunks,
            request,
            path,
        } => match build_window(chunks.iter().map(|s| s.0.as_slice()), &request, &path) {
            Ok(v) => raw(BTreeMap::from([("value", raw(v))])),
            Err(e) => raw(BTreeMap::from([("error", raw(fs_error(e)))])),
        },
        Case::Language { path } => raw((language_for_path(&path), lang_from_path(&path))),
        Case::Extensions => raw(CODE_HIGHLIGHT_EXTENSIONS),
        Case::Meta { value } => raw(read_meta_from_meta(value.root())),
        Case::Card { args, result } => {
            raw(ReadTool::default().present_result(&args, result.root()))
        }
        Case::Execute {
            args,
            caps,
            fixture,
        } => execute(args, caps, fixture),
    }
}
// Keep serde_json's raw deserializer for each field. Internally tagged/flattened
// enums buffer values first, which would discard lone UTF-16 surrogate escapes.
fn decode(src: &str) -> serde_json::Result<Case> {
    #[derive(Deserialize)]
    struct Tag {
        op: String,
    }
    #[derive(Deserialize)]
    struct Input {
        args: WireJson,
        caps: Caps,
    }
    #[derive(Deserialize)]
    struct WindowInput {
        chunks: Vec<WireText>,
        request: ReadWindow,
        path: WireText,
    }
    #[derive(Deserialize)]
    struct Path {
        path: WireText,
    }
    #[derive(Deserialize)]
    struct Meta {
        value: WireJson,
    }
    #[derive(Deserialize)]
    struct Card {
        args: WireJson,
        result: WireJson,
    }
    let tag: Tag = serde_json::from_str(src)?;
    Ok(match tag.op.as_str() {
        "window" => {
            let WindowInput {
                chunks,
                request,
                path,
            } = serde_json::from_str(src)?;
            Case::Window {
                chunks,
                request,
                path,
            }
        }
        "language" => Case::Language {
            path: serde_json::from_str::<Path>(src)?.path,
        },
        "extensions" => Case::Extensions,
        "meta" => Case::Meta {
            value: serde_json::from_str::<Meta>(src)?.value,
        },
        "card" => {
            let Card { args, result } = serde_json::from_str(src)?;
            Case::Card { args, result }
        }
        "execute" => {
            let Input { args, caps } = serde_json::from_str(src)?;
            Case::Execute {
                args,
                caps,
                fixture: serde_json::from_str(src)?,
            }
        }
        _ => return Err(serde::de::Error::custom("unknown file read fixture")),
    })
}
fn main() -> serde_json::Result<()> {
    let cases: Vec<Box<RawValue>> = serde_json::from_reader(io::stdin().lock())?;
    let results = cases
        .into_iter()
        .map(|r| decode(r.get()).map(run))
        .collect::<Result<Vec<_>, _>>()?;
    serde_json::to_writer(io::stdout().lock(), &results)
}
