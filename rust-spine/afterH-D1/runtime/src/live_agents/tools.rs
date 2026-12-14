//! Desktop tool definitions, local execution, and ordered Session settlement.
use crate::{
    deepseek_messages::{ContentBlock, ToolDefinition},
    patch_tool::HostError,
    read_image::{self, ImageReadTool},
    read_tool::{self, native::ImageRoute, ReadError, ReadTool, TextContent},
    sqlite_sessions::{BufferedSessionEvents, SessionEventInput, SessionSurfaceOperation},
    wire::WireText,
    wire_json::WireJson,
};
use serde::Serialize;
use serde_json::value::{to_raw_value, RawValue};
use std::{path::PathBuf, sync::Arc};
use tokio::sync::watch;

struct Definition {
    name: WireText,
    description: WireText,
    guidance: Option<String>,
    parameters: Box<RawValue>,
}

impl Definition {
    fn new(descriptor: serde_json::Value) -> Result<Self, String> {
        Ok(Self {
            name: descriptor["name"]
                .as_str()
                .ok_or("Missing tool name")?
                .into(),
            description: descriptor["description"]
                .as_str()
                .ok_or("Missing tool description")?
                .into(),
            guidance: descriptor["guidance"]["text"].as_str().map(str::to_owned),
            parameters: to_raw_value(&descriptor["parameters"])
                .map_err(|error| error.to_string())?,
        })
    }

    fn wire(&self) -> ToolDefinition<'_> {
        ToolDefinition {
            name: &self.name,
            description: &self.description,
            parameters: &self.parameters,
            defer_loading: false,
        }
    }
}

pub(crate) struct LocalFiles {
    read: Option<(Arc<ReadTool>, Definition)>,
    image: Option<Definition>,
    home: PathBuf,
    parallel: usize,
}

impl LocalFiles {
    pub(crate) fn new(
        read: Option<ReadTool>,
        image: bool,
        home: PathBuf,
        parallel: usize,
    ) -> Result<Option<Self>, String> {
        let read = read
            .map(|tool| {
                Definition::new(tool.descriptor()).map(|definition| (Arc::new(tool), definition))
            })
            .transpose()?;
        let image = image
            .then(|| Definition::new(ImageReadTool.descriptor()))
            .transpose()?;
        Ok((read.is_some() || image.is_some()).then_some(Self {
            read,
            image,
            home,
            parallel,
        }))
    }

    pub(crate) fn read_guidance(&self) -> Option<&str> {
        self.read
            .as_ref()
            .and_then(|(_, read)| read.guidance.as_deref())
    }

    pub(crate) fn definitions(&self, has_store: bool) -> impl Iterator<Item = ToolDefinition<'_>> {
        self.read.iter().map(|(_, spec)| spec.wire()).chain(
            self.image
                .iter()
                .filter(move |_| has_store)
                .map(Definition::wire),
        )
    }

    pub(crate) async fn run(
        &self,
        session: &BufferedSessionEvents,
        position: (u64, u64),
        content: &[ContentBlock],
        cwd: &WireText,
        image: Option<&ImageRoute>,
        stop: &watch::Receiver<bool>,
        shutdown: &watch::Receiver<bool>,
    ) -> Result<bool, String> {
        let calls: Vec<_> = content.iter().filter_map(Call::from_block).collect();
        for batch in calls.chunks(self.parallel) {
            let mut started = Vec::with_capacity(batch.len());
            let mut failure = None;
            for call in batch {
                match call.start(session, position) {
                    Ok(seq) => {
                        let result = if *stop.borrow() || *shutdown.borrow() {
                            Dispatch::Settled(Outcome::aborted(false))
                        } else {
                            match self.resolve(call.name, image) {
                                Some(body) => self.dispatch(
                                    body,
                                    call.arguments,
                                    cwd,
                                    stop,
                                    shutdown,
                                    session.observes_live_tools(),
                                ),
                                None => Dispatch::Settled(Outcome::unknown(call.name)),
                            }
                        };
                        started.push((call, seq, result));
                    }
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                }
            }
            for (call, seq, result) in started {
                let result = result.settle().await;
                if let Err(error) = call.settle(session, position, seq, result) {
                    failure.get_or_insert(error);
                }
            }
            if let Some(error) = failure {
                return Err(error);
            }
        }
        Ok(!calls.is_empty())
    }

    fn resolve(&self, name: &WireText, image: Option<&ImageRoute>) -> Option<Body> {
        if let Some((tool, spec)) = &self.read {
            if &spec.name == name {
                return Some(Body::Read(tool.clone()));
            }
        }
        self.image
            .as_ref()
            .zip(image)
            .filter(|(spec, _)| &spec.name == name)
            .map(|(_, route)| Body::Image(route.clone()))
    }

    fn dispatch(
        &self,
        body: Body,
        raw: &WireText,
        cwd: &WireText,
        stop: &watch::Receiver<bool>,
        shutdown: &watch::Receiver<bool>,
        retain: bool,
    ) -> Dispatch {
        let home = self.home.clone();
        let cwd = cwd.clone();
        let raw = raw.clone();
        let stop = stop.clone();
        let shutdown = shutdown.clone();
        Dispatch::Running(tokio::spawn(async move {
            if *stop.borrow() || *shutdown.borrow() {
                return Outcome::aborted(false);
            }
            let result = match parse_arguments(&raw) {
                Ok(document) => {
                    let host = read_tool::native::Host {
                        cwd,
                        home,
                        stop: stop.clone(),
                        shutdown: shutdown.clone(),
                        image: None,
                    };
                    match body {
                        Body::Read(tool) => execute_read(tool, host, document, retain).await,
                        Body::Image(image) => execute_image(image, host, document, retain).await,
                    }
                }
                Err(error) => Err(error),
            };
            if *stop.borrow() || *shutdown.borrow() {
                return Outcome::aborted(true);
            }
            result.unwrap_or_else(Outcome::io)
        }))
    }
}

