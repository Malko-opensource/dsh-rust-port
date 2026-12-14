use super::{field, object, raw, text, Object, ProviderFailure, RawValue, WireText};
use base64::{engine::general_purpose::STANDARD, Engine};
use serde::Serialize;
use serde_json::value::to_raw_value;
use std::collections::{HashMap, HashSet};

pub struct ToolDefinition<'a> {
    pub name: &'a WireText,
    pub description: &'a WireText,
    pub parameters: &'a RawValue,
    pub defer_loading: bool,
}

pub struct GenerateOptions<'a> {
    pub model: &'a str,
    pub reasoning_effort: Option<&'a str>,
    pub system: Option<&'a WireText>,
    pub max_tokens: Option<u64>,
    pub temperature: Option<f64>,
    pub stop: Option<&'a [WireText]>,
    pub tools: Option<&'a [ToolDefinition<'a>]>,
}

/// Defaults and capabilities of the selected, validated route and model.
pub struct MessagesRoute<'a> {
    pub default_max_tokens: u64,
    pub model_max_tokens: Option<u64>,
    pub default_reasoning_effort: Option<&'a str>,
    pub thinking_disabled: bool,
    pub system_updates_in_history: bool,
}

pub struct RequestImage<'a> {
    pub width: u32,
    pub height: u32,
    pub media_type: &'a str,
    pub bytes: &'a [u8],
}

#[derive(Default)]
pub struct RequestImages<'a> {
    pub versions: HashMap<WireText, RequestImage<'a>>,
    pub file_ids: Option<HashMap<WireText, WireText>>,
    pub(crate) text_only: bool,
}

/// Payload and transport flags produced together from one projected request.
pub struct PreparedMessages {
    pub(super) model: String,
    pub(super) body: Box<RawValue>,
    pub(super) files_beta: bool,
    pub(super) tool_changes_beta: bool,
}

impl PreparedMessages {
    pub fn body(&self) -> &RawValue {
        &self.body
    }

    /// Replace the body with the same request plus merged extension fields
    /// (llm-deepseek request-extensions.ts); the model and beta flags stay.
    pub(crate) fn replace_body(&mut self, body: Box<RawValue>) {
        self.body = body;
    }
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum ImageSource {
    Base64 { media_type: String, data: String },
    File { file_id: WireText },
}

#[derive(Serialize)]
struct ToolReference {
    #[serde(rename = "type")]
    kind: &'static str,
    name: WireText,
}

#[derive(Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum Block {
    Text {
        text: WireText,
    },
    Image {
        source: ImageSource,
    },
    ToolAddition {
        tool: ToolReference,
    },
    ToolRemoval {
        tool: ToolReference,
    },
    Thinking {
        thinking: WireText,
        #[serde(skip_serializing_if = "Option::is_none")]
        signature: Option<WireText>,
    },
    ToolUse {
        id: WireText,
        name: WireText,
        input: Box<RawValue>,
    },
    ToolResult {
        tool_use_id: WireText,
        content: Vec<Block>,
        #[serde(skip_serializing_if = "Option::is_none")]
        is_error: Option<bool>,
    },
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    User,
    Assistant,
    System,
}

#[derive(Serialize)]
struct Message {
    role: Role,
    content: Vec<Block>,
}

fn invalid(message: impl Into<String>) -> ProviderFailure {
    ProviderFailure::new("INVALID_REQUEST", message)
}

fn unsupported(kind: impl std::fmt::Display) -> ProviderFailure {
    ProviderFailure::new(
        "UNSUPPORTED_CONTENT",
        format!("DeepSeek Messages cannot represent {kind}"),
    )
}

fn tag(object: &Object, key: &str) -> Result<String, ProviderFailure> {
    field(object, key).ok_or_else(|| invalid(format!("Missing DeepSeek request {key}")))
}

fn join_text(target: &mut Vec<u16>, text: &[u16]) {
    if text.is_empty() {
        return;
    }
    if !target.is_empty() {
        target.extend([10, 10]);
    }
    target.extend_from_slice(text);
}

