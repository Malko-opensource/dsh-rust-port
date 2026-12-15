//! The `commands` service (packages/interaction/commands): slash-command
//! definitions, `/name args` parsing, and the `command/run` →
//! `command/done` lifecycle recorded on the agent's Session.
use super::{AgentRef, Signal};
use crate::plugin_host::{BoxFuture, Context, Effect};
use serde_json::{json, Value};
use std::sync::{Arc, Mutex};

/// A handler's settled result.
#[derive(Clone, Debug, PartialEq)]
pub enum CommandResult {
    Success {
        text: Option<String>,
        source_event_seq: Option<u64>,
    },
    Error {
        text: String,
    },
}

impl CommandResult {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Success { .. } => "success",
            Self::Error { .. } => "error",
        }
    }
    pub fn to_json(&self) -> Value {
        match self {
            Self::Success {
                text,
                source_event_seq,
            } => {
                let mut value = json!({"kind": "success"});
                if let Some(text) = text {
                    value["text"] = text.clone().into();
                }
                if let Some(seq) = source_event_seq {
                    value["sourceEventSeq"] = (*seq).into();
                }
                value
            }
            Self::Error { text } => json!({"kind": "error", "text": text}),
        }
    }
}

/// One invocation of a command.
pub struct CommandInvocation {
    pub command_id: String,
    pub agent: AgentRef,
    pub raw_input: String,
    pub attachments: Vec<Value>,
    pub signal: Signal,
}

pub type CommandHandler =
    dyn Fn(CommandInvocation) -> BoxFuture<'static, Result<CommandResult, String>> + Send + Sync;

#[derive(Clone)]
pub struct CommandDefinition {
    pub definition_id: Option<String>,
    pub name: String,
    pub description: String,
    /// `input.attachments`: whether the command admits attachments.
    pub accepts_attachments: bool,
    /// `recordInput: false` keeps the arguments out of `command/run`.
    pub record_input: bool,
    pub handler: Arc<CommandHandler>,
}

/// A recorded execution.
#[derive(Clone, Debug)]
pub struct CommandExecution {
    pub command_id: String,
    pub result: CommandResult,
}

impl CommandExecution {
    pub fn to_json(&self) -> Value {
        json!({"commandId": self.command_id, "result": self.result.to_json()})
    }
}

/// `parseCommand`: `/name` followed by end of input or whitespace.
pub fn parse_command(line: &str) -> Option<(String, String)> {
    let rest = line.strip_prefix('/')?;
    let mut chars = rest.char_indices();
    let (_, first) = chars.next()?;
    if !first.is_ascii_lowercase() {
        return None;
    }
    let end = rest
        .char_indices()
        .find(|(_, c)| !(c.is_ascii_lowercase() || c.is_ascii_digit() || *c == '_' || *c == '-'))
        .map_or(rest.len(), |(index, _)| index);
    let after = &rest[end..];
    if !(after.is_empty() || after.starts_with(['\t', '\n', '\r', ' '])) {
        return None;
    }
    Some((rest[..end].to_owned(), after.to_owned()))
}

struct Entry {
    id: u64,
    /// The agent scope of the registering context (ask 50): visible to that
    /// agent only, shadowing a global command of the same name.
    receiver: Option<String>,
    definition: CommandDefinition,
    /// `input.hint`, advertised to capable clients.
    hint: Option<String>,
}

pub struct Commands {
    entries: Mutex<Vec<Entry>>,
    next_entry: Mutex<u64>,
    seq: Mutex<u64>,
    token: String,
}

