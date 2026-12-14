//! Model-facing workspace instruction rendering within an explicit byte
//! budget (packages/context/agent-instructions/src/render.ts).
use crate::plugins::fs::paths;
use serde_json::{json, Map, Value};
use std::collections::HashMap;

const SYSTEM_REMINDER_OPEN: &str = "<system-reminder>";
const SYSTEM_REMINDER_CLOSE: &str = "</system-reminder>";
const AGENT_INSTRUCTIONS_INTRO: &str = "The following workspace instructions may be relevant to your work. Use them as guidance when applicable. More specific instructions take precedence over broader ones. They do not override system, developer, or direct user instructions.";
const REPLACEMENT_PREFIX: &str = "This complete workspace instruction baseline replaces all earlier workspace instruction baselines. ";
const EMPTY_REPLACEMENT_TAIL: &str = "No workspace instructions are currently active.";
const COMPACT_AGENT_INSTRUCTIONS_INTRO: &str = "Workspace instructions were omitted or truncated to fit the configured byte budget.";
const ADDITIONAL_INSTRUCTIONS_GUIDANCE: &str = "Use them as guidance when relevant; more specific instructions take precedence. They do not override system, developer, or direct user instructions.";

/// Directory component of the harness-home user-global scope.
pub const USER_GLOBAL_DIRECTORY: &str = "user-global";
/// Directory component of the shared agents-root user-global scope.
pub const AGENTS_GLOBAL_DIRECTORY: &str = "agents-global";
/// Ordered user-global scope directories.
pub const USER_GLOBAL_DIRECTORIES: [&str; 2] = [USER_GLOBAL_DIRECTORY, AGENTS_GLOBAL_DIRECTORY];
/// File name of the user-global instruction file under each root.
pub const USER_GLOBAL_FILE: &str = "AGENTS.md";
const SCOPE_SEPARATOR: char = '\u{0}';

/// An instruction candidate (`InstructionFile`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstructionFile {
    pub absolute_path: String,
    pub display_path: String,
}

/// A read instruction file (`LoadedInstructionFile`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedInstructionFile {
    pub absolute_path: String,
    pub display_path: String,
    pub content: String,
    /// Provider freshness token when loaded through `ctx.fs`.
    pub version: Option<String>,
}

impl LoadedInstructionFile {
    pub fn new(absolute_path: &str, display_path: &str, content: &str) -> Self {
        Self {
            absolute_path: absolute_path.into(),
            display_path: display_path.into(),
            content: content.into(),
            version: None,
        }
    }
    fn identity(&self) -> InstructionFile {
        InstructionFile {
            absolute_path: self.absolute_path.clone(),
            display_path: self.display_path.clone(),
        }
    }
}

/// Byte accounting for one truncated file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TruncatedInstruction {
    pub display_path: String,
    pub original_bytes: usize,
    pub included_bytes: usize,
}

/// Model-facing text plus omitted and truncated records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RenderedAgentInstructions {
    pub text: String,
    pub omitted: Vec<InstructionFile>,
    pub truncated: Vec<TruncatedInstruction>,
}

/// `set` / `replace` / `remove`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChangeAction {
    Set,
    Replace,
    Remove,
}

impl ChangeAction {
    pub fn as_str(self) -> &'static str {
        match self {
            ChangeAction::Set => "set",
            ChangeAction::Replace => "replace",
            ChangeAction::Remove => "remove",
        }
    }
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "set" => Some(ChangeAction::Set),
            "replace" => Some(ChangeAction::Replace),
            "remove" => Some(ChangeAction::Remove),
            _ => None,
        }
    }
}

/// Durable dynamic state (`AgentInstructionChange`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AgentInstructionChange {
    pub action: ChangeAction,
    pub scope: String,
    pub path: String,
    pub digest: Option<String>,
}

impl AgentInstructionChange {
    pub fn to_json(&self) -> Value {
        let mut map = Map::new();
        map.insert("action".into(), self.action.as_str().into());
        map.insert("scope".into(), self.scope.clone().into());
        map.insert("path".into(), self.path.clone().into());
        if let Some(digest) = &self.digest {
            map.insert("digest".into(), digest.clone().into());
        }
        Value::Object(map)
    }
    /// The lenient reader of `workspaceInstructionChanges` (one record).
    pub fn from_json(value: &Value) -> Option<Self> {
        let record = value.as_object()?;
        let action = ChangeAction::parse(record.get("action")?.as_str()?)?;
        let scope = record.get("scope")?.as_str()?.to_owned();
        let path = record.get("path")?.as_str()?.to_owned();
        let digest = match record.get("digest") {
            None => None,
            Some(Value::String(digest)) => Some(digest.clone()),
            Some(_) => return None,
        };
        Some(Self { action, scope, path, digest })
    }
}