fn tool_input(arguments: WireText) -> Box<RawValue> {
    use std::fmt::Write as _;
    let mut json = String::new();
    for unit in char::decode_utf16(arguments.0) {
        match unit {
            Ok(ch) => json.push(ch),
            Err(unit) => {
                let _ = write!(json, "\\u{:04x}", unit.unpaired_surrogate());
            }
        }
    }
    serde_json::from_str::<Box<RawValue>>(&json)
        .ok()
        .filter(|raw| raw.get().trim_start().starts_with('{'))
        .and_then(|raw| crate::wire_json::WireJson::from_raw(&raw).ok())
        .and_then(|json| to_raw_value(&json).ok())
        .unwrap_or_else(|| RawValue::from_string("{}".into()).expect("empty JSON object"))
}

fn validate_replay(
    message: &Object,
    content: &[Object],
    model: &str,
) -> Result<Option<Vec<Option<WireText>>>, &'static str> {
    let Ok(source) = object(raw(message, "source")) else {
        return Ok(None);
    };
    if field::<String>(&source, "kind").as_deref() != Some("model")
        || !source.contains_key("replayState")
    {
        return Ok(None);
    }
    let replay = object(raw(&source, "replayState"))
        .map_err(|_| "DeepSeek Messages expected a JSON object")?;
    let response =
        object(raw(&replay, "response")).map_err(|_| "DeepSeek Messages expected a JSON object")?;
    if field::<String>(&response, "kind").as_deref() != Some("deepseek-messages")
        || field::<f64>(&response, "version") != Some(1.0)
    {
        return Err("DeepSeek Messages replay: unsupported kind or version");
    }
    let source_model: Option<WireText> = field(&source, "model");
    let replay_model: Option<WireText> = field(&response, "model");
    if source_model != replay_model || replay_model.is_none() {
        return Err("DeepSeek Messages replay: model does not match assistant source model");
    }
    let blocks: Vec<Box<RawValue>> =
        field(&replay, "blocks").ok_or("DeepSeek Messages replay: block count mismatch")?;
    if blocks.len() != content.len() {
        return Err("DeepSeek Messages replay: block count mismatch");
    }
    let mut signatures = Vec::with_capacity(blocks.len());
    for (metadata, block) in blocks.iter().zip(content) {
        let metadata =
            object(Some(metadata)).map_err(|_| "DeepSeek Messages expected a JSON object")?;
        let kind: Option<String> = field(&metadata, "type");
        if !matches!(kind.as_deref(), Some("text" | "reasoning" | "tool-call"))
            || kind != field(block, "type")
        {
            return Err("DeepSeek Messages replay: block type mismatch");
        }
        let signature = if metadata.contains_key("signature") {
            if kind.as_deref() != Some("reasoning") {
                return Err("DeepSeek Messages replay: invalid signature");
            }
            Some(
                field(&metadata, "signature")
                    .ok_or("DeepSeek Messages replay: invalid signature")?,
            )
        } else {
            None
        };
        signatures.push(signature);
    }
    Ok((replay_model.as_ref() == Some(&WireText::from(model))).then_some(signatures))
}

fn assistant(
    message: &Object,
    content: &[Object],
    model: &str,
    on_degrade: &mut impl FnMut(&str),
) -> Result<Vec<Block>, ProviderFailure> {
    let replay = validate_replay(message, content, model).unwrap_or_else(|reason| {
        on_degrade(reason);
        None
    });
    let mut output = Vec::new();
    for (index, block) in content.iter().enumerate() {
        let kind = tag(block, "type")?;
        match kind.as_str() {
            "text" => {
                let text = text(block, "text")?;
                if !text.0.is_empty() {
                    output.push(Block::Text { text });
                }
            }
            "reasoning" => output.push(Block::Thinking {
                thinking: text(block, "text")?,
                signature: replay
                    .as_ref()
                    .and_then(|signatures| signatures[index].clone()),
            }),
            "tool-call" => output.push(Block::ToolUse {
                id: text(block, "id")?,
                name: text(block, "name")?,
                input: tool_input(text(block, "arguments")?),
            }),
            _ => return Err(unsupported(format!("assistant content {kind}"))),
        }
    }
    Ok(output)
}

