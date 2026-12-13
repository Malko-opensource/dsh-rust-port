//! Text file reads through the tool execution's filesystem and session.
mod contract;
pub(crate) mod native;
mod presentation;
mod window;
use crate::fs_observation::{Binding, Observation};
use crate::patch_tool::{Call, FsCode, FsIssue, HostError, Info, Target};
use crate::wire::{JsonKind, MaybeMissing, WireNumber, WireText};
use crate::wire_json::WireJson;
pub use contract::{
    Caps, FileReadOutcome, Line, ReadMeta, ReadWindow, Window, CODE_HIGHLIGHT_EXTENSIONS,
    READ_LIMIT, READ_MAX_BYTES, READ_MAX_LINE_LENGTH, STREAM_MIN_SIZE,
};
pub use presentation::{
    lang_from_path, language_for_path, present_call, present_result, presentation_meta,
    read_meta_from_meta, CallCard, ReadCard, ReplayMeta, TextContent,
};
use serde::{Deserialize, Serialize};
pub use window::{build_window, format_read_output, WindowBuilder};

fn number(n: f64) -> WireNumber {
    WireNumber::from_finite(n).expect("finite read field")
}
fn digits(n: f64) -> WireText {
    crate::scalar_ops::number_text(n).as_str().into()
}

#[derive(Deserialize)]
pub struct ReadArgs {
    pub file_path: WireText,
    #[serde(default)]
    pub offset: MaybeMissing<WireNumber>,
    #[serde(default)]
    pub limit: MaybeMissing<WireNumber>,
}
fn optional(value: &MaybeMissing<WireNumber>) -> Option<f64> {
    match value {
        MaybeMissing::Missing => None,
        MaybeMissing::Present(n) => Some(n.get()),
    }
}
#[derive(Debug, Serialize)]
pub struct ToolArgsError {
    pub name: &'static str,
    pub code: &'static str,
    pub message: WireText,
    pub violations: Vec<WireText>,
}
impl ToolArgsError {
    pub(crate) fn one(issue: WireText) -> Self {
        Self::from_violations(vec![issue])
    }
    fn from_violations(violations: Vec<WireText>) -> Self {
        let mut joined = Vec::new();
        for (i, text) in violations.iter().enumerate() {
            if i > 0 {
                joined.extend("; ".encode_utf16());
            }
            joined.extend_from_slice(&text.0);
        }
        Self {
            name: contract::ARG_ERROR_NAME,
            code: contract::ARG_ERROR_CODE,
            message: contract::args_error(&joined),
            violations,
        }
    }
}
pub fn validate_read_args(doc: &WireJson) -> Result<ReadArgs, ToolArgsError> {
    validate_file_args(doc, true)
}
pub(crate) fn validate_file_args(doc: &WireJson, with_window: bool) -> Result<ReadArgs, ToolArgsError> {
    let root = doc.root();
    if !matches!(root.kind(), JsonKind::Object) {
        return Err(ToolArgsError::one("\"arguments\" must be an object".into()));
    }
    let mut errors = Vec::new();
    let path = match root.member("file_path") {
        None => {
            errors.push("missing required property \"file_path\"".into());
            None
        }
        Some(v) => match v.text() {
            Some(s) => Some(s),
            None => {
                errors.push("\"file_path\" must be a string".into());
                None
            }
        },
    };
    let mut numeric = |key| {
        let Some(v) = with_window.then(|| root.member(key)).flatten() else {
            return MaybeMissing::Missing;
        };
        let issue = match v.number() {
            Some(n) if n.is_finite() && !(n == 0.0 && n.is_sign_negative()) => {
                return MaybeMissing::Present(number(n))
            }
            Some(_) => "a finite JSON number",
            None => "a number",
        };
        errors.push(WireText::from(
            format!("\"{key}\" must be {issue}").as_str(),
        ));
        MaybeMissing::Missing
    };
    let offset = numeric("offset");
    let limit = numeric("limit");
    if errors.is_empty() && !doc.is_lossless() {
        errors.push("\"arguments\" must be a lossless JSON object".into());
    }
    if !errors.is_empty() {
        return Err(ToolArgsError::from_violations(errors));
    }
    Ok(ReadArgs {
        file_path: path.expect("validated file_path").clone(),
        offset,
        limit,
    })
}
#[derive(Debug)]
pub enum ReadError<E> {
    Arguments(ToolArgsError),
    Host(HostError<E>),
}
impl<E> From<HostError<E>> for ReadError<E> {
    fn from(e: HostError<E>) -> Self {
        Self::Host(e)
    }
}
impl<E> From<ToolArgsError> for ReadError<E> {
    fn from(e: ToolArgsError) -> Self {
        Self::Arguments(e)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Input<'a> {
    pub file_path: &'a WireText,
    pub offset: WireNumber,
    pub limit: WireNumber,
}
pub fn parse_read_args(args: &ReadArgs, max_limit: WireNumber) -> Result<Input<'_>, ToolArgsError> {
    if crate::js_text::trim(&args.file_path.0).is_empty() {
        return Err(ToolArgsError::one(contract::EMPTY_PATH.into()));
    }
    fn positive(
        value: Option<f64>,
        default: WireNumber,
        label: &str,
    ) -> Result<WireNumber, ToolArgsError> {
        match value {
            None => Ok(default),
            Some(n) if n.is_finite() && n.fract() == 0.0 && n >= 1.0 => Ok(number(n)),
            _ => Err(ToolArgsError::one(contract::positive(
                &WireText::from(label).0,
            ))),
        }
    }
    let offset = positive(optional(&args.offset), number(1.0), "offset")?;
    let limit = positive(optional(&args.limit), max_limit, "limit")?;
    if limit.get() > max_limit.get() {
        return Err(ToolArgsError::one(contract::limit_error(
            &digits(max_limit.get()).0,
        )));
    }
    Ok(Input {
        file_path: &args.file_path,
        offset,
        limit,
    })
}

