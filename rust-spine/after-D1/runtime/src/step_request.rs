//! Owns the request/header and request/context snapshots for an admitted step.
use crate::{
    deepseek_messages::{GenerateOptions, ToolDefinition},
    request_history::ToolUpdateMode,
    session_history::Fields,
    sqlite_sessions::{SessionEventInput, SessionSurfaceOperation},
    wire::{MaybeMissing, WireNumber, WireText},
    wire_json::WireJson,
    wire_records::{
        port_call_config_36dc490ab4d6::{T_LlmCallConfig, T_LlmCallConfigAdapterDefaults},
        port_types_22a48cfd3f08::T_RequestContext,
        port_types_bc0471a62bde::T_SystemPromptUpdate,
    },
};
use serde::{de::DeserializeOwned, Serialize};
use serde_json::value::{to_raw_value, RawValue};
use std::collections::HashSet;

type CallConfig = T_LlmCallConfig;
type CallDefaults = T_LlmCallConfigAdapterDefaults;

/// Properties resolved for the exact model and captured tool registry of a step.
pub struct ResolvedStepRequest<'a> {
    pub config: &'a CallConfig,
    pub defaults: &'a CallDefaults,
    pub tools: &'a [ToolDefinition<'a>],
    pub context_window: Option<WireNumber>,
    pub system_updates_in_history: bool,
    pub tool_update: ToolUpdateMode,
    pub starts_series: bool,
}

impl ResolvedStepRequest<'_> {
    pub(crate) fn generation_options<'a>(
        &'a self,
        model: &'a str,
        effort: Option<&'a str>,
    ) -> Result<GenerateOptions<'a>, String> {
        let max_tokens = match self.config.f_maxTokens {
            MaybeMissing::Missing => None,
            MaybeMissing::Present(value) => Some(
                crate::session_files::format_count(value.get())
                    .filter(|&value| value > 0)
                    .ok_or("Request maxTokens must be positive")?,
            ),
        };
        let temperature = match self.config.f_temperature {
            MaybeMissing::Missing => None,
            MaybeMissing::Present(value) => Some(value.get()),
        };
        let stop = match &self.config.f_stop {
            MaybeMissing::Missing => None,
            MaybeMissing::Present(value) => Some(value.as_slice()),
        };
        Ok(GenerateOptions {
            model,
            reasoning_effort: effort,
            system: None,
            max_tokens,
            temperature,
            stop,
            tools: None,
        })
    }
}

#[derive(Clone, Copy, Default)]
pub(crate) struct RequestState {
    pub(crate) logged: bool,
    pub(crate) surface_generation: u64,
}

pub(crate) struct RequestBoundary<'a> {
    pub(crate) next_seq: usize,
    pub(crate) surface_generation: u64,
    pub(crate) header: Option<&'a RawValue>,
    pub(crate) context: Option<&'a RawValue>,
    pub(crate) open_step: Option<(u64, u64)>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Tool<'a> {
    name: &'a WireText,
    description: &'a WireText,
    parameters: &'a RawValue,
    #[serde(skip_serializing_if = "Option::is_none")]
    defer_loading: Option<bool>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Header<'a> {
    config: &'a CallConfig,
    #[serde(skip_serializing_if = "Option::is_none")]
    adapter_defaults: Option<&'a CallDefaults>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    tools: Vec<Tool<'a>>,
}

fn parse<T: DeserializeOwned>(raw: &RawValue) -> Result<T, String> {
    serde_json::from_str(raw.get()).map_err(|error| error.to_string())
}

fn optional<T: DeserializeOwned>(fields: &Fields, key: &str) -> Result<Option<T>, String> {
    fields.get(key).map(|value| parse(value)).transpose()
}

fn wire_equal(left: &impl Serialize, right: &impl Serialize) -> Result<bool, String> {
    let left = to_raw_value(left).map_err(|error| error.to_string())?;
    let right = to_raw_value(right).map_err(|error| error.to_string())?;
    Ok(WireJson::from_raw(&left)?.deep_equal(&WireJson::from_raw(&right)?))
}

