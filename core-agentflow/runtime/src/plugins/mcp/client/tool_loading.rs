//! On-demand tool loading (tool-loading.ts): the server's tools stay out of
//! the registry, a prompt section lists them, and the server's loader tool
//! registers the selected ones for the calling agent.
//!
//! Known difference (ask 24, agent-scoped tools): the registry has no scope
//! filter yet, so a loaded tool is registered once globally (its definition
//! is advertised to every agent) and its handler admits only the agents that
//! loaded it; others get the registry's unknown-tool failure. The per-agent bookkeeping
//! keeps the switch to agent scopes local to [`ToolLoader::register_for`].
use super::status::{once, Allowed, Disposer, ScopedHandler, StatusCell};
use super::tools::{public_tool_name, BuiltTool};
use crate::plugin_host::registries::agents::AgentDisposed;
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::registries::tools::{ToolDefinition, ToolHandler, ToolInvocation, ToolOutcome};
use crate::plugin_host::{BoxFuture, Context};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, Weak};

/// Raw name of the loader tool.
pub const LOADER_RAW_NAME: &str = "load_tools";

#[derive(Default)]
struct AgentLoads {
    /// Raw names this agent loaded, in load order.
    names: Vec<String>,
    /// Raw names registered for this agent while a generation is published.
    registered: Vec<String>,
}

/// One globally registered loaded tool and how many agents hold it.
struct Shared {
    /// The agents holding it, one entry per load.
    holders: Arc<Mutex<Vec<String>>>,
    dispose: Disposer,
}

#[derive(Default)]
struct State {
    offered: BTreeMap<String, BuiltTool>,
    loads: HashMap<String, AgentLoads>,
    shared: HashMap<String, Shared>,
}

/// `McpToolLoader`.
pub struct ToolLoader {
    pub name: String,
    ctx: Context,
    server_name: String,
    description_max_length: usize,
    registrar: Arc<StatusCell>,
    state: Mutex<State>,
    me: Weak<ToolLoader>,
}

impl ToolLoader {
    pub fn new(ctx: &Context, server_name: &str, description_max_length: f64, registrar: Arc<StatusCell>) -> Result<Arc<Self>, String> {
        let loader = Arc::new_cyclic(|me| Self {
            name: public_tool_name(server_name, LOADER_RAW_NAME),
            ctx: ctx.clone(),
            server_name: server_name.to_owned(),
            description_max_length: description_max_length as usize,
            registrar,
            state: Mutex::default(),
            me: me.clone(),
        });
        let weak = Arc::downgrade(&loader);
        ctx.on::<AgentDisposed>(Arc::new(move |agent| {
            if let Some(loader) = weak.upgrade() {
                loader.release_agent(&agent.id());
            }
        }))?;
        Ok(loader)
    }

    /// Number of tools the published generation offers.
    pub fn size(&self) -> usize {
        self.state.lock().unwrap().offered.len()
    }

    fn definition(&self) -> ToolDefinition {
        ToolDefinition {
            name: self.name.clone(),
            description: format!(
                "Add tools from MCP server {0} to your tool list. The system prompt lists them under \"On-demand tools from MCP server {0}\".",
                self.server_name
            ),
            parameters: json!({
                "type": "object",
                "properties": {"tools": {"type": "array", "description": "Tool names exactly as that list shows them.", "items": {"type": "string"}}},
                "required": ["tools"],
            }),
            defer_loading: false,
        }
    }

    /// `publish(tools)`: register the loader (and its catalog section), then
    /// re-register each agent's loaded tools the generation still offers.
    pub fn publish(&self, tools: Vec<(String, BuiltTool)>) -> Result<Disposer, String> {
        let handler: Arc<dyn ToolHandler> = Arc::new(LoaderHandler { loader: self.me.clone() });
        let unregister = self.registrar.register(&self.ctx, self.definition(), handler)?;
        let section = match self.ctx.get::<SystemPrompt>("systemPrompt") {
            Some(prompt) => {
                let loader = self.me.clone();
                let order = crate::plugins::core::section_order("MCP_SERVERS")?;
                Some(prompt.section(
                    &self.ctx,
                    PromptSection {
                        name: format!("mcp:{}:tools", self.server_name),
                        order,
                        text: Text::Provided(Arc::new(move |_| {
                            loader.upgrade().map(|loader| loader.catalog()).unwrap_or_default()
                        })),
                        interpolate: false,
                    },
                )?)
            }
            None => None,
        };
        {
            let mut state = self.state.lock().unwrap();
            state.offered = tools.into_iter().collect();
            let agents: Vec<String> = state.loads.keys().cloned().collect();
            for agent in agents {
                let names = state.loads[&agent].names.clone();
                for name in names {
                    let Some(built) = state.offered.get(&name).cloned() else {
                        state.loads.get_mut(&agent).unwrap().names.retain(|existing| *existing != name);
                        continue;
                    };
                    if let Err(error) = self.register_for(&mut state, &agent, &name, built) {
                        state.loads.get_mut(&agent).unwrap().names.retain(|existing| *existing != name);
                        self.ctx.warn(format!(
                            "mcp-client({}): could not restore loaded tool \"{name}\" for an agent: Error: {error}",
                            self.server_name
                        ));
                    }
                }
            }
        }
        let loader = self.me.clone();
        Ok(once(move || {
            unregister();
            if let Some(section) = section {
                section.dispose();
            }
            if let Some(loader) = loader.upgrade() {
                let mut state = loader.state.lock().unwrap();
                state.offered.clear();
                for loads in state.loads.values_mut() {
                    loads.registered.clear();
                }
                let shared: Vec<Shared> = state.shared.drain().map(|(_, shared)| shared).collect();
                drop(state);
                for shared in shared {
                    (shared.dispose)();
                }
            }
        }))
    }

