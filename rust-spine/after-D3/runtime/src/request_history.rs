//! Model-visible messages and tool declarations derived from one Session log.
use crate::{
    deepseek_messages::{
        prepare_messages, GenerateOptions, MessagesRoute, PreparedMessages, ProviderFailure,
        RequestImages, ToolDefinition,
    },
    session_history::Fields,
    wire::WireText,
    wire_json::WireJson,
};
use indexmap::IndexMap;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::value::{to_raw_value, RawValue};
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, Eq, PartialEq)]
pub enum ToolUpdateMode {
    Unsupported,
    InHistory,
    AdditionOnly,
}

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Tool {
    name: WireText,
    description: WireText,
    parameters: Box<RawValue>,
    #[serde(default)]
    defer_loading: bool,
    #[serde(skip)]
    key: String,
}

impl Tool {
    fn definition(&self) -> ToolDefinition<'_> {
        ToolDefinition {
            name: &self.name,
            description: &self.description,
            parameters: &self.parameters,
            defer_loading: self.defer_loading,
        }
    }
}

pub struct RequestHistory {
    messages: Vec<Box<RawValue>>,
    tools: Option<Vec<Tool>>,
}

impl RequestHistory {
    pub fn messages(&self) -> &[Box<RawValue>] {
        &self.messages
    }

    /// Use the projected declarations alongside their matching developer history.
    pub fn prepare(
        &self,
        options: GenerateOptions<'_>,
        route: &MessagesRoute<'_>,
        images: &RequestImages<'_>,
        access: impl FnMut(&RawValue) -> Option<WireText>,
        on_degrade: impl FnMut(&str),
    ) -> Result<PreparedMessages, ProviderFailure> {
        let tools = self
            .tools
            .as_ref()
            .map(|tools| tools.iter().map(Tool::definition).collect::<Vec<_>>());
        let messages = self.messages.iter().map(Box::as_ref).collect::<Vec<_>>();
        prepare_messages(
            GenerateOptions {
                tools: tools.as_deref(),
                ..options
            },
            route,
            &messages,
            images,
            access,
            on_degrade,
        )
    }
}

fn parse<T: DeserializeOwned>(raw: &RawValue) -> Result<T, String> {
    serde_json::from_str(raw.get()).map_err(|error| error.to_string())
}
fn get<T: DeserializeOwned>(fields: &Fields, name: &str) -> Option<T> {
    fields.get(name).and_then(|raw| parse(raw).ok())
}
fn required<T: DeserializeOwned>(fields: &Fields, name: &str) -> Result<T, String> {
    fields
        .get(name)
        .ok_or_else(|| format!("Missing Session request field {name}"))
        .and_then(|raw| parse(raw))
}

#[derive(Clone)]
struct Update {
    id: WireText,
    additions: Vec<Tool>,
}

#[derive(Default)]
struct History {
    headers: HashMap<usize, Vec<Tool>>,
    declared: HashMap<WireText, String>,
    available: HashSet<WireText>,
    active: Option<Vec<Tool>>,
    baseline: Vec<Tool>,
    updates: Vec<Update>,
}

fn changes(content: &[Box<RawValue>]) -> Result<impl Iterator<Item = (bool, WireText)>, String> {
    let mut output = Vec::new();
    for block in content {
        let fields: Fields = parse(block)?;
        match get::<String>(&fields, "type").as_deref() {
            Some("tool-addition") => output.push((true, required(&fields, "toolName")?)),
            Some("tool-removal") => output.push((false, required(&fields, "toolName")?)),
            _ => {}
        }
    }
    Ok(output.into_iter())
}