fn quoted(value: &WireText) -> Result<Box<RawValue>, ProviderFailure> {
    crate::js_text::to_json(&value.0).map_err(|_| invalid("Invalid image handle text"))
}

fn image_identity(attachment: &Object, id: &WireText) -> Result<Vec<u16>, ProviderFailure> {
    if !attachment.contains_key("name") {
        return Ok(id.0.clone());
    }
    let name = quoted(&text(attachment, "name")?)?;
    let mut output: Vec<_> = name.get().encode_utf16().collect();
    output.extend(" (".encode_utf16());
    output.extend_from_slice(&id.0);
    output.push(b')' as u16);
    Ok(output)
}

fn append_normalized_access(
    output: &mut Vec<u16>,
    attachment: &Object,
    path: &WireText,
) -> Result<(), ProviderFailure> {
    let media = tag(attachment, "mediaType")?;
    let width: u32 =
        field(attachment, "width").ok_or_else(|| invalid("Missing normalized image width"))?;
    let height: u32 =
        field(attachment, "height").ok_or_else(|| invalid("Missing normalized image height"))?;
    let extension = match media.as_str() {
        "image/png" => ".png",
        "image/jpeg" => ".jpg",
        "image/webp" => ".webp",
        "image/gif" => ".gif",
        _ => return Err(invalid("Unsupported normalized image format")),
    };
    let path = quoted(path)?;
    output.extend(format!(" Normalized copy (read-only; may be resized or re-encoded): {} ({width}x{height}px, {media}). Source dimensions, format, and byte size may differ. Copy to a writable path ending in {extension} before editing.", path.get()).encode_utf16());
    Ok(())
}

fn image_handle(
    attachment: &Object,
    id: &WireText,
    version: &RequestImage<'_>,
    access: Option<&WireText>,
) -> Result<WireText, ProviderFailure> {
    let mut output: Vec<_> = "Image ".encode_utf16().collect();
    output.extend(image_identity(attachment, id)?);
    output.extend(
        format!("; request preview {}x{}px.", version.width, version.height).encode_utf16(),
    );
    if let Some(path) = access {
        append_normalized_access(&mut output, attachment, path)?;
    } else {
        output.extend(" It may be resized or re-encoded; source dimensions, format, and byte size may differ.".encode_utf16());
    }
    Ok(WireText(output))
}

fn offloaded_image(
    attachment: &Object,
    id: &WireText,
    access: Option<&WireText>,
) -> Result<WireText, ProviderFailure> {
    let mut output: Vec<_> = "[image omitted to fit request image limits; "
        .encode_utf16()
        .collect();
    output.extend(image_identity(attachment, id)?);
    output.push(b'.' as u16);
    if let Some(path) = access {
        append_normalized_access(&mut output, attachment, path)?;
    } else {
        output.extend(" No local normalized image path is available; ask the user to attach it again if needed.".encode_utf16());
    }
    output.push(b']' as u16);
    Ok(WireText(output))
}