    /// Register one loaded tool for one agent (globally, counted per agent).
    fn register_for(&self, state: &mut State, agent: &str, name: &str, built: BuiltTool) -> Result<(), String> {
        if !state.shared.contains_key(name) {
            let holders: Arc<Mutex<Vec<String>>> = Arc::default();
            let handler = Arc::new(ScopedHandler::new(built.handler, Allowed::Agents(holders.clone())));
            let dispose = self.registrar.register(&self.ctx, built.definition, handler)?;
            state.shared.insert(name.to_owned(), Shared { holders, dispose });
        }
        state.shared.get_mut(name).unwrap().holders.lock().unwrap().push(agent.to_owned());
        state.loads.entry(agent.to_owned()).or_default().registered.push(name.to_owned());
        Ok(())
    }

    fn release_agent(&self, agent: &str) {
        let mut state = self.state.lock().unwrap();
        let Some(loads) = state.loads.remove(agent) else { return };
        let mut released = Vec::new();
        for name in loads.registered {
            if let Some(shared) = state.shared.get_mut(&name) {
                let empty = {
                    let mut holders = shared.holders.lock().unwrap();
                    if let Some(index) = holders.iter().position(|holder| holder == agent) {
                        holders.remove(index);
                    }
                    holders.is_empty()
                };
                if empty {
                    released.push(state.shared.remove(&name).unwrap());
                }
            }
        }
        drop(state);
        for shared in released {
            (shared.dispose)();
        }
    }

    /// `catalog()`.
    pub fn catalog(&self) -> String {
        let state = self.state.lock().unwrap();
        if state.offered.is_empty() {
            return String::new();
        }
        let lines: Vec<String> = state
            .offered
            .iter()
            .map(|(name, built)| {
                let summary = self.summary(&built.definition.description);
                if summary.is_empty() {
                    format!("- {name}")
                } else {
                    format!("- {name}: {summary}")
                }
            })
            .collect();
        [
            format!("### On-demand tools from MCP server {}", self.server_name),
            format!("These tools are not in your tool list. Before calling one, load it with {}.", self.name),
            lines.join("\n"),
        ]
        .join("\n\n")
    }

    fn summary(&self, description: &str) -> String {
        let trimmed = crate::plugins::mcp::wire::js_trim(description);
        let first = trimmed.split('\n').next().unwrap_or_default();
        let collapsed = first.split(|c: char| c.is_whitespace()).filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
        let line = crate::plugins::mcp::wire::js_trim(&collapsed).to_owned();
        let units: Vec<u16> = line.encode_utf16().collect();
        if units.len() <= self.description_max_length {
            return line;
        }
        let mut keep = self.description_max_length.saturating_sub(3);
        if keep > 0 && (0xD800..0xDC00).contains(&units[keep - 1]) {
            keep -= 1;
        }
        String::from_utf16_lossy(&units[..keep]) + "..."
    }

    /// `load(requested, agent)`.
    fn load(&self, requested: &[String], agent: Option<String>) -> Result<String, String> {
        let Some(agent) = agent else {
            return Err(format!("{} requires an agent", self.name));
        };
        if requested.is_empty() {
            return Err(format!("{} requires at least one tool name", self.name));
        }
        let mut state = self.state.lock().unwrap();
        let unknown: Vec<String> = requested
            .iter()
            .filter(|name| !state.offered.contains_key(*name))
            .map(|name| format!("\"{name}\""))
            .collect();
        if !unknown.is_empty() {
            return Err(format!(
                "MCP server {} does not offer {}; use names from its on-demand tool list",
                self.server_name,
                unknown.join(", ")
            ));
        }
        state.loads.entry(agent.clone()).or_default();
        let mut loaded = Vec::new();
        let mut present = Vec::new();
        let mut seen: Vec<&String> = Vec::new();
        for name in requested {
            if seen.contains(&name) {
                continue;
            }
            seen.push(name);
            let built = state.offered[name].clone();
            if state.loads[&agent].registered.contains(name) {
                present.push(built.definition.name.clone());
                continue;
            }
            let public = built.definition.name.clone();
            self.register_for(&mut state, &agent, name, built)?;
            let loads = state.loads.get_mut(&agent).unwrap();
            if !loads.names.contains(name) {
                loads.names.push(name.clone());
            }
            loaded.push(public);
        }
        let mut lines = Vec::new();
        if !loaded.is_empty() {
            lines.push(format!("Loaded: {}.", loaded.join(", ")));
        }
        if !present.is_empty() {
            lines.push(format!("Already loaded: {}.", present.join(", ")));
        }
        Ok(lines.join("\n"))
    }
}

struct LoaderHandler {
    loader: Weak<ToolLoader>,
}

impl ToolHandler for LoaderHandler {
    fn execute(&self, call: ToolInvocation) -> BoxFuture<'static, ToolOutcome> {
        let loader = self.loader.clone();
        Box::pin(async move {
            let Some(loader) = loader.upgrade() else {
                return ToolOutcome::error("Error: the MCP server was unloaded");
            };
            let parameters = loader.definition().parameters;
            let args = match crate::plugins::mcp::args::checked_arguments(&parameters, &call.arguments) {
                Ok(args) => args,
                Err(failure) => return failure.outcome(),
            };
            let requested: Vec<String> = args["tools"]
                .as_array()
                .map(|items| items.iter().filter_map(Value::as_str).map(str::to_owned).collect())
                .unwrap_or_default();
            match loader.load(&requested, Some(call.agent.id())) {
                Ok(text) => ToolOutcome::success(vec![json!({"type": "text", "text": text})], json!(text)),
                Err(message) => ToolOutcome::failure(message, None),
            }
        })
    }
}