impl History {
    fn header(&mut self, sequence: usize, data: &Fields) -> Result<(), String> {
        let header: Fields = required(data, "header")?;
        let tools: Option<Vec<Box<RawValue>>> = header
            .contains_key("tools")
            .then(|| required(&header, "tools"))
            .transpose()?;
        let tools = tools
            .map(|entries| {
                entries
                    .into_iter()
                    .map(|entry| {
                        let mut tool: Tool = parse(&entry)?;
                        tool.key = serde_json::to_string(&WireJson::from_raw(&entry)?)
                            .map_err(|error| error.to_string())?;
                        Ok(tool)
                    })
                    .collect::<Result<Vec<_>, String>>()
            })
            .transpose()?;
        let definitions = tools.as_deref().unwrap_or_default();
        let redeclared = definitions.iter().any(|tool| {
            self.declared
                .get(&tool.name)
                .is_some_and(|key| key != &tool.key)
        });
        let starts_series = get::<String>(data, "reason").as_deref() == Some("series")
            || get::<bool>(data, "startsSeries") == Some(true);
        if self.headers.is_empty() || starts_series || redeclared {
            self.baseline = definitions.to_vec();
            self.available = definitions.iter().map(|tool| tool.name.clone()).collect();
            self.declared = definitions
                .iter()
                .map(|tool| (tool.name.clone(), tool.key.clone()))
                .collect();
            self.updates.clear();
        }
        self.headers.insert(sequence, definitions.to_vec());
        self.active = tools;
        Ok(())
    }

    fn developer(&mut self, data: &Fields) -> Result<(), String> {
        let message: Fields = required(data, "message")?;
        let id = required(&message, "id")?;
        let content: Vec<Box<RawValue>> = required(&message, "content")?;
        let header = get::<f64>(data, "headerSeq")
            .and_then(crate::session_files::format_count)
            .and_then(|seq| usize::try_from(seq).ok())
            .and_then(|seq| self.headers.get(&seq));
        let mut additions = Vec::new();
        for (add, name) in changes(&content)? {
            if add {
                let tool = header
                    .and_then(|header| header.iter().find(|tool| tool.name == name))
                    .ok_or_else(|| {
                        format!(
                            "Missing historical definition for {}",
                            String::from_utf16_lossy(&name.0)
                        )
                    })?;
                self.declared.insert(name.clone(), tool.key.clone());
                self.available.insert(name);
                additions.push(tool.clone());
            } else {
                self.available.remove(&name);
            }
        }
        self.updates.push(Update { id, additions });
        Ok(())
    }

    fn baseline_and_updates(&self) -> (&[Tool], &[Update]) {
        let active = self.active.as_deref().unwrap_or_default();
        if active.len() != self.available.len()
            || active
                .iter()
                .any(|tool| !self.available.contains(&tool.name))
        {
            return (active, &[]);
        }
        (&self.baseline, &self.updates)
    }
}

struct Message {
    raw: Box<RawValue>,
    developer: Option<(WireText, Vec<Box<RawValue>>)>,
}

impl Message {
    fn parse(raw: Box<RawValue>) -> Result<Self, String> {
        let fields: Fields = parse(&raw)?;
        let developer = if get::<String>(&fields, "role").as_deref() == Some("developer") {
            Some((required(&fields, "id")?, required(&fields, "content")?))
        } else {
            None
        };
        Ok(Self { raw, developer })
    }
}

fn rebase_addition_only<'a>(
    baseline: &[Tool],
    updates: &'a [Update],
    content: &HashMap<&WireText, &[Box<RawValue>]>,
) -> Result<(Vec<Tool>, &'a [Update]), String> {
    let mut available: IndexMap<_, _> = baseline
        .iter()
        .map(|tool| (tool.name.clone(), tool.clone()))
        .collect();
    let mut last = baseline.to_vec();
    let mut retained = 0;
    for (index, update) in updates.iter().enumerate() {
        let mut reset = available.is_empty() && !update.additions.is_empty();
        for (add, name) in changes(content[&update.id])? {
            if add {
                let mut tool = update
                    .additions
                    .iter()
                    .find(|tool| tool.name == name)
                    .ok_or("Missing definition for addition-only projection")?
                    .clone();
                tool.defer_loading = false;
                available.insert(name, tool);
            } else {
                reset = true;
                available.shift_remove(&name);
            }
        }
        if reset {
            last = available.values().cloned().collect();
            retained = index + 1;
        }
    }
    Ok((last, &updates[retained..]))
}