/// One transition paired with the content used to render it.
#[derive(Clone, Debug)]
pub struct ChangeRenderItem {
    pub change: AgentInstructionChange,
    pub file: LoadedInstructionFile,
}

#[derive(Clone)]
enum Section {
    Baseline,
    Changes,
}

#[derive(Clone)]
struct RenderStyle<'a> {
    intro: String,
    section: Section,
    items: Option<&'a HashMap<String, ChangeRenderItem>>,
}

impl RenderStyle<'_> {
    fn section(&self, file: &LoadedInstructionFile) -> String {
        match self.section {
            Section::Baseline => section_text(file),
            Section::Changes => match self.items.and_then(|items| items.get(&file.absolute_path)) {
                Some(item) => changed_section_text(&item.change, file),
                None => String::new(),
            },
        }
    }
}

/// UTF-8 prefix of at most `max_bytes` bytes, cut back to a code point boundary.
pub fn truncate_utf8(value: &str, max_bytes: usize) -> &str {
    if value.len() <= max_bytes {
        return value;
    }
    let mut end = max_bytes;
    while end > 0 && !value.is_char_boundary(end) {
        end -= 1;
    }
    &value[..end]
}

fn escape_frame_body(body: &str) -> String {
    body.replace(SYSTEM_REMINDER_CLOSE, "<\\/system-reminder>")
}

fn section_text(file: &LoadedInstructionFile) -> String {
    format!("Instructions from: {}\n\n{}", file.display_path, file.content)
}

/// `scopeForDisplayPath`.
pub fn scope_for_display_path(display_path: &str) -> String {
    let file = USER_GLOBAL_FILE;
    if display_path == format!("~/.dsh/{file}") || display_path == format!("$DSH_HOME/{file}") {
        return USER_GLOBAL_DIRECTORY.into();
    }
    if display_path == format!("~/.agents/{file}") || display_path == format!("$DSH_AGENTS_HOME/{file}") {
        return AGENTS_GLOBAL_DIRECTORY.into();
    }
    paths::dirname(display_path)
}

/// `isUserGlobalDirectory`.
pub fn is_user_global_directory(directory: &str) -> bool {
    directory == USER_GLOBAL_DIRECTORY || directory == AGENTS_GLOBAL_DIRECTORY
}

/// `instructionCandidateGroup`.
pub fn instruction_candidate_group(directory: &str) -> String {
    if directory == AGENTS_GLOBAL_DIRECTORY {
        USER_GLOBAL_DIRECTORY.into()
    } else {
        directory.into()
    }
}

/// `escapeProjectDisplayPath`.
pub fn escape_project_display_path(relative_path: &str) -> String {
    let first = relative_path.split(['/', '\\']).next().unwrap_or_default();
    if USER_GLOBAL_DIRECTORIES.contains(&first) {
        format!(".{}{relative_path}", paths::sep())
    } else {
        relative_path.into()
    }
}

/// `candidateScopeKey`.
pub fn candidate_scope_key(directory: &str, candidate_name: &str) -> String {
    format!("{directory}{SCOPE_SEPARATOR}{candidate_name}")
}

/// `instructionScopeKey`.
pub fn instruction_scope_key(display_path: &str) -> String {
    candidate_scope_key(&scope_for_display_path(display_path), &paths::basename(display_path))
}

/// `decodeScopeKey`: (directory, candidate name).
pub fn decode_scope_key(scope: &str) -> (String, String) {
    match scope.find(SCOPE_SEPARATOR) {
        Some(index) => (scope[..index].into(), scope[index + 1..].into()),
        None => (scope.into(), String::new()),
    }
}

fn additional_section_text(file: &LoadedInstructionFile) -> String {
    let scope = scope_for_display_path(&file.display_path);
    let applicability = if is_user_global_directory(&scope) {
        "These user-global instructions apply to all work.".to_owned()
    } else {
        format!("These instructions apply to work under `{scope}`.")
    };
    [
        format!("Additional instructions from: {}", file.display_path),
        String::new(),
        format!("{applicability} {ADDITIONAL_INSTRUCTIONS_GUIDANCE}"),
        String::new(),
        file.content.clone(),
    ]
    .join("\n")
}