fn input(
    content: &[Object],
    images: &RequestImages<'_>,
    access: &mut impl FnMut(&RawValue) -> Option<WireText>,
) -> Result<Vec<Block>, ProviderFailure> {
    let mut output = Vec::new();
    for block in content {
        let kind = tag(block, "type")?;
        match kind.as_str() {
            "text" => {
                let text = text(block, "text")?;
                if !text.0.is_empty() {
                    output.push(Block::Text { text });
                }
            }
            "reasoning" | "tool-call" => {}
            "file" => {
                let attachment = object(Some(raw(block, "attachment")
                    .ok_or_else(|| invalid("DeepSeek request file lacks attachment"))?))?;
                let name = quoted(&text(&attachment, "name")?)?;
                let bytes: f64 = field(&attachment, "bytes").ok_or_else(|| invalid("Missing file byte count"))?;
                let id = text(&attachment, "attachmentId")?;
                let digest = String::from_utf16_lossy(id.0.get(7..15).unwrap_or_default());
                let size = crate::scalar_ops::number_text(bytes);
                let handle = format!(
                    "[File {} ({size} bytes, sha256:{digest}) was uploaded, but the current execution environment cannot access a readable path. Report that limitation if its contents are needed; do not claim to have read it.]",
                    name.get(),
                );
                output.push(Block::Text { text: WireText::from(handle.as_str()) });
            }
            "image" => {
                let attachment_raw = raw(block, "attachment")
                    .ok_or_else(|| invalid("DeepSeek request image lacks attachment"))?;
                let attachment = object(Some(attachment_raw))?;
                let id = text(&attachment, "attachmentId")?;
                if images.text_only {
                    let digest = id.0.iter().skip(7).take(8).copied().collect::<Vec<_>>();
                    output.push(Block::Text { text: WireText::from(format!(
                        "[image omitted because this model accepts text only; attachment sha256:{}]",
                        String::from_utf16_lossy(&digest),
                    ).as_str()) });
                    continue;
                }
                let access = access(attachment_raw);
                if field::<bool>(block, "offloaded") == Some(true) {
                    output.push(Block::Text {
                        text: offloaded_image(&attachment, &id, access.as_ref())?,
                    });
                    continue;
                }

                let version = images
                    .versions
                    .get(&id)
                    .ok_or_else(|| invalid("DeepSeek Messages request image is missing"))?;
                let source = if let Some(ids) = &images.file_ids {
                    let file_id = ids
                        .get(&id)
                        .ok_or_else(|| invalid("DeepSeek Messages request file id is missing"))?;
                    ImageSource::File {
                        file_id: file_id.clone(),
                    }
                } else {
                    ImageSource::Base64 {
                        media_type: version.media_type.to_owned(),
                        data: STANDARD.encode(version.bytes),
                    }
                };
                output.push(Block::Text {
                    text: image_handle(&attachment, &id, version, access.as_ref())?,
                });
                output.push(Block::Image { source });
            }
            _ => return Err(unsupported(format!("user/tool-result content {kind}"))),
        }
    }
    Ok(output)
}

fn flush_system(
    messages: &mut Vec<Message>,
    pending: &mut Vec<Message>,
) -> Result<(), ProviderFailure> {
    if !pending.is_empty() {
        if !messages
            .last()
            .is_some_and(|message| message.role == Role::User)
        {
            return Err(unsupported(
                "system update without a preceding user or tool-result turn",
            ));
        }
        messages.append(pending);
    }
    Ok(())
}

fn order_tools(messages: &mut [Message]) -> Result<(), ProviderFailure> {
    let mut pending = HashSet::new();
    for message in messages {
        if message.role == Role::Assistant {
            pending.clear();
            for block in &message.content {
                if let Block::ToolUse { id, .. } = block {
                    if !pending.insert(id.clone()) {
                        return Err(invalid("DeepSeek Messages duplicate tool call id"));
                    }
                }
            }
        } else if message.role == Role::User {
            let (results, other): (Vec<_>, Vec<_>) = std::mem::take(&mut message.content)
                .into_iter()
                .partition(|block| matches!(block, Block::ToolResult { .. }));
            for result in &results {
                if let Block::ToolResult { tool_use_id, .. } = result {
                    if !pending.remove(tool_use_id) {
                        return Err(invalid(
                            "DeepSeek Messages tool result has no matching call",
                        ));
                    }
                }
            }
            if !pending.is_empty() {
                return Err(invalid(
                    "DeepSeek Messages tool calls need immediate results",
                ));
            }
            message.content = results.into_iter().chain(other).collect();
        }
    }
    if !pending.is_empty() {
        return Err(invalid(
            "DeepSeek Messages history ends with unresolved tools",
        ));
    }
    Ok(())
}