impl Commands {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            entries: Mutex::default(),
            next_entry: Mutex::default(),
            seq: Mutex::default(),
            token: uuid::Uuid::new_v4().simple().to_string()[..8].to_owned(),
        })
    }

    /// Register a command owned by `ctx`'s fiber.
    pub fn register(
        self: &Arc<Self>,
        ctx: &Context,
        definition: CommandDefinition,
    ) -> Result<Effect, String> {
        self.register_entry(ctx, definition, None)
    }

    /// [`Self::register`] with the free-form input hint (`input.hint`) that
    /// descriptors advertise, with `attachments: true` when the definition
    /// accepts attachments.
    pub fn register_with_input(
        self: &Arc<Self>,
        ctx: &Context,
        definition: CommandDefinition,
        hint: &str,
    ) -> Result<Effect, String> {
        self.register_entry(ctx, definition, Some(hint.to_owned()))
    }

    fn register_entry(
        self: &Arc<Self>,
        ctx: &Context,
        definition: CommandDefinition,
        hint: Option<String>,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        let valid = definition
            .name
            .starts_with(|c: char| c.is_ascii_lowercase())
            && definition
                .name
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-');
        if !valid {
            return Err(format!(
                "command name \"{}\" must match /^[a-z][a-z0-9_-]*$/u",
                definition.name
            ));
        }
        if definition.description.trim().is_empty() {
            return Err(format!(
                "command \"{}\" description must not be empty",
                definition.name
            ));
        }
        if hint.as_ref().is_some_and(|hint| hint.trim().is_empty()) {
            return Err(format!(
                "command \"{}\" input hint must not be empty",
                definition.name
            ));
        }
        let id = {
            let mut next = self.next_entry.lock().unwrap();
            *next += 1;
            *next
        };
        {
            let mut entries = self.entries.lock().unwrap();
            let receiver = ctx.receiver().map(str::to_owned);
            if entries
                .iter()
                .any(|entry| entry.definition.name == definition.name && entry.receiver == receiver)
            {
                return Err(format!(
                    "command \"{}\" is already registered",
                    definition.name
                ));
            }
            entries.push(Entry {
                id,
                receiver,
                definition,
                hint,
            });
        }
        let commands = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(commands) = commands.upgrade() {
                commands
                    .entries
                    .lock()
                    .unwrap()
                    .retain(|entry| entry.id != id);
            }
        })
    }

    /// A global command by name.
    pub fn find(&self, name: &str) -> Option<CommandDefinition> {
        self.find_for(name, None)
    }

    /// The command `name` as `agent` sees it: its own scoped registration,
    /// else the global one.
    pub fn find_for(&self, name: &str, agent: Option<&str>) -> Option<CommandDefinition> {
        let entries = self.entries.lock().unwrap();
        let scoped = agent.and_then(|agent| {
            entries.iter().find(|entry| {
                entry.definition.name == name && entry.receiver.as_deref() == Some(agent)
            })
        });
        scoped
            .or_else(|| {
                entries
                    .iter()
                    .find(|entry| entry.definition.name == name && entry.receiver.is_none())
            })
            .map(|entry| entry.definition.clone())
    }

    /// Global descriptors by name.
    pub fn list(&self) -> Vec<Value> {
        self.view(None)
    }

    /// Descriptors as `agent` sees them (ask 50): global ones with that
    /// agent's scoped shadows, by name.
    pub fn list_for(&self, agent: &AgentRef) -> Vec<Value> {
        self.view(Some(&agent.id()))
    }

    fn view(&self, agent: Option<&str>) -> Vec<Value> {
        let entries = self.entries.lock().unwrap();
        let visible: Vec<&Entry> = entries
            .iter()
            .filter(|entry| match (&entry.receiver, agent) {
                (None, None) => true,
                (None, Some(agent)) => !entries.iter().any(|other| {
                    other.receiver.as_deref() == Some(agent)
                        && other.definition.name == entry.definition.name
                }),
                (Some(own), Some(agent)) => own == agent,
                (Some(_), None) => false,
            })
            .collect();
        let mut out: Vec<(String, Value)> = visible
            .into_iter()
            .map(|entry| {
                let d = &entry.definition;
                let mut value = serde_json::Map::new();
                if let Some(id) = &d.definition_id {
                    value.insert("definitionId".into(), id.clone().into());
                }
                value.insert("name".into(), d.name.clone().into());
                value.insert("description".into(), d.description.clone().into());
                if let Some(hint) = &entry.hint {
                    let mut input = serde_json::Map::new();
                    input.insert("hint".into(), hint.clone().into());
                    if d.accepts_attachments {
                        input.insert("attachments".into(), true.into());
                    }
                    value.insert("input".into(), input.into());
                }
                let value = Value::Object(value);
                (d.name.clone(), value)
            })
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out.into_iter().map(|(_, value)| value).collect()
    }

    fn mint(&self) -> String {
        let mut seq = self.seq.lock().unwrap();
        *seq += 1;
        format!("cmd-{}-{}", self.token, *seq)
    }

    /// Execute `line` when it names a registered command; `None` otherwise.
    pub async fn execute(
        &self,
        agent: &AgentRef,
        line: &str,
        attachments: Vec<Value>,
        signal: Signal,
    ) -> Result<Option<CommandExecution>, String> {
        crate::debug_assert_host_thread!();
        let Some((name, raw_input)) = parse_command(line) else {
            return Ok(None);
        };
        let Some(command) = self.find_for(&name, Some(&agent.id())) else {
            return Ok(None);
        };
        if *signal.borrow() {
            return Err("command aborted".into());
        }
        let command_id = self.mint();
        let mut run = json!({"commandId": command_id, "name": name});
        if command.record_input {
            run["args"] = raw_input.clone().into();
        }
        run["source"] = json!({"kind": "user"});
        agent.append("command/run", run, None, false)?;
        let settle = |result: CommandResult| -> Result<Option<CommandExecution>, String> {
            let mut done = json!({"commandId": command_id, "kind": result.kind()});
            match &result {
                CommandResult::Success {
                    text,
                    source_event_seq,
                } => {
                    if let Some(text) = text {
                        done["text"] = text.clone().into();
                    }
                    if let Some(seq) = source_event_seq {
                        done["sourceEventSeq"] = (*seq).into();
                    }
                }
                CommandResult::Error { text } => done["text"] = text.clone().into(),
            }
            agent.append("command/done", done, None, false)?;
            Ok(Some(CommandExecution {
                command_id: command_id.clone(),
                result,
            }))
        };
        if !attachments.is_empty() && !command.accepts_attachments {
            return settle(CommandResult::Error {
                text: format!("/{name} does not accept attachments"),
            });
        }
        let mut attachments = attachments;
        if !attachments.is_empty() {
            let Some(store) = crate::plugins::attachments::attachments(&agent.context()) else {
                return settle(CommandResult::Error {
                    text: format!(
                        "/{name}: attachments are unavailable because no attachment store is composed"
                    ),
                });
            };
            let settle_thrown = |error: &str| {
                let _ = agent.append(
                    "command/done",
                    json!({"commandId": command_id, "kind": "error", "text": error}),
                    None,
                    false,
                );
            };
            match admit_command_attachments(store.as_ref(), &attachments).await {
                Ok(blocks) => attachments = blocks,
                Err(Admission::Refused(text)) => return settle(CommandResult::Error { text }),
                Err(Admission::Thrown(error)) => {
                    settle_thrown(&error);
                    return Err(error);
                }
            }
            // Cancellation is honored before the handler runs: admission may
            // await slow storage (the committed objects stay unreferenced).
            if *signal.borrow() {
                let error = "command aborted".to_owned();
                settle_thrown(&error);
                return Err(error);
            }
        }
        let invocation = CommandInvocation {
            command_id: command_id.clone(),
            agent: agent.clone(),
            raw_input,
            attachments,
            signal,
        };
        // The handler runs under the caller's invocation, or a fresh one
        // (`commands.execute` opens an invocation scope); callers that need
        // the id open it with `Invocation::scope` around this call.
        let owner = crate::plugin_host::Invocation::current()
            .unwrap_or_else(crate::plugin_host::Invocation::fresh);
        match owner.scope((command.handler)(invocation)).await {
            Ok(result) => settle(result),
            Err(error) => {
                let _ = agent.append(
                    "command/done",
                    json!({"commandId": command_id, "kind": "error", "text": error}),
                    None,
                    false,
                );
                Err(error)
            }
        }
    }
}