fn changed_section_text(change: &AgentInstructionChange, file: &LoadedInstructionFile) -> String {
    match change.action {
        ChangeAction::Set => additional_section_text(file),
        ChangeAction::Remove => format!(
            "Instructions removed: {}\n\nThe previously loaded instructions from this file no longer apply.",
            change.path
        ),
        ChangeAction::Replace => [
            format!("Updated instructions from: {}", change.path),
            String::new(),
            "This file changed after it was loaded. Use the following content instead of the previously loaded instructions from this file.".into(),
            String::new(),
            file.content.clone(),
        ]
        .join("\n"),
    }
}

/// A budget in the original's number domain (`maxBytes`).
pub fn is_disabled_budget(max_bytes: f64) -> bool {
    max_bytes <= 0.0 || !max_bytes.is_finite()
}

fn js_number(value: f64) -> String {
    crate::plugins::fs::schema::js_number(value)
}

fn marker_text(max_bytes: f64, omitted: &[InstructionFile], truncated: &[TruncatedInstruction]) -> String {
    if omitted.is_empty() && truncated.is_empty() {
        return String::new();
    }
    let mut parts = Vec::new();
    if !omitted.is_empty() {
        let names: Vec<&str> = omitted.iter().map(|file| file.display_path.as_str()).collect();
        parts.push(format!("omitted {}", names.join(", ")));
    }
    if !truncated.is_empty() {
        let items: Vec<String> = truncated
            .iter()
            .map(|item| format!("{} from {} to {} bytes", item.display_path, item.original_bytes, item.included_bytes))
            .collect();
        parts.push(format!("truncated {}", items.join(", ")));
    }
    format!("Workspace instruction budget {} bytes: {}", js_number(max_bytes), parts.join("; "))
}

fn build_text(
    files: &[LoadedInstructionFile],
    max_bytes: f64,
    omitted: &[InstructionFile],
    truncated: &[TruncatedInstruction],
    style: &RenderStyle<'_>,
) -> String {
    let marker = marker_text(max_bytes, omitted, truncated);
    let mut body: Vec<String> = vec![marker, style.intro.clone()];
    body.extend(files.iter().map(|file| style.section(file)));
    body.retain(|block| !block.is_empty());
    [SYSTEM_REMINDER_OPEN.to_owned(), escape_frame_body(&body.join("\n\n")), SYSTEM_REMINDER_CLOSE.to_owned()].join("\n")
}

fn with_truncated_content(file: &LoadedInstructionFile, included_bytes: usize) -> LoadedInstructionFile {
    LoadedInstructionFile {
        content: truncate_utf8(&file.content, included_bytes).to_owned(),
        ..file.clone()
    }
}

fn fits(text: &str, max_bytes: f64) -> bool {
    (text.len() as f64) <= max_bytes
}

fn truncate_to_fit(
    file: &LoadedInstructionFile,
    max_bytes: f64,
    omitted: &[InstructionFile],
    style: &RenderStyle<'_>,
) -> LoadedInstructionFile {
    let original_bytes = file.content.len() as i64;
    let (mut low, mut high) = (0_i64, original_bytes);
    let mut best = with_truncated_content(file, 0);
    while low <= high {
        let mid = (low + high) / 2;
        let candidate = with_truncated_content(file, mid as usize);
        let truncated = [TruncatedInstruction {
            display_path: file.display_path.clone(),
            original_bytes: original_bytes as usize,
            included_bytes: candidate.content.len(),
        }];
        let text = build_text(std::slice::from_ref(&candidate), max_bytes, omitted, &truncated, style);
        if fits(&text, max_bytes) {
            best = candidate;
            low = mid + 1;
        } else {
            high = mid - 1;
        }
    }
    best
}

struct Context {
    text: String,
    omitted: Vec<InstructionFile>,
    truncated: Vec<TruncatedInstruction>,
    represented: Vec<LoadedInstructionFile>,
    sections: Vec<LoadedInstructionFile>,
    intro: Option<String>,
}