pub struct ResolveOptions<'a, S> {
    pub cwd: Option<WireText>,
    pub signal: Option<&'a S>,
}
#[allow(async_fn_in_trait)]
pub trait ExecutionDirectory {
    type Error;
    type Agent;
    type Signal;
    fn agent(&self) -> Option<&Self::Agent>;
    fn signal(&self) -> Option<&Self::Signal>;
    async fn ensure_directory(
        &self,
        agent: &Self::Agent,
        signal: Option<&Self::Signal>,
    ) -> Call<WireText, Self::Error>;
}
pub async fn session_resolve_options<H: ExecutionDirectory>(
    host: &H,
) -> Call<ResolveOptions<'_, H::Signal>, H::Error> {
    let cwd = match host.agent() {
        Some(agent) => Some(host.ensure_directory(agent, host.signal()).await?),
        None => None,
    };
    Ok(ResolveOptions {
        cwd,
        signal: host.signal(),
    })
}
#[allow(async_fn_in_trait)]
pub trait ReadTargetHost: ExecutionDirectory {
    async fn resolve(
        &self,
        path: &WireText,
        options: ResolveOptions<'_, Self::Signal>,
    ) -> Call<Target, Self::Error>;
    async fn stat(
        &self,
        target: &Target,
        signal: Option<&Self::Signal>,
    ) -> Call<Option<Info>, Self::Error>;
    fn observation_binding(&self) -> Option<Binding<'_>>;
    fn observed(&self, target: &Target, observation: &Observation) -> Call<(), Self::Error> {
        if let Some(binding) = self.observation_binding() {
            binding.observed(target, observation);
        }
        Ok(())
    }
}
pub async fn resolve_regular_read_target<H: ReadTargetHost>(
    host: &H,
    path: &WireText,
) -> Call<(Target, Info), H::Error> {
    let target = host
        .resolve(path, session_resolve_options(host).await?)
        .await?;
    let Some(info) = host.stat(&target, host.signal()).await? else {
        host.observed(&target, &Observation::from_absent())?;
        return Err(FsIssue::new(
            FsCode::V_FS_NOT_FOUND,
            contract::missing(&target.f_displayPath.0),
        )
        .into());
    };
    if info.f_type.wire_value() != "file" {
        return Err(FsIssue::new(
            FsCode::V_FS_NOT_REGULAR_FILE,
            contract::non_file(&target.f_displayPath.0),
        )
        .into());
    }
    Ok((target, info))
}
#[allow(async_fn_in_trait)]
pub trait TextChunks {
    type Error;
    async fn next_chunk(&mut self) -> Call<Option<WireText>, Self::Error>;
}
#[allow(async_fn_in_trait)]
pub trait TextReadHost: ReadTargetHost {
    type Chunks<'a>: TextChunks<Error = Self::Error>
    where
        Self: 'a;
    async fn stream_text<'a>(
        &'a self,
        target: &'a Target,
        signal: Option<&'a Self::Signal>,
    ) -> Call<Self::Chunks<'a>, Self::Error>;
    async fn read_text(
        &self,
        target: &Target,
        signal: Option<&Self::Signal>,
    ) -> Call<WireText, Self::Error>;
    fn process_path(&self, target: &Target) -> Call<WireText, Self::Error>;
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Output {
    pub path: WireText,
    pub offset: WireNumber,
    pub lines: Vec<Line>,
    pub total_lines: WireNumber,
}
pub struct ReadTool {
    pub caps: Caps,
}
impl Default for ReadTool {
    fn default() -> Self {
        Self {
            caps: Caps {
                f_limit: number(READ_LIMIT),
                f_maxLineLength: number(READ_MAX_LINE_LENGTH),
                f_maxBytes: number(READ_MAX_BYTES),
                f_streamMinSize: number(STREAM_MIN_SIZE),
            },
        }
    }
}
pub trait Registrar {
    fn register(&mut self, tool: ReadTool);
}
pub fn apply_read_tool(ctx: &mut impl Registrar, caps: Caps) {
    ctx.register(ReadTool { caps });
}
impl ReadTool {
    pub fn descriptor(&self) -> serde_json::Value {
        let mut value: serde_json::Value =
            serde_json::from_str(contract::DESCRIPTOR).expect("generated read descriptor");
        let description = contract::limit_description(&digits(self.caps.f_limit.get()).0);
        value["parameters"]["properties"]["limit"]["description"] =
            String::from_utf16(&description.0)
                .expect("schema description")
                .into();
        value
    }
    pub fn is_concurrency_safe(&self, args: &WireJson) -> bool {
        validate_read_args(args).is_ok()
    }
    pub async fn execute<H: TextReadHost>(
        &self,
        host: &H,
        args: &WireJson,
    ) -> Result<Output, ReadError<H::Error>> {
        self.execute_typed(host, &validate_read_args(args)?).await
    }
    pub async fn execute_typed<H: TextReadHost>(
        &self,
        host: &H,
        args: &ReadArgs,
    ) -> Result<Output, ReadError<H::Error>> {
        let input = parse_read_args(args, self.caps.f_limit)?;
        let (target, info) = resolve_regular_read_target(host, input.file_path).await?;
        let request = ReadWindow {
            f_offset: input.offset,
            f_limit: input.limit,
            f_maxLineLength: self.caps.f_maxLineLength,
            f_maxBytes: self.caps.f_maxBytes,
        };
        let mut window = WindowBuilder::new(&request);
        if optional(&info.f_size).is_none_or(|size| size >= self.caps.f_streamMinSize.get()) {
            let mut chunks = host.stream_text(&target, host.signal()).await?;
            while let Some(chunk) = chunks.next_chunk().await? {
                window.push(&chunk.0);
            }
        } else {
            let text = host.read_text(&target, host.signal()).await?;
            window.push(&text.0);
        }
        let window = window
            .finish(&target.f_displayPath)
            .map_err(HostError::Filesystem)?;
        let output = Output {
            path: host.process_path(&target)?,
            offset: input.offset,
            lines: window.f_lines,
            total_lines: window.f_totalLines,
        };
        host.observed(&target, &Observation::from_present(info.f_version))?;
        Ok(output)
    }
    pub fn presentation_meta(&self, out: &Output) -> ReadMeta {
        presentation_meta(out)
    }
    pub fn present_result<'a>(
        &self,
        args: &WireJson,
        result: crate::wire_json::JsonRef<'a>,
    ) -> Option<ReadCard<'a>> {
        validate_read_args(args).ok()?;
        present_result(result)
    }
    pub fn present_call(&self, args: &WireJson) -> Option<CallCard> {
        Some(present_call(&validate_read_args(args).ok()?))
    }
    pub fn render(&self, args: &ReadArgs, out: &Output) -> Result<[TextContent; 1], ToolArgsError> {
        let input = parse_read_args(args, self.caps.f_limit)?;
        let capped = (out.lines.len() as f64) < input.limit.get()
            && window::last_line(&out.lines, out.offset) < out.total_lines.get();
        Ok([TextContent::new(window::formatted(
            &out.path,
            out.offset,
            &out.lines,
            out.total_lines,
            capped,
        ))])
    }
}