fn parse_arguments(raw: &WireText) -> Result<WireJson, String> {
    let value = if raw.0.is_empty() {
        RawValue::from_string("{}".into()).map_err(|error| error.to_string())?
    } else {
        let json = String::from_utf16(&raw.0)
            .ok()
            .and_then(|text| RawValue::from_string(text).ok());
        match json {
            Some(json) => json,
            None => crate::js_text::to_json(&raw.0).map_err(|error| error.to_string())?,
        }
    };
    WireJson::from_raw(&value)
}

enum Body {
    Read(Arc<ReadTool>),
    Image(ImageRoute),
}

async fn execute_read(
    tool: Arc<ReadTool>,
    host: read_tool::native::Host,
    doc: WireJson,
    retain: bool,
) -> Result<Outcome, String> {
    let args = match read_tool::validate_read_args(&doc) {
        Ok(args) => args,
        Err(error) => return Ok(Outcome::arguments(error)),
    };
    match tool.execute_typed(&host, &args).await {
        Ok(out) => match tool.render(&args, &out) {
            Ok(content) => Outcome::success(&content, &tool.presentation_meta(&out), &out, retain),
            Err(error) => Ok(Outcome::arguments(error)),
        },
        Err(ReadError::Arguments(error)) => Ok(Outcome::arguments(error)),
        Err(ReadError::Host(error)) => Ok(Outcome::host(error)),
    }
}

async fn execute_image(
    image: ImageRoute,
    host: read_tool::native::Host,
    doc: WireJson,
    retain: bool,
) -> Result<Outcome, String> {
    let host = read_tool::native::Host {
        image: Some(image),
        ..host
    };
    match ImageReadTool.execute(&host, &doc).await {
        Ok(out) => Outcome::success(
            &ImageReadTool.render(&out),
            &ImageReadTool.presentation_meta(&out),
            &out,
            retain,
        ),
        Err(read_image::Failure::Arguments(error)) => Ok(Outcome::arguments(error)),
        Err(read_image::Failure::Host(error)) => Ok(Outcome::host(error)),
        Err(read_image::Failure::Native(error)) => {
            let code = error
                .field("code")
                .cloned()
                .unwrap_or_else(|| "TOOL_EXECUTION_FAILED".into());
            Ok(Outcome::error(error.name(), code, error.message))
        }
    }
}

#[derive(Serialize)]
#[serde(untagged)]
enum Content {
    Text([TextContent; 1]),
    Rendered(Box<RawValue>),
}

enum Dispatch {
    Settled(Outcome),
    Running(tokio::task::JoinHandle<Outcome>),
}

impl Dispatch {
    async fn settle(self) -> Outcome {
        match self {
            Self::Settled(result) => result,
            Self::Running(task) => task
                .await
                .unwrap_or_else(|error| Outcome::io(error.to_string())),
        }
    }
}

struct Outcome {
    content: Content,
    error: Option<ErrorInfo>,
    meta: Option<Box<RawValue>>,
    value: Option<Box<RawValue>>,
}

#[derive(Serialize)]
struct ErrorInfo {
    name: WireText,
    code: WireText,
}

impl Outcome {
    fn success(
        content: &impl Serialize,
        meta: &impl Serialize,
        value: &impl Serialize,
        retain: bool,
    ) -> Result<Self, String> {
        let content = to_raw_value(content).map_err(|error| error.to_string())?;
        let meta = to_raw_value(meta).map_err(|error| error.to_string())?;
        Ok(Self {
            content: Content::Rendered(content),
            error: None,
            meta: Some(meta),
            value: if retain {
                to_raw_value(value).ok()
            } else {
                None
            },
        })
    }