/// Why command attachment admission failed: an `AttachmentError` settles
/// the command as an error result, anything else is thrown.
enum Admission {
    Refused(String),
    Thrown(String),
}

/// `admitCommandAttachments`: admit the encoded images as one batch and
/// restore the submitted order as `{type: 'image', attachment}` blocks. No
/// file-receipt resolver is composed in this build, so a file attachment is
/// an unknown receipt.
async fn admit_command_attachments(
    store: &dyn crate::plugins::attachments::AttachmentStore,
    attachments: &[Value],
) -> Result<Vec<Value>, Admission> {
    use crate::plugins::attachments as store_api;
    if attachments.iter().any(|attachment| attachment["type"] == "file") {
        return Err(Admission::Refused(
            "File upload receipt is unknown for this session.".into(),
        ));
    }
    let mut images = Vec::new();
    for attachment in attachments.iter().filter(|attachment| attachment["type"] == "image") {
        let mut input = json!({"data": attachment["data"], "mediaType": attachment["mediaType"]});
        if let Some(name) = attachment.get("name").filter(|name| !name.is_null()) {
            input["name"] = name.clone();
        }
        let image: store_api::EncodedImage = serde_json::from_value(input)
            .map_err(|error| Admission::Thrown(format!("command attachment: {error}")))?;
        images.push(image);
    }
    let refs = if images.is_empty() {
        Vec::new()
    } else {
        store_api::admit_encoded_images(store, images).await.map_err(|failure| {
            let text = store_api::failure_message(&failure);
            if store_api::attachment_error_of(&failure).is_some() {
                Admission::Refused(text)
            } else {
                Admission::Thrown(text)
            }
        })?
    };
    let mut refs = refs.into_iter();
    attachments
        .iter()
        .filter(|attachment| attachment["type"] == "image")
        .map(|_| {
            let reference = refs
                .next()
                .ok_or_else(|| Admission::Thrown("Image batch returned an incomplete result".into()))?;
            let attachment = serde_json::to_value(&reference)
                .map_err(|error| Admission::Thrown(error.to_string()))?;
            Ok(json!({"type": "image", "attachment": attachment}))
        })
        .collect()
}