fn serialize_history(
    history: &[&RawValue],
    route: &MessagesRoute<'_>,
    options: &GenerateOptions<'_>,
    images: &RequestImages<'_>,
    mut access: impl FnMut(&RawValue) -> Option<WireText>,
    mut on_degrade: impl FnMut(&str),
) -> Result<(Vec<Message>, WireText), ProviderFailure> {
    let mut messages: Vec<Message> = Vec::new();
    let mut pending = Vec::new();
    let mut system = options.system.map_or(Vec::new(), |system| system.0.clone());
    for raw_message in history {
        let message = object(Some(raw_message))?;
        let role = tag(&message, "role")?;
        let raw_content: Vec<Box<RawValue>> = field(&message, "content")
            .ok_or_else(|| invalid("DeepSeek request message lacks content"))?;
        let content = raw_content
            .iter()
            .map(|block| object(Some(block)))
            .collect::<Result<Vec<_>, _>>()?;
        if role == "developer" {
            let mut updates = Vec::new();
            for block in &content {
                let kind = tag(block, "type")?;
                let next = match kind.as_str() {
                    "text" => {
                        let text = text(block, "text")?;
                        if text.0.is_empty() {
                            continue;
                        }
                        Block::Text { text }
                    }
                    "tool-addition" | "tool-removal" => {
                        let tool = ToolReference {
                            kind: "tool_reference",
                            name: text(block, "toolName")?,
                        };
                        if kind == "tool-addition" {
                            Block::ToolAddition { tool }
                        } else {
                            Block::ToolRemoval { tool }
                        }
                    }
                    _ => return Err(unsupported(format!("developer content {kind}"))),
                };
                updates.push(next);
            }
            if !updates.is_empty() {
                pending.push(Message {
                    role: Role::System,
                    content: updates,
                });
            }
            continue;
        }
        if content.iter().any(|block| {
            matches!(
                field::<String>(block, "type").as_deref(),
                Some("tool-addition" | "tool-removal")
            )
        }) {
            return Err(unsupported("tool-change blocks outside developer messages"));
        }
        if role == "system" {
            let mut snapshot = Vec::new();
            for block in &content {
                if tag(block, "type")? != "text" {
                    return Err(unsupported("non-text system message"));
                }
                join_text(&mut snapshot, crate::js_text::trim(&text(block, "text")?.0));
            }
            if snapshot.is_empty() {
                continue;
            }
            if route.system_updates_in_history && !messages.is_empty() {
                pending.push(Message {
                    role: Role::System,
                    content: vec![Block::Text {
                        text: WireText(snapshot),
                    }],
                });
            } else {
                join_text(&mut system, &snapshot);
            }
            continue;
        }
        let (wire_role, blocks) =
            match role.as_str() {
                "assistant" => (
                    Role::Assistant,
                    assistant(&message, &content, options.model, &mut on_degrade)?,
                ),
                "user" => (Role::User, input(&content, images, &mut access)?),
                "tool" => (
                    Role::User,
                    vec![Block::ToolResult {
                        tool_use_id: text(&message, "toolCallId")?,
                        content: input(&content, images, &mut access)?,
                        is_error: if message.contains_key("isError") {
                            Some(field(&message, "isError").ok_or_else(|| {
                                invalid("Invalid DeepSeek tool result error flag")
                            })?)
                        } else {
                            None
                        },
                    }],
                ),
                _ => return Err(unsupported(format!("message role {role}"))),
            };
        if blocks.is_empty() {
            continue;
        }
        if wire_role == Role::Assistant {
            flush_system(&mut messages, &mut pending)?;
        }
        if let Some(previous) = messages
            .last_mut()
            .filter(|previous| previous.role == wire_role)
        {
            previous.content.extend(blocks);
        } else {
            messages.push(Message {
                role: wire_role,
                content: blocks,
            });
        }
    }
    flush_system(&mut messages, &mut pending)?;
    order_tools(&mut messages)?;
    Ok((messages, WireText(system)))
}