fn same_header(
    previous: &Fields,
    old_tools: &[Box<RawValue>],
    header: &Header<'_>,
) -> Result<bool, String> {
    let old_config: CallConfig =
        optional(previous, "config")?.ok_or("Missing prior request config")?;
    if !wire_equal(&old_config, header.config)? || old_tools.len() != header.tools.len() {
        return Ok(false);
    }
    let old_defaults: Option<CallDefaults> = optional(previous, "adapterDefaults")?;
    let old_flags = old_defaults.as_ref().map_or((false, false), |defaults| {
        (
            !defaults.f_reasoningEffort.is_missing(),
            !defaults.f_maxTokens.is_missing(),
        )
    });
    let flags = header.adapter_defaults.map_or((false, false), |defaults| {
        (
            !defaults.f_reasoningEffort.is_missing(),
            !defaults.f_maxTokens.is_missing(),
        )
    });
    if old_flags != flags {
        return Ok(false);
    }
    for (old, new) in old_tools.iter().zip(&header.tools) {
        let old = WireJson::from_raw(old)?;
        let new = WireJson::from_raw(&to_raw_value(new).map_err(|error| error.to_string())?)?;
        if serde_json::to_string(&old).map_err(|error| error.to_string())?
            != serde_json::to_string(&new).map_err(|error| error.to_string())?
        {
            return Ok(false);
        }
    }
    Ok(true)
}

pub(crate) fn plan(
    boundary: RequestBoundary<'_>,
    state: RequestState,
    position: (u64, u64),
    request: &ResolvedStepRequest<'_>,
) -> Result<(Vec<SessionEventInput>, RequestState), String> {
    if position.0 == 0 || position.1 == 0 || boundary.open_step != Some(position) {
        return Err("Model request does not match the open Session step".into());
    }
    let current_tools: Vec<_> = request
        .tools
        .iter()
        .map(|tool| Tool {
            name: tool.name,
            description: tool.description,
            parameters: tool.parameters,
            defer_loading: tool.defer_loading.then_some(true),
        })
        .collect();
    let defaults = request.defaults;
    let header = Header {
        config: request.config,
        adapter_defaults: (!defaults.f_reasoningEffort.is_missing()
            || !defaults.f_maxTokens.is_missing())
        .then_some(defaults),
        tools: current_tools,
    };
    let previous: Option<Fields> = boundary.header.map(parse).transpose()?;
    let old_tools: Vec<Box<RawValue>> = previous
        .as_ref()
        .map(|previous| optional::<Vec<_>>(previous, "tools"))
        .transpose()?
        .flatten()
        .unwrap_or_default();
    let starts_series =
        request.starts_series || state.surface_generation != boundary.surface_generation;
    let reason = if !state.logged {
        Some(if previous.is_some() {
            "resume"
        } else {
            "initial"
        })
    } else if let Some(previous) = &previous {
        if !same_header(previous, &old_tools, &header)? {
            Some("change")
        } else {
            starts_series.then_some("series")
        }
    } else {
        Some("change")
    };

    let mut inputs = Vec::new();
    if let Some(reason) = reason {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct HeaderEvent<'a> {
            header: &'a Header<'a>,
            reason: &'static str,
            #[serde(skip_serializing_if = "Option::is_none")]
            starts_series: Option<bool>,
        }
        inputs.push(SessionEventInput::from_payload(
            "request/header".into(),
            &HeaderEvent {
                header: &header,
                reason,
                starts_series: (starts_series && reason != "series").then_some(true),
            },
        )?);
        if previous.is_some() && reason != "series" {
            if let Some(update) =
                tool_update(position, boundary.next_seq, &old_tools, &header.tools)?
            {
                inputs.push(update);
            }
        }
    }

    let context = T_RequestContext {
        f_provider: request.config.f_provider.clone(),
        f_model: request.config.f_model.clone(),
        f_contextWindow: request
            .context_window
            .map_or(MaybeMissing::Missing, MaybeMissing::Present),
        f_systemPromptUpdate: if request.system_updates_in_history {
            MaybeMissing::Present(T_SystemPromptUpdate::V0)
        } else {
            MaybeMissing::Missing
        },
    };
    let previous: Option<T_RequestContext> = boundary.context.map(parse).transpose()?;
    let changed = match previous {
        Some(previous) => !wire_equal(&context, &previous)?,
        None => true,
    };
    if changed {
        inputs.push(SessionEventInput::from_payload(
            "request/context".into(),
            &context,
        )?);
    }

    Ok((
        inputs,
        RequestState {
            logged: true,
            surface_generation: boundary.surface_generation,
        },
    ))
}