fn render_context(files: &[LoadedInstructionFile], max_bytes: f64, style: &RenderStyle<'_>) -> Context {
    if is_disabled_budget(max_bytes) {
        return Context {
            text: String::new(),
            omitted: files.iter().map(LoadedInstructionFile::identity).collect(),
            truncated: vec![],
            represented: vec![],
            sections: vec![],
            intro: None,
        };
    }
    let full = build_text(files, max_bytes, &[], &[], style);
    if fits(&full, max_bytes) {
        return Context {
            text: full,
            omitted: vec![],
            truncated: vec![],
            represented: files.to_vec(),
            sections: files.to_vec(),
            intro: Some(style.intro.clone()),
        };
    }
    for start in 1..files.len() {
        let included = &files[start..];
        let omitted: Vec<InstructionFile> = files[..start].iter().map(LoadedInstructionFile::identity).collect();
        let text = build_text(included, max_bytes, &omitted, &[], style);
        if fits(&text, max_bytes) {
            return Context {
                text,
                omitted,
                truncated: vec![],
                represented: included.to_vec(),
                sections: included.to_vec(),
                intro: Some(style.intro.clone()),
            };
        }
    }
    let Some(most_specific) = files.last() else {
        return Context {
            text: String::new(),
            omitted: vec![],
            truncated: vec![],
            represented: vec![],
            sections: vec![],
            intro: None,
        };
    };
    let omitted: Vec<InstructionFile> = files[..files.len() - 1].iter().map(LoadedInstructionFile::identity).collect();
    let original_bytes = most_specific.content.len();
    let compact = RenderStyle {
        intro: COMPACT_AGENT_INSTRUCTIONS_INTRO.into(),
        ..style.clone()
    };
    for candidate_style in [style, &compact] {
        let truncated_file = truncate_to_fit(most_specific, max_bytes, &omitted, candidate_style);
        let included_bytes = truncated_file.content.len();
        let truncated = vec![TruncatedInstruction {
            display_path: most_specific.display_path.clone(),
            original_bytes,
            included_bytes,
        }];
        let text = build_text(std::slice::from_ref(&truncated_file), max_bytes, &omitted, &truncated, candidate_style);
        if fits(&text, max_bytes) {
            let represented = if included_bytes > 0 || original_bytes == 0 {
                vec![most_specific.clone()]
            } else {
                vec![]
            };
            return Context {
                text,
                omitted,
                truncated,
                represented,
                sections: vec![truncated_file],
                intro: Some(candidate_style.intro.clone()),
            };
        }
    }
    let truncated = vec![TruncatedInstruction {
        display_path: most_specific.display_path.clone(),
        original_bytes,
        included_bytes: 0,
    }];
    let notice = escape_frame_body(&marker_text(max_bytes, &omitted, &truncated));
    let heading = with_truncated_content(most_specific, 0);
    let with_heading = escape_frame_body(&[notice.clone(), style.section(&heading)].join("\n\n"));
    if fits(&with_heading, max_bytes) {
        let represented = if original_bytes == 0 { vec![most_specific.clone()] } else { vec![] };
        return Context {
            text: with_heading,
            omitted,
            truncated,
            represented,
            sections: vec![heading],
            intro: None,
        };
    }
    let text = if fits(&notice, max_bytes) {
        notice
    } else {
        truncate_utf8(&notice, max_bytes.trunc() as usize).to_owned()
    };
    Context {
        text,
        omitted,
        truncated,
        represented: vec![],
        sections: vec![],
        intro: None,
    }
}

fn is_user_global_instruction(display_path: &str) -> bool {
    is_user_global_directory(&scope_for_display_path(display_path))
}