    fn arguments(error: read_tool::ToolArgsError) -> Self {
        Self::error(error.name, error.code, error.message)
    }

    fn host(error: HostError<String>) -> Self {
        match error {
            HostError::Filesystem(error) => {
                Self::error("FsError", error.code.as_str(), error.error.message)
            }
            HostError::Other(error) => Self::io(error),
        }
    }

    fn error(name: impl Into<WireText>, code: impl Into<WireText>, detail: WireText) -> Self {
        let mut text: Vec<u16> = "Error: ".encode_utf16().collect();
        text.extend(detail.0);
        Self {
            content: Content::Text([TextContent::new(WireText(text))]),
            error: Some(ErrorInfo {
                name: name.into(),
                code: code.into(),
            }),
            meta: None,
            value: None,
        }
    }

    fn io(detail: String) -> Self {
        Self::error("FsError", "FS_IO_ERROR", detail.as_str().into())
    }

    fn aborted(started: bool) -> Self {
        let (code, detail) = if started {
            ("ABORTED", "tool call aborted")
        } else {
            (
                "ABORTED_BEFORE_DISPATCH",
                "tool call aborted before dispatch",
            )
        };
        Self::error("AbortError", code, detail.into())
    }

    fn unknown(name: &WireText) -> Self {
        let mut detail: Vec<u16> = "unknown tool \"".encode_utf16().collect();
        detail.extend_from_slice(&name.0);
        detail.push(u16::from(b'"'));
        Self::error("ToolNotFoundError", "UNKNOWN_TOOL", WireText(detail))
    }
}

struct Call<'a> {
    id: &'a WireText,
    name: &'a WireText,
    arguments: &'a WireText,
}

impl<'a> Call<'a> {
    fn from_block(block: &'a ContentBlock) -> Option<Self> {
        match block {
            ContentBlock::ToolCall {
                id,
                name,
                arguments,
            } => Some(Self {
                id,
                name,
                arguments,
            }),
            _ => None,
        }
    }

    fn start(
        &self,
        session: &BufferedSessionEvents,
        (turn, step): (u64, u64),
    ) -> Result<u64, String> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Start<'a> {
            turn: u64,
            step: u64,
            call_id: &'a WireText,
            name: &'a WireText,
            arguments: &'a WireText,
        }
        #[derive(serde::Deserialize)]
        struct Committed {
            seq: u64,
        }
        let start = Start {
            turn,
            step,
            call_id: self.id,
            name: self.name,
            arguments: self.arguments,
        };
        let rows = session.append(vec![SessionEventInput::from_payload(
            "tool/call".into(),
            &start,
        )?])?;
        let row = rows.first().ok_or("Missing tool start event")?;
        serde_json::from_str::<Committed>(row.get())
            .map(|row| row.seq)
            .map_err(|error| error.to_string())
    }

    fn settle(
        &self,
        session: &BufferedSessionEvents,
        (turn, step): (u64, u64),
        call_seq: u64,
        outcome: Outcome,
    ) -> Result<(), String> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Source<'a> {
            kind: &'static str,
            call_id: &'a WireText,
        }
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct Message<'a> {
            role: &'static str,
            source: Source<'a>,
            tool_call_id: &'a WireText,
            is_error: bool,
            content: Content,
            id: String,
        }
        #[derive(Serialize)]
        struct Result<'a> {
            turn: u64,
            step: u64,
            message: Message<'a>,
            #[serde(skip_serializing_if = "Option::is_none")]
            error: Option<ErrorInfo>,
            #[serde(skip_serializing_if = "Option::is_none")]
            meta: Option<Box<RawValue>>,
        }
        let message = Message {
            role: "tool",
            source: Source {
                kind: "tool",
                call_id: self.id,
            },
            tool_call_id: self.id,
            is_error: outcome.error.is_some(),
            content: outcome.content,
            id: uuid::Uuid::new_v4().to_string(),
        };
        let result = Result {
            turn,
            step,
            message,
            error: outcome.error,
            meta: outcome.meta,
        };
        let mut event = SessionEventInput::from_payload("tool/result".into(), &result)?;
        event.source_event_seqs = Some(vec![call_seq]);
        event.surface_op = Some(SessionSurfaceOperation::Append);
        let rows = session.append(vec![event])?;
        if let (Some(value), Some(row)) = (outcome.value, rows.first()) {
            #[derive(serde::Deserialize)]
            struct Committed {
                seq: u64,
            }
            if let Ok(row) = serde_json::from_str::<Committed>(row.get()) {
                session.publish_tool_result(row.seq, value);
            }
        }
        Ok(())
    }
}