pub fn prepare_messages(
    options: GenerateOptions<'_>,
    route: &MessagesRoute<'_>,
    history: &[&RawValue],
    images: &RequestImages<'_>,
    access: impl FnMut(&RawValue) -> Option<WireText>,
    on_degrade: impl FnMut(&str),
) -> Result<PreparedMessages, ProviderFailure> {
    let (messages, system) =
        serialize_history(history, route, &options, images, access, on_degrade)?;
    let effort = options
        .reasoning_effort
        .or(route.default_reasoning_effort)
        .unwrap_or(if route.thinking_disabled {
            "off"
        } else {
            "high"
        });
    if !matches!(effort, "off" | "low" | "high" | "max")
        || route.thinking_disabled && effort != "off"
    {
        return Err(ProviderFailure::new(
            "UNSUPPORTED_REASONING_EFFORT",
            format!("DeepSeek Messages does not support reasoning effort {effort}"),
        ));
    }
    let tool_changes_beta = messages
        .iter()
        .flat_map(|message| &message.content)
        .any(|block| {
            matches!(
                block,
                Block::ToolAddition { .. } | Block::ToolRemoval { .. }
            )
        });
    #[derive(Serialize)]
    struct Thinking {
        #[serde(rename = "type")]
        kind: &'static str,
    }
    #[derive(Serialize)]
    struct OutputConfig<'a> {
        effort: &'a str,
    }
    #[derive(Serialize)]
    struct Tool<'a> {
        name: &'a WireText,
        description: &'a WireText,
        input_schema: &'a RawValue,
        #[serde(skip_serializing_if = "Option::is_none")]
        defer_loading: Option<bool>,
    }
    #[derive(Serialize)]
    struct Request<'a> {
        model: &'a str,
        stream: bool,
        messages: Vec<Message>,
        max_tokens: u64,
        thinking: Thinking,
        #[serde(skip_serializing_if = "Option::is_none")]
        output_config: Option<OutputConfig<'a>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        system: Option<WireText>,
        #[serde(skip_serializing_if = "Option::is_none", serialize_with = "crate::wire::js_number_opt")]
        temperature: Option<f64>,
        #[serde(skip_serializing_if = "Option::is_none")]
        stop_sequences: Option<&'a [WireText]>,
        #[serde(skip_serializing_if = "Option::is_none")]
        tools: Option<Vec<Tool<'a>>>,
    }
    let body = to_raw_value(&Request {
        model: options.model,
        stream: true,
        messages,
        max_tokens: options
            .max_tokens
            .or(route.model_max_tokens)
            .unwrap_or(route.default_max_tokens),
        thinking: Thinking {
            kind: if effort == "off" {
                "disabled"
            } else {
                "enabled"
            },
        },
        output_config: (effort != "off").then_some(OutputConfig { effort }),
        system: (!system.0.is_empty()).then_some(system),
        temperature: options.temperature,
        stop_sequences: options.stop,
        tools: options.tools.map(|tools| {
            tools
                .iter()
                .map(|tool| Tool {
                    name: tool.name,
                    description: tool.description,
                    input_schema: tool.parameters,
                    defer_loading: tool.defer_loading.then_some(true),
                })
                .collect()
        }),
    })
    .map_err(|error| invalid(error.to_string()))?;
    Ok(PreparedMessages {
        model: options.model.to_owned(),
        body,
        tool_changes_beta,
        files_beta: images.file_ids.as_ref().is_some_and(|ids| !ids.is_empty()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn places_system_updates_after_user_results_and_replays_only_matching_signatures() {
        let history = [
            json!({"role":"system","content":[{"type":"text","text":"  opening  "}]}),
            json!({"role":"user","content":[{"type":"text","text":"request"}]}),
            json!({"role":"assistant","source":{"kind":"model","model":"mock","replayState":{
                "response":{"kind":"deepseek-messages","version":1,"model":"mock"},
                "blocks":[{"type":"reasoning","signature":"same-model"},{"type":"tool-call"}]
            }},"content":[{"type":"reasoning","text":"reason"},{"type":"tool-call","id":"call","name":"tool","arguments":"[1]"}]}),
            json!({"role":"developer","content":[{"type":"tool-addition","toolName":"another"}]}),
            json!({"role":"user","content":[{"type":"text","text":"extra"}]}),
            json!({"role":"tool","toolCallId":"call","isError":false,"content":[]}),
            json!({"role":"system","content":[{"type":"text","text":"later"}]}),
            json!({"role":"assistant","content":[{"type":"text","text":"done"}]}),
        ].map(|message| to_raw_value(&message).unwrap());
        let history: Vec<&RawValue> = history.iter().map(Box::as_ref).collect();
        let route = MessagesRoute {
            default_max_tokens: 40,
            model_max_tokens: Some(20),
            default_reasoning_effort: Some("low"),
            thinking_disabled: false,
            system_updates_in_history: true,
        };
        for (model, expected_signature) in [("mock", json!("same-model")), ("other", Value::Null)] {
            let payload = prepare_messages(
                GenerateOptions {
                    model,
                    reasoning_effort: None,
                    system: None,
                    max_tokens: None,
                    temperature: None,
                    stop: None,
                    tools: None,
                },
                &route,
                &history,
                &RequestImages::default(),
                |_| None,
                |reason| panic!("{reason}"),
            )
            .unwrap();
            let body: Value = serde_json::from_str(payload.body().get()).unwrap();
            assert_eq!(body["system"], "opening");
            assert_eq!(body["max_tokens"], 20);
            assert_eq!(body["output_config"]["effort"], "low");
            assert_eq!(
                body["messages"][1]["content"][0]["signature"],
                expected_signature
            );
            assert_eq!(body["messages"][1]["content"][1]["input"], json!({}));
            assert_eq!(
                body["messages"][2]["content"],
                json!([
                    {"type":"tool_result","tool_use_id":"call","content":[],"is_error":false},
                    {"type":"text","text":"extra"}
                ])
            );
            assert_eq!(body["messages"][3]["content"][0]["type"], "tool_addition");
            assert_eq!(body["messages"][4]["content"][0]["text"], "later");
            assert!(payload.tool_changes_beta);
        }
    }

    #[test]
    fn pairs_image_handle_with_the_selected_image_source() {
        let message = to_raw_value(&json!({"role":"user","content":[{"type":"image","attachment":{
            "attachmentId":"sha256:abcdef","name":"example.png","width":8,"height":4,"mediaType":"image/png"
        }}]})).unwrap();
        let id = WireText::from("sha256:abcdef");
        let mut images = RequestImages::default();
        images.versions.insert(
            id.clone(),
            RequestImage {
                width: 4,
                height: 2,
                media_type: "image/png",
                bytes: &[1, 2, 3],
            },
        );
        let route = MessagesRoute {
            default_max_tokens: 40,
            model_max_tokens: None,
            default_reasoning_effort: None,
            thinking_disabled: true,
            system_updates_in_history: false,
        };
        let options = || GenerateOptions {
            model: "mock",
            reasoning_effort: None,
            system: None,
            max_tokens: None,
            temperature: None,
            stop: None,
            tools: None,
        };
        let prepare = |images: &RequestImages<'_>| {
            prepare_messages(
                options(),
                &route,
                &[&message],
                images,
                |_| Some(WireText::from("C:\\images\\capture.png")),
                |_| {},
            )
            .unwrap()
        };
        let inline = prepare(&images);
        let body: Value = serde_json::from_str(inline.body().get()).unwrap();
        let blocks = body["messages"][0]["content"].as_array().unwrap();
        assert!(blocks[0]["text"]
            .as_str()
            .unwrap()
            .contains("request preview 4x2px"));
        assert_eq!(blocks[1]["source"]["data"], "AQID");
        images.file_ids = Some(HashMap::from([(id, WireText::from("provider-file"))]));
        let file = prepare(&images);
        let body: Value = serde_json::from_str(file.body().get()).unwrap();
        assert_eq!(
            body["messages"][0]["content"][1]["source"],
            json!({"type":"file","file_id":"provider-file"})
        );
        assert!(file.files_beta);
    }
}