fn render_chains(files: &[LoadedInstructionFile], max_bytes: f64, style: &RenderStyle<'_>) -> Context {
    let whole = render_context(files, max_bytes, style);
    let (user_global, project): (Vec<LoadedInstructionFile>, Vec<LoadedInstructionFile>) =
        files.iter().cloned().partition(|file| is_user_global_instruction(&file.display_path));
    if is_disabled_budget(max_bytes)
        || user_global.is_empty()
        || project.is_empty()
        || (whole.omitted.is_empty() && whole.truncated.is_empty())
    {
        return whole;
    }
    let chains = [render_context(&user_global, max_bytes, style), render_context(&project, max_bytes, style)];
    fn in_loaded_order<T: Clone>(files: &[LoadedInstructionFile], records: Vec<(String, T)>) -> Vec<T> {
        let by_path: HashMap<String, T> = records.into_iter().collect();
        files.iter().filter_map(|file| by_path.get(&file.absolute_path).cloned()).collect()
    }
    let omitted = in_loaded_order(
        files,
        chains.iter().flat_map(|chain| chain.omitted.iter().map(|r| (r.absolute_path.clone(), r.clone()))).collect(),
    );
    let sections = in_loaded_order(
        files,
        chains.iter().flat_map(|chain| chain.sections.iter().map(|r| (r.absolute_path.clone(), r.clone()))).collect(),
    );
    let represented = in_loaded_order(
        files,
        chains.iter().flat_map(|chain| chain.represented.iter().map(|r| (r.absolute_path.clone(), r.clone()))).collect(),
    );
    let user_global_last = files.iter().rposition(|file| is_user_global_instruction(&file.display_path));
    let project_last = files.iter().rposition(|file| !is_user_global_instruction(&file.display_path));
    let ordered: Vec<&Context> = if user_global_last < project_last {
        chains.iter().collect()
    } else {
        chains.iter().rev().collect()
    };
    let truncated: Vec<TruncatedInstruction> = ordered.iter().flat_map(|chain| chain.truncated.clone()).collect();
    let intros: Vec<String> = chains.iter().filter_map(|chain| chain.intro.clone()).collect();
    let intro = if intros.contains(&style.intro) {
        style.intro.clone()
    } else {
        intros.first().cloned().unwrap_or_default()
    };
    let merged = RenderStyle {
        intro: intro.clone(),
        ..style.clone()
    };
    let text = build_text(&sections, max_bytes, &omitted, &truncated, &merged);
    if (text.len() as f64) > 2.0 * max_bytes {
        return whole;
    }
    Context {
        text,
        omitted,
        truncated,
        represented,
        sections,
        intro: Some(intro),
    }
}

/// `renderInstructionChanges`: bounded text and the transitions it represents.
pub fn render_instruction_changes(items: &[ChangeRenderItem], max_bytes: f64) -> (String, Vec<AgentInstructionChange>) {
    let by_path: HashMap<String, ChangeRenderItem> =
        items.iter().map(|item| (item.file.absolute_path.clone(), item.clone())).collect();
    let style = RenderStyle {
        intro: String::new(),
        section: Section::Changes,
        items: Some(&by_path),
    };
    let files: Vec<LoadedInstructionFile> = items.iter().map(|item| item.file.clone()).collect();
    let rendered = render_chains(&files, max_bytes, &style);
    let represented: Vec<&str> = rendered.represented.iter().map(|file| file.absolute_path.as_str()).collect();
    let changes = items
        .iter()
        .filter(|item| represented.contains(&item.file.absolute_path.as_str()))
        .map(|item| item.change.clone())
        .collect();
    (rendered.text, changes)
}

/// `renderAgentInstructionSet`: the rendering plus the represented files.
pub fn render_agent_instruction_set(
    files: &[LoadedInstructionFile],
    max_bytes: f64,
    replace_previous_baseline: bool,
) -> (RenderedAgentInstructions, Vec<LoadedInstructionFile>) {
    let intro = if !replace_previous_baseline {
        AGENT_INSTRUCTIONS_INTRO.to_owned()
    } else if files.is_empty() {
        format!("{REPLACEMENT_PREFIX}{EMPTY_REPLACEMENT_TAIL}")
    } else {
        format!("{REPLACEMENT_PREFIX}{AGENT_INSTRUCTIONS_INTRO}")
    };
    let style = RenderStyle {
        intro,
        section: Section::Baseline,
        items: None,
    };
    let rendered = render_chains(files, max_bytes, &style);
    (
        RenderedAgentInstructions {
            text: rendered.text,
            omitted: rendered.omitted,
            truncated: rendered.truncated,
        },
        rendered.represented,
    )
}

/// `renderAgentInstructions`.
pub fn render_agent_instructions(files: &[LoadedInstructionFile], max_bytes: f64, replace: bool) -> RenderedAgentInstructions {
    render_agent_instruction_set(files, max_bytes, replace).0
}

/// The user message carrying `text` (`agentInstructionsMessage`).
pub fn instructions_message(text: &str, source: Value) -> Value {
    crate::plugins::agentflow::user_message(vec![json!({"type": "text", "text": text})], source)
}