pub(crate) fn project<'a>(
    events: impl Iterator<Item = &'a RawValue>,
    surface: Vec<Box<RawValue>>,
    mode: ToolUpdateMode,
) -> Result<RequestHistory, String> {
    let mut history = History::default();
    for (seq, event) in events.enumerate() {
        let fields: Fields = parse(event)?;
        match get::<String>(&fields, "type").as_deref() {
            Some("request/header") => history.header(seq, &required(&fields, "data")?)?,
            Some("developer/message") => history.developer(&required(&fields, "data")?)?,
            _ => {}
        }
    }
    let messages = surface
        .into_iter()
        .map(Message::parse)
        .collect::<Result<Vec<_>, _>>()?;
    if mode == ToolUpdateMode::Unsupported {
        let tools = history.active.map(|mut tools| {
            tools.iter_mut().for_each(|tool| tool.defer_loading = false);
            tools
        });
        return Ok(RequestHistory {
            messages: messages
                .into_iter()
                .filter(|message| message.developer.is_none())
                .map(|message| message.raw)
                .collect(),
            tools,
        });
    }
    let (baseline, updates) = history.baseline_and_updates();
    let content: HashMap<_, _> = messages
        .iter()
        .filter_map(|message| {
            message
                .developer
                .as_ref()
                .map(|(id, blocks)| (id, blocks.as_slice()))
        })
        .collect();
    if updates
        .iter()
        .any(|update| !content.contains_key(&update.id))
    {
        return Ok(RequestHistory {
            messages: messages
                .into_iter()
                .filter(|message| message.developer.is_none())
                .map(|message| message.raw)
                .collect(),
            tools: history.active,
        });
    }
    let (baseline, retained) = if mode == ToolUpdateMode::AdditionOnly {
        rebase_addition_only(baseline, updates, &content)?
    } else {
        (baseline.to_vec(), updates)
    };
    let mut declarations = IndexMap::new();
    let mut offered = HashSet::new();
    for tool in baseline {
        if !tool.defer_loading {
            offered.insert(tool.name.clone());
        }
        declarations.insert(tool.name.clone(), tool);
    }
    for update in retained {
        for addition in &update.additions {
            declarations
                .entry(addition.name.clone())
                .or_insert_with(|| Tool {
                    defer_loading: true,
                    ..addition.clone()
                });
        }
    }
    let update_ids: HashSet<_> = updates.iter().map(|update| &update.id).collect();
    let retained_ids: HashSet<_> = retained.iter().map(|update| &update.id).collect();
    let mut projected = Vec::new();
    for message in messages {
        let Some((id, blocks)) = message.developer else {
            projected.push(message.raw);
            continue;
        };
        if !update_ids.contains(&id) {
            continue;
        }
        let count = blocks.len();
        let mut kept = Vec::new();
        for block in blocks {
            let fields: Fields = parse(&block)?;
            let retain = match get::<String>(&fields, "type").as_deref() {
                Some("tool-addition") => {
                    let name: WireText = required(&fields, "toolName")?;
                    retained_ids.contains(&id)
                        && declarations.contains_key(&name)
                        && offered.insert(name)
                }
                Some("tool-removal") => {
                    mode == ToolUpdateMode::InHistory
                        && offered.remove(&required::<WireText>(&fields, "toolName")?)
                }
                _ => true,
            };
            if retain {
                kept.push(block);
            }
        }
        if kept.is_empty() {
            continue;
        }
        if count == kept.len() {
            projected.push(message.raw);
        } else {
            let mut fields: Fields = parse(&message.raw)?;
            fields.insert(
                "content".into(),
                to_raw_value(&kept).map_err(|error| error.to_string())?,
            );
            projected.push(to_raw_value(&fields).map_err(|error| error.to_string())?);
        }
    }
    Ok(RequestHistory {
        messages: projected,
        tools: Some(declarations.into_values().collect()),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session_history::Replay;
    use serde_json::{json, Value};

    #[test]
    fn prepares_projected_surface_and_historical_tool_updates() {
        let a = json!({"name":"tool_a","description":"A","parameters":{}});
        let b = json!({"name":"tool_b","description":"B","parameters":{}});
        let images = json!({"type":"image","attachment":{
            "attachmentId":"sha256:mock","width":2,"height":3,"mediaType":"image/png"
        }});
        let config = json!({"provider":"deepseek","model":"mock"});
        let rows = [
            json!({"type":"request/header","seq":0,"time":1,"data":{"reason":"initial","header":{"config":config,"tools":[a]}}}),
            json!({"type":"user/message","seq":1,"time":1,"surfaceOp":"append","data":{
                "role":"user","id":"old","source":{"kind":"user"},"content":[{"type":"text","text":"shadowed"}]
            }}),
            json!({"type":"user/message","seq":2,"time":1,"surfaceOp":"append","data":{
                "role":"user","id":"image","source":{"kind":"user"},"content":[images]
            }}),
            json!({"type":"request/header","seq":3,"time":1,"data":{"reason":"change","header":{"config":config,"tools":[a,b]}}}),
            json!({"type":"developer/message","seq":4,"time":1,"surfaceOp":"append","data":{
                "turn":1,"step":1,"headerSeq":3,"message":{"role":"developer","id":"activation",
                "source":{"kind":"tool-registry"},"content":[{"type":"tool-addition","toolName":"tool_b"}]}
            }}),
            json!({"type":"image/offload","seq":5,"time":1,"data":{"targets":[{"seq":2,"imageIndexes":[0]}]}}),
            json!({"type":"user/message","seq":6,"time":1,"surfaceOp":{"op":"replace","startSeq":1,"endSeq":1},"sourceEventSeqs":[1],"data":{
                "role":"user","id":"replacement","source":{"kind":"user"},"content":[{"type":"text","text":"replacement"}]
            }}),
        ];
        let mut replay = Replay::default();
        replay
            .publish(
                rows.iter()
                    .map(|row| serde_json::from_value(row.clone()).unwrap())
                    .collect(),
            )
            .unwrap();
        let history = replay.request_history(ToolUpdateMode::InHistory).unwrap();
        let options = GenerateOptions {
            model: "mock",
            reasoning_effort: None,
            system: None,
            max_tokens: None,
            temperature: None,
            stop: None,
            tools: None,
        };
        let route = MessagesRoute {
            default_max_tokens: 20,
            model_max_tokens: None,
            default_reasoning_effort: None,
            thinking_disabled: false,
            system_updates_in_history: true,
        };
        let prepared = history
            .prepare(options, &route, &RequestImages::default(), |_| None, |_| {})
            .unwrap();
        let body: Value = serde_json::from_str(prepared.body().get()).unwrap();
        assert_eq!(body["messages"][0]["content"][0]["text"], "replacement");
        assert!(body["messages"][0]["content"][1]["text"]
            .as_str()
            .unwrap()
            .contains("image omitted"));
        assert_eq!(body["messages"][1]["content"][0]["tool"]["name"], "tool_b");
        assert_eq!(body["tools"][1]["defer_loading"], true);

        let unsupported = replay.request_history(ToolUpdateMode::Unsupported).unwrap();
        assert_eq!(unsupported.messages.len(), 2);
        assert!(!unsupported.tools.unwrap()[1].defer_loading);
        let bad = json!({"type":"image/offload","seq":7,"time":1,"data":{"targets":[{"seq":2,"imageIndexes":[0]}]}});
        assert!(replay
            .publish(vec![serde_json::from_value(bad).unwrap()])
            .unwrap_err()
            .contains("already offloaded"));
        assert_eq!(replay.len(), rows.len());
    }
}
