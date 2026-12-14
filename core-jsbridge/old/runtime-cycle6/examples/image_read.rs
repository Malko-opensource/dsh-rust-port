use ported_runtime::{
    error_classes::{
        port_error_713e480fd4f9::AttachmentError, port_image_error_6e36199817e2::ImageInputError,
        NativeError,
    },
    fs_observation::{Binding, Observation},
    patch_tool::{Call, FsCode, FsIssue, HostError, Info, Target},
    read_image::{self as image, *},
    read_tool::{ExecutionDirectory, ReadTargetHost, ResolveOptions},
    wire::WireText,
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

fn raw(v: impl Serialize) -> Box<RawValue> {
    to_raw_value(&v).unwrap()
}
fn ready<T>(f: impl Future<Output = T>) -> T {
    let mut f = pin!(f);
    match f.as_mut().poll(&mut Context::from_waker(Waker::noop())) {
        Poll::Ready(v) => v,
        Poll::Pending => panic!("fixture has no outstanding I/O"),
    }
}
#[derive(Deserialize, Default)]
struct RouteConfig {
    provider: Option<WireText>,
    model: Option<WireText>,
}
impl RouteConfig {
    fn route(&self) -> Route<'_> {
        Route {
            provider: self.provider.as_ref(),
            model: self.model.as_ref(),
        }
    }
}
#[derive(Deserialize)]
struct SaveIssue {
    code: WireText,
    message: WireText,
    #[serde(default)]
    foreign: bool,
}
#[derive(Deserialize)]
struct Fixture {
    args: WireJson,
    display: WireText,
    path: WireText,
    bytes: Vec<u8>,
    header: RouteConfig,
    options: RouteConfig,
    mods: Option<Vec<WireText>>,
    limits: Limits,
    #[serde(rename = "ref")]
    saved: Box<RawValue>,
    #[serde(default)]
    missing: bool,
    kind: Option<String>,
    fail: Option<String>,
    save: Option<SaveIssue>,
    agent: Option<bool>,
    store: Option<bool>,
    registry: Option<bool>,
}
struct Host {
    f: Fixture,
    calls: RefCell<Vec<Box<RawValue>>>,
    signal: bool,
}
impl Host {
    fn log(&self, op: &str, data: impl Serialize) -> Call<(), ()> {
        self.calls.borrow_mut().push(raw(data));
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
    fn check(&self, t: &Target, s: Option<&bool>) {
        assert_eq!(t.f_displayPath, self.f.display);
        assert!(std::ptr::eq(s.unwrap(), &self.signal));
    }
}
impl ExecutionDirectory for Host {
    type Error = ();
    type Agent = RouteConfig;
    type Signal = bool;
    fn agent(&self) -> Option<&RouteConfig> {
        (self.f.agent != Some(false)).then_some(&self.f.options)
    }
    fn signal(&self) -> Option<&bool> {
        Some(&self.signal)
    }
    async fn ensure_directory(&self, a: &RouteConfig, s: Option<&bool>) -> Call<WireText, ()> {
        assert!(std::ptr::eq(a, &self.f.options) && std::ptr::eq(s.unwrap(), &self.signal));
        self.log("ensure", ["ensure"])?;
        Ok("cwd".into())
    }
}
impl ReadTargetHost for Host {
    async fn resolve(&self, p: &WireText, o: ResolveOptions<'_, bool>) -> Call<Target, ()> {
        assert!(std::ptr::eq(o.signal.unwrap(), &self.signal));
        self.log("resolve", ("resolve", p, o.cwd))?;
        Ok(self.target())
    }
    async fn stat(&self, t: &Target, s: Option<&bool>) -> Call<Option<Info>, ()> {
        self.check(t, s);
        self.log("stat", ["stat"])?;
        if self.f.missing {
            return Ok(None);
        }
        let info = serde_json::json!({"type":self.f.kind.as_deref().unwrap_or("file"),"version":"stat-version","size":50000});
        Ok(Some(serde_json::from_str(raw(info).get()).unwrap()))
    }
    fn observation_binding(&self) -> Option<Binding<'_>> {
        None
    }
    fn observed(&self, t: &Target, v: &Observation) -> Call<(), ()> {
        assert_eq!(t.f_displayPath, self.f.display);
        self.log("observed", ("observed", v))
    }
}
impl AttachmentStore for Host {
    type Error = ();
    fn limits(&self) -> &Limits {
        &self.f.limits
    }
    async fn save_image(
        &self,
        b: Vec<u8>,
        m: MediaType,
        n: WireText,
    ) -> Result<AttachmentRef, SaveError<()>> {
        self.log("save", ("save", b, m, n)).unwrap();
        if let Some(s) = &self.f.save {
            return Err(SaveError::Native(if s.foreign {
                ImageInputError(&s.message, &s.code, None)
            } else {
                AttachmentError(&s.message, &s.code, None)
            }));
        }
        Ok(serde_json::from_str(self.f.saved.get()).unwrap())
    }
}
impl ModelRegistry<bool> for Host {
    type Error = ();
    async fn resolve_input_modalities(
        &self,
        p: &WireText,
        m: &WireText,
        s: Option<&bool>,
    ) -> Call<Option<Vec<WireText>>, ()> {
        assert!(std::ptr::eq(s.unwrap(), &self.signal));
        self.log("model", ("model", p, m))?;
        Ok(self.f.mods.clone())
    }
}
impl ImageHost for Host {
    type Store = Host;
    type Models = Host;
    fn attachments(&self) -> Option<&Host> {
        self.log("get", ["get", "attachments"]).unwrap();
        (self.f.store != Some(false)).then_some(self)
    }
    fn models(&self) -> Option<&Host> {
        self.log("get", ["get", "llm"]).unwrap();
        (self.f.registry != Some(false)).then_some(self)
    }
    fn request_route<'a>(&'a self, a: &'a RouteConfig) -> Route<'a> {
        assert!(std::ptr::eq(a, &self.f.options));
        self.f.header.route()
    }
    fn agent_route<'a>(&'a self, a: &'a RouteConfig) -> Route<'a> {
        a.route()
    }
    async fn read_bytes(&self, t: &Target, s: Option<&bool>, cap: f64) -> Call<Vec<u8>, ()> {
        self.check(t, s);
        self.log("read", ("read", cap))?;
        Ok(self.f.bytes.clone())
    }
    fn process_path(&self, t: &Target) -> Call<WireText, ()> {
        assert_eq!(t.f_displayPath, self.f.display);
        self.log("process", ["process"])?;
        Ok(self.f.path.clone())
    }
}
fn describe(e: &NativeError) -> Box<RawValue> {
    let mut fields = BTreeMap::from([
        ("name", raw(e.name())),
        ("code", raw(e.field("code"))),
        ("message", raw(&e.message)),
    ]);
    if let Some(c) = &e.cause {
        fields.insert("cause", describe(c.downcast_ref::<NativeError>().unwrap()));
    }
    raw(fields)
}
struct Registered(Option<ImageReadTool>);
impl image::Registrar for Registered {
    fn register(&mut self, t: ImageReadTool) {
        assert!(self.0.replace(t).is_none())
    }
}
fn run(f: Fixture) -> Box<RawValue> {
    let host = Host {
        f,
        calls: RefCell::default(),
        signal: true,
    };
    let mut registry = Registered(None);
    apply_read_image_tool(&mut registry);
    let tool = registry.0.unwrap();
    let args = &host.f.args;
    let mut data = BTreeMap::from([
        ("descriptor", raw(tool.descriptor())),
        ("safe", raw(tool.is_concurrency_safe(args))),
        ("call", raw(tool.present_call(args))),
        ("sniff", raw(sniff_image_media_type(&host.f.bytes))),
        (
            "declared",
            raw(args
                .root()
                .member("file_path")
                .and_then(|v| v.text())
                .and_then(image_media_type_for_path)),
        ),
    ]);
    match ready(tool.execute(&host, args)) {
        Ok(value) => {
            data.insert("meta", raw(tool.presentation_meta(&value)));
            data.insert("content", raw(tool.render(&value)));
            data.insert("value", raw(value));
        }
        Err(Failure::Arguments(e)) => {
            data.insert("error", raw(e));
            data.insert("guards", raw([false, false]));
        }
        Err(e) => {
            let native = match e {
                Failure::Native(e) => e,
                Failure::Host(HostError::Filesystem(e)) => e.error,
                _ => panic!("unexpected fixture failure"),
            };
            data.insert("error", describe(&native));
            data.insert(
                "guards",
                raw([
                    is_attachment_error(Some(&native)),
                    is_image_admission_error(Some(&native)),
                ]),
            );
        }
    }
    data.insert("calls", raw(host.calls.into_inner()));
    raw(data)
}
fn main() {
    let scenes: Vec<Fixture> = serde_json::from_reader(io::stdin().lock()).unwrap();
    serde_json::to_writer(
        io::stdout().lock(),
        &scenes.into_iter().map(run).collect::<Vec<_>>(),
    )
    .unwrap();
}