#[cfg(test)]
mod input_tests {
    //! packages/interaction/commands: `input.hint` descriptors.
    use super::*;
    use crate::plugins::context::testkit;
    use std::collections::HashMap;

    fn definition(name: &str, attachments: bool) -> CommandDefinition {
        CommandDefinition {
            definition_id: Some(format!("test.{name}")),
            name: name.into(),
            description: "Does it.".into(),
            accepts_attachments: attachments,
            record_input: true,
            handler: Arc::new(|_| Box::pin(async { Ok(CommandResult::Success { text: None, source_event_seq: None }) })),
        }
    }

    #[test]
    fn descriptors_advertise_input_hints_in_the_original_key_order() {
        let dir = testkit::scratch("commands-input");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        let commands = Commands::new();
        commands.register_with_input(&ctx, definition("goal", false), "<objective>").unwrap();
        commands.register_with_input(&ctx, definition("look", true), "[question]").unwrap();
        commands.register(&ctx, definition("plain", true)).unwrap();
        assert_eq!(
            serde_json::to_string(&commands.list()).unwrap(),
            concat!(
                r#"[{"definitionId":"test.goal","name":"goal","description":"Does it.","input":{"hint":"<objective>"}},"#,
                r#"{"definitionId":"test.look","name":"look","description":"Does it.","input":{"hint":"[question]","attachments":true}},"#,
                r#"{"definitionId":"test.plain","name":"plain","description":"Does it."}]"#
            )
        );
        assert_eq!(
            commands.register_with_input(&ctx, definition("blank", false), " \t").err().unwrap(),
            "command \"blank\" input hint must not be empty"
        );
        assert!(commands.find("blank").is_none());
    }
}