fn tool_update(
    (turn, step): (u64, u64),
    header_seq: usize,
    previous: &[Box<RawValue>],
    current: &[Tool<'_>],
) -> Result<Option<SessionEventInput>, String> {
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Change<'a> {
        #[serde(rename = "type")]
        kind: &'static str,
        tool_name: &'a WireText,
    }
    let previous_names: Vec<WireText> = previous
        .iter()
        .map(|tool| {
            let fields: Fields = parse(tool)?;
            optional(&fields, "name")?.ok_or_else(|| "Missing previous tool name".to_owned())
        })
        .collect::<Result<_, _>>()?;
    let old: HashSet<_> = previous_names.iter().collect();
    let new: HashSet<_> = current.iter().map(|tool| tool.name).collect();
    let mut content: Vec<_> = current
        .iter()
        .filter(|tool| !old.contains(tool.name))
        .map(|tool| Change {
            kind: "tool-addition",
            tool_name: tool.name,
        })
        .collect();
    let has_additions = !content.is_empty();
    content.extend(
        previous_names
            .iter()
            .filter(|name| !new.contains(*name))
            .map(|tool_name| Change {
                kind: "tool-removal",
                tool_name,
            }),
    );
    if content.is_empty() {
        return Ok(None);
    }
    #[derive(Serialize)]
    struct DeveloperMessage<'a> {
        id: String,
        role: &'static str,
        source: serde_json::Value,
        content: Vec<Change<'a>>,
    }
    #[derive(Serialize)]
    #[serde(rename_all = "camelCase")]
    struct Update<'a> {
        turn: u64,
        step: u64,
        message: DeveloperMessage<'a>,
        #[serde(skip_serializing_if = "Option::is_none")]
        header_seq: Option<usize>,
    }
    let mut input = SessionEventInput::from_payload(
        "developer/message".into(),
        &Update {
            turn,
            step,
            message: DeveloperMessage {
                id: uuid::Uuid::new_v4().to_string(),
                role: "developer",
                source: serde_json::json!({"kind":"tool-registry"}),
                content,
            },
            header_seq: has_additions.then_some(header_seq),
        },
    )?;
    input.surface_op = Some(SessionSurfaceOperation::Append);
    Ok(Some(input))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};

    #[test]
    fn retains_request_identity_and_links_tool_updates_to_the_header() {
        let config =
            serde_json::from_value::<CallConfig>(json!({"provider":"deepseek","model":"mock"}))
                .unwrap();
        let defaults = serde_json::from_value::<CallDefaults>(json!({})).unwrap();
        let previous = to_raw_value(&json!({
            "config":{"provider":"deepseek","model":"mock"},
            "tools":[{"name":"old","description":"Old","parameters":{}}]
        }))
        .unwrap();
        let previous_context =
            to_raw_value(&json!({"provider":"deepseek","model":"mock"})).unwrap();
        let schema = to_raw_value(&json!({})).unwrap();
        let name = WireText::from("new");
        let description = WireText::from("New");
        let tools = [ToolDefinition {
            name: &name,
            description: &description,
            parameters: &schema,
            defer_loading: false,
        }];
        let request = ResolvedStepRequest {
            config: &config,
            defaults: &defaults,
            tools: &tools,
            context_window: None,
            system_updates_in_history: false,
            tool_update: ToolUpdateMode::InHistory,
            starts_series: false,
        };
        let state = RequestState {
            logged: true,
            surface_generation: 1,
        };
        let boundary = |header, generation| RequestBoundary {
            next_seq: 12,
            surface_generation: generation,
            header: Some(header),
            context: Some(&previous_context),
            open_step: Some((1, 1)),
        };
        let (events, next) = plan(boundary(&previous, 1), state, (1, 1), &request).unwrap();
        assert_eq!(events.len(), 2);
        let header: Value = parse(&events[0].data).unwrap();
        assert_eq!(header["reason"], "change");
        let update: Value = parse(&events[1].data).unwrap();
        assert_eq!(update["headerSeq"], 12);
        assert_eq!(
            update["message"]["content"],
            json!([
                {"type":"tool-addition","toolName":"new"},{"type":"tool-removal","toolName":"old"}
            ])
        );
        let current = to_raw_value(&header["header"]).unwrap();
        let (unchanged, _) = plan(boundary(&current, 1), next, (1, 1), &request).unwrap();
        assert!(unchanged.is_empty());
        let (series, _) = plan(boundary(&current, 2), next, (1, 1), &request).unwrap();
        assert_eq!(series.len(), 1);
        let header: Value = parse(&series[0].data).unwrap();
        assert_eq!(header["reason"], "series");
        assert!(header.get("startsSeries").is_none());
        assert!(plan(boundary(&current, 2), next, (2, 1), &request).is_err());
    }
}
