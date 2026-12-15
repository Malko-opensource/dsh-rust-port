//! The `systemPrompt` service (packages/core/system-prompt): prompt sections,
//! runtime-context contributions and prompt variables, assembled per step
//! from the live registrations.
use super::{AgentHandle, AgentRef};
use crate::plugin_host::{Context, Effect};
use indexmap::IndexMap;
use std::sync::{Arc, Mutex, Weak};

/// What providers see while one step assembles.
pub struct AssembleContext {
    pub agent: Option<AgentRef>,
    pub provider: String,
    pub model: String,
}

impl AssembleContext {
    /// `AssembleContext.toolStep`: the model step this assembly serves
    /// (set by the agent loop around its assembly); `None` outside a model
    /// step, such as an inspection.
    pub fn tool_step(&self) -> Option<Arc<super::tool_step::ToolStep>> {
        super::tool_step::assembling_step()
    }
}

pub type TextProvider = dyn Fn(&AssembleContext) -> String + Send + Sync;
/// A provider whose failure fails the assembly (and so the step).
pub type FallibleTextProvider = dyn Fn(&AssembleContext) -> Result<String, String> + Send + Sync;
pub type VariableProvider = dyn Fn(&AssembleContext) -> Option<String> + Send + Sync;

#[derive(Clone)]
pub enum Text {
    Static(String),
    Provided(Arc<TextProvider>),
    Fallible(Arc<FallibleTextProvider>),
}

impl Text {
    fn resolve(&self, context: &AssembleContext) -> Result<String, String> {
        match self {
            Text::Static(text) => Ok(text.clone()),
            Text::Provided(provider) => Ok(provider(context)),
            Text::Fallible(provider) => provider(context),
        }
    }
}

/// One contributed system prompt section.
#[derive(Clone)]
pub struct PromptSection {
    pub name: String,
    pub order: f64,
    pub text: Text,
    pub interpolate: bool,
}

/// The optional transition fields of a prompt section (`PromptSection`'s
/// `complete`, `replacement` and `retirement` in packages/core/system-prompt),
/// registered through [`SystemPrompt::section_with`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SectionLifecycle {
    /// The notice before changed text; blank text suppresses the notice.
    pub replacement: Option<String>,
    /// The literal notice sent, once no registration of the name remains, to
    /// the agents whose Session admitted the name. Must be nonempty after
    /// trimming. Omitted: a notice naming the section.
    pub retirement: Option<String>,
    /// This section is the complete system prompt: it is assembled as the
    /// only section, and admission writes supersession notices on entry,
    /// change and exit. More than one effective complete section fails the
    /// assembly.
    pub complete: bool,
}

/// One registration, shared with the agents that captured it: disposal
/// marks it, and the latest disposal supplies the retirement notice once
/// every captured owner of the name has left.
struct SectionRegistration {
    section: PromptSection,
    lifecycle: SectionLifecycle,
    /// `None` while live; otherwise the service-local disposal order.
    disposed_at: Mutex<Option<u64>>,
}

/// One section as admission sees it (`AssembledSection` after rendering).
#[derive(Clone, Debug, PartialEq)]
pub struct AdmissionSection {
    pub name: String,
    pub order: f64,
    /// The trimmed instructions, or the trimmed notice of a retirement.
    pub text: String,
    /// The trimmed replacement notice of an active section.
    pub replacement: Option<String>,
    /// This entry retires a disposed registration.
    pub retire: bool,
    pub complete: bool,
}

/// One runtime-context contribution.
#[derive(Clone)]
pub struct PromptContext {
    pub name: String,
    pub order: f64,
    pub text: Text,
    pub interpolate: bool,
}

/// A rendered section or context.
#[derive(Clone, Debug, PartialEq)]
pub struct Rendered {
    pub name: String,
    pub order: f64,
    pub text: String,
}

/// One step's assembly.
pub struct Assembly {
    /// Active sections, by order then name, trimmed and interpolated (only
    /// the complete section while one is effective).
    pub sections: Vec<Rendered>,
    /// Non-empty runtime contexts, by order.
    pub contexts: Vec<Rendered>,
    /// What the agent's Session admits: the active sections with their
    /// lifecycle, and the retirements of names the agent captured earlier,
    /// by order then name.
    pub admission: Vec<AdmissionSection>,
}

/// The registrations one Session captured, by section name (the original's
/// per-Session `sessionSources`), keyed by the Session id of the agent.
struct Captured {
    agent: Weak<dyn AgentHandle>,
    session: String,
    names: IndexMap<String, Vec<Arc<SectionRegistration>>>,
}

#[derive(Default)]
struct Registry {
    next: u64,
    /// Orders disposals (`retirementOrder`).
    disposals: u64,
    sections: Vec<(u64, Arc<SectionRegistration>)>,
    contexts: Vec<(u64, PromptContext)>,
    variables: Vec<(u64, String, Arc<VariableProvider>)>,
    captured: Vec<Captured>,
    /// The agent scope (receiver) of each scoped section or context
    /// registration; an id without an entry is global. A scoped
    /// registration is visible only to that agent's assemblies, over the
    /// global layer (the original's `ScopedLayers`).
    receivers: std::collections::HashMap<u64, String>,
}

impl Registry {
    /// Whether registration `id` is visible to an assembly for `agent`.
    fn visible(&self, id: u64, agent: Option<&str>) -> bool {
        self.receivers
            .get(&id)
            .is_none_or(|receiver| Some(receiver.as_str()) == agent)
    }
}

#[derive(Default)]
pub struct SystemPrompt {
    registry: Mutex<Registry>,
}

fn compare_names(a: &str, b: &str) -> std::cmp::Ordering {
    let a: Vec<u16> = a.encode_utf16().collect();
    let b: Vec<u16> = b.encode_utf16().collect();
    a.cmp(&b)
}

fn valid_variable(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// Replace `{{name}}` references with registered variable values (`interpolate`).
fn interpolate(
    text: &str,
    variables: &[(String, Option<String>)],
    kind: &str,
    owner: &str,
) -> Result<String, String> {
    let mut result = String::new();
    let mut last = 0;
    while let Some(found) = text[last..].find("{{") {
        let open = last + found;
        let tail = &text[open + 2..];
        let group = tail
            .find("}}")
            .filter(|&end| !tail[..end].contains(['{', '}']));
        let Some(end) = group else {
            if text[open + 2..].contains("}}") {
                let fragment = String::from_utf16_lossy(
                    &text[open..].encode_utf16().take(16).collect::<Vec<_>>(),
                );
                return Err(format!(
                    "malformed prompt variable reference at \"{fragment}…\" in {kind} \"{owner}\" (references are complete simple {{{{name}}}} groups)"
                ));
            }
            result.push_str(&text[last..open + 2]);
            last = open + 2;
            continue;
        };
        let name = &tail[..end];
        if !valid_variable(name) {
            return Err(format!(
                "malformed prompt variable reference \"{{{{{name}}}}}\" in {kind} \"{owner}\" (variable names match /^[a-z][a-z0-9_]*$/)"
            ));
        }
        let Some((_, value)) = variables.iter().find(|(known, _)| known == name) else {
            let known: Vec<&str> = variables.iter().map(|(name, _)| name.as_str()).collect();
            return Err(format!(
                "unknown prompt variable \"{{{{{name}}}}}\" in {kind} \"{owner}\"; registered variables: {}",
                if known.is_empty() { "(none)".to_owned() } else { known.join(", ") }
            ));
        };
        let Some(value) = value else {
            return Err(format!(
                "prompt variable \"{{{{{name}}}}}\" has no value for this assembly ({kind} \"{owner}\")"
            ));
        };
        result.push_str(&text[last..open]);
        result.push_str(value);
        last = open + 2 + end + 2;
    }
    result.push_str(&text[last..]);
    Ok(result)
}

impl SystemPrompt {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    fn insert(
        self: &Arc<Self>,
        ctx: &Context,
        add: impl FnOnce(&mut Registry, u64),
    ) -> Result<Effect, String> {
        let id = {
            let mut registry = self.registry.lock().unwrap();
            registry.next += 1;
            let id = registry.next;
            add(&mut registry, id);
            if let Some(receiver) = ctx.receiver() {
                registry.receivers.insert(id, receiver.to_owned());
            }
            id
        };
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                let mut registry = this.registry.lock().unwrap();
                let registry = &mut *registry;
                if let Some(index) = registry.sections.iter().position(|(entry, _)| *entry == id) {
                    let (_, registration) = registry.sections.remove(index);
                    *registration.disposed_at.lock().unwrap() = Some(registry.disposals);
                    registry.disposals += 1;
                }
                registry.contexts.retain(|(entry, _)| *entry != id);
                registry.variables.retain(|(entry, _, _)| *entry != id);
                registry.receivers.remove(&id);
            }
        })
    }

    /// Contribute a section; the latest registration of a name wins.
    pub fn section(
        self: &Arc<Self>,
        ctx: &Context,
        section: PromptSection,
    ) -> Result<Effect, String> {
        self.section_with(ctx, section, SectionLifecycle::default())
    }

    /// [`Self::section`] with replacement and retirement notices and the
    /// complete flag. Disposal reveals the next live registration of the
    /// name; once none remains, agents whose Session admitted the name
    /// receive its retirement at their next assembly.
    pub fn section_with(
        self: &Arc<Self>,
        ctx: &Context,
        section: PromptSection,
        lifecycle: SectionLifecycle,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        if !section.order.is_finite() {
            return Err(format!(
                "prompt section \"{}\" order must be a finite number",
                section.name
            ));
        }
        if lifecycle
            .retirement
            .as_ref()
            .is_some_and(|retirement| retirement.trim().is_empty())
        {
            return Err(format!(
                "retirement for prompt section \"{}\" requires nonempty literal text",
                section.name
            ));
        }
        let registration = Arc::new(SectionRegistration {
            section,
            lifecycle,
            disposed_at: Mutex::new(None),
        });
        self.insert(ctx, |registry, id| registry.sections.push((id, registration)))
    }

    /// Contribute a runtime-context entry; names are unique.
    pub fn context(
        self: &Arc<Self>,
        ctx: &Context,
        context: PromptContext,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        // Names are unique within one layer: the global one, or one agent's.
        let scope = ctx.receiver().map(str::to_owned);
        let taken = {
            let registry = self.registry.lock().unwrap();
            registry.contexts.iter().any(|(id, known)| {
                known.name == context.name && registry.receivers.get(id) == scope.as_ref()
            })
        };
        if taken {
            return Err(match scope {
                None => format!("prompt context \"{}\" is already registered", context.name),
                Some(_) => format!(
                    "prompt context \"{}\" is already registered in this scope",
                    context.name
                ),
            });
        }
        self.insert(ctx, |registry, id| registry.contexts.push((id, context)))
    }

    /// Register a prompt variable; names are unique.
    pub fn variable(
        self: &Arc<Self>,
        ctx: &Context,
        name: &str,
        provider: Arc<VariableProvider>,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        if !valid_variable(name) {
            return Err(format!(
                "prompt variable name \"{name}\" must match /^[a-z][a-z0-9_]*$/"
            ));
        }
        if self
            .registry
            .lock()
            .unwrap()
            .variables
            .iter()
            .any(|(_, known, _)| known == name)
        {
            return Err(format!("prompt variable \"{name}\" is already registered"));
        }
        let name = name.to_owned();
        self.insert(ctx, |registry, id| {
            registry.variables.push((id, name, provider))
        })
    }

    /// Assemble the sections and contexts of one step.
    pub fn assemble(&self, context: &AssembleContext) -> Result<Assembly, String> {
        self.assemble_admitted(context, None)
    }

    /// [`Self::assemble`] for an agent whose Session has admitted the
    /// sections named in `admitted`: a captured name that is retired but was
    /// never admitted is forgotten instead of retired (the original reads
    /// the Session's committed state before assembling).
    pub fn assemble_admitted(
        &self,
        context: &AssembleContext,
        admitted: Option<&std::collections::HashSet<String>>,
    ) -> Result<Assembly, String> {
        crate::debug_assert_host_thread!();
        let (sections, contexts, variables) = {
            let mut registry = self.registry.lock().unwrap();
            let registry = &mut *registry;
            let mut by_name: Vec<Effective> = Vec::new();
            let mut visible: IndexMap<String, Vec<Arc<SectionRegistration>>> = IndexMap::new();
            let viewer = context.agent.as_ref().map(|agent| agent.id());
            // Global registrations first, then the viewer's own layer, so a
            // scoped section of a name wins over the global one.
            let ordered: Vec<Arc<SectionRegistration>> = registry
                .sections
                .iter()
                .filter(|(id, _)| !registry.receivers.contains_key(id))
                .chain(registry.sections.iter().filter(|(id, _)| {
                    registry.receivers.contains_key(id) && registry.visible(*id, viewer.as_deref())
                }))
                .map(|(_, registration)| registration.clone())
                .collect();
            for registration in &ordered {
                let name = &registration.section.name;
                by_name.retain(|known| known.section.name != *name);
                by_name.push(Effective {
                    section: registration.section.clone(),
                    lifecycle: registration.lifecycle.clone(),
                    retire: false,
                });
                visible.entry(name.clone()).or_default().push(registration.clone());
            }
            if let Some(agent) = &context.agent {
                // Captured registrations outlive their disposal for the
                // Sessions that saw them; one whose agent is gone forgets them.
                let session = agent.id();
                registry
                    .captured
                    .retain(|captured| captured.session == session || captured.agent.strong_count() > 0);
                let index = match registry.captured.iter().position(|captured| captured.session == session) {
                    Some(index) => index,
                    None => {
                        registry.captured.push(Captured {
                            agent: Arc::downgrade(agent),
                            session,
                            names: IndexMap::new(),
                        });
                        registry.captured.len() - 1
                    }
                };
                let captured = &mut registry.captured[index];
                captured.agent = Arc::downgrade(agent);
                let captured = &mut captured.names;
                for (name, registrations) in visible {
                    captured.insert(name, registrations);
                }
                let mut forgotten = Vec::new();
                for (name, registrations) in captured.iter() {
                    let mut retired: Option<&SectionRegistration> = None;
                    let mut last = None;
                    for registration in registrations {
                        let Some(at) = *registration.disposed_at.lock().unwrap() else {
                            // Any live owner keeps the name active (kept from
                            // the original; without scope layers a live owner
                            // is always visible, so its list was just replaced).
                            retired = None;
                            break;
                        };
                        if last.is_none_or(|last| at > last) {
                            retired = Some(registration);
                            last = Some(at);
                        }
                    }
                    let Some(retired) = retired else { continue };
                    if admitted.is_some_and(|admitted| !admitted.contains(name)) {
                        forgotten.push(name.clone());
                        continue;
                    }
                    // Without committed state, admission drops the
                    // retirement of a name the Session never admitted.
                    by_name.retain(|known| known.section.name != *name);
                    by_name.push(Effective {
                        section: PromptSection {
                            name: name.clone(),
                            order: retired.section.order,
                            text: Text::Static(retired.lifecycle.retirement.clone().unwrap_or_else(|| {
                                format!("The earlier instructions from {name} no longer apply.")
                            })),
                            interpolate: false,
                        },
                        lifecycle: SectionLifecycle::default(),
                        retire: true,
                    });
                }
                for name in forgotten {
                    captured.shift_remove(&name);
                }
            }
            // The viewer's scoped context replaces a global one of its name.
            let mut contexts: Vec<PromptContext> = Vec::new();
            for (id, entry) in &registry.contexts {
                if !registry.visible(*id, viewer.as_deref()) {
                    continue;
                }
                let scoped = registry.receivers.contains_key(id);
                match contexts.iter().position(|known| known.name == entry.name) {
                    Some(index) if scoped => contexts[index] = entry.clone(),
                    Some(_) => {}
                    None => contexts.push(entry.clone()),
                }
            }
            let variables: Vec<(String, Arc<VariableProvider>)> = registry
                .variables
                .iter()
                .map(|(_, name, provider)| (name.clone(), provider.clone()))
                .collect();
            (by_name, contexts, variables)
        };
        let variables: Vec<(String, Option<String>)> = variables
            .into_iter()
            .map(|(name, provider)| (name, provider(context)))
            .collect();
        let mut sections = sections;
        sections.sort_by(|a, b| {
            a.section
                .order
                .partial_cmp(&b.section.order)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| compare_names(&a.section.name, &b.section.name))
        });
        let complete: Vec<&Effective> = sections.iter().filter(|entry| entry.lifecycle.complete).collect();
        if complete.len() > 1 {
            let names: Vec<String> = complete
                .iter()
                .map(|entry| serde_json::to_string(&entry.section.name).unwrap_or_default())
                .collect();
            return Err(format!(
                "multiple complete prompt sections are active: {}",
                names.join(", ")
            ));
        }
        let has_complete = complete.len() == 1;
        let mut rendered = Vec::new();
        let mut admission = Vec::new();
        for Effective { section, lifecycle, retire } in sections {
            let text = section
                .text
                .resolve(context)
                .map_err(|error| format!("system prompt section {:?} failed: {error}", section.name))?;
            // Every provider runs; a complete section is then the only
            // section of the assembly.
            if has_complete && !lifecycle.complete {
                continue;
            }
            let text = if section.interpolate {
                interpolate(&text, &variables, "section", &section.name)?
            } else {
                text
            };
            let text = text.trim().to_owned();
            admission.push(AdmissionSection {
                name: section.name.clone(),
                order: section.order,
                text: text.clone(),
                replacement: lifecycle.replacement.map(|notice| notice.trim().to_owned()),
                retire,
                complete: lifecycle.complete,
            });
            if !retire {
                rendered.push(Rendered {
                    name: section.name,
                    order: section.order,
                    text,
                });
            }
        }
        let mut contexts = contexts;
        contexts.sort_by(|a, b| {
            a.order
                .partial_cmp(&b.order)
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut rendered_contexts = Vec::new();
        for entry in contexts {
            let text = entry
                .text
                .resolve(context)
                .map_err(|error| format!("runtime context {:?} failed: {error}", entry.name))?;
            let text = if entry.interpolate {
                interpolate(&text, &variables, "context", &entry.name)?
            } else {
                text
            };
            if !text.is_empty() {
                rendered_contexts.push(Rendered {
                    name: entry.name,
                    order: entry.order,
                    text,
                });
            }
        }
        Ok(Assembly {
            sections: rendered,
            contexts: rendered_contexts,
            admission,
        })
    }
}

#[cfg(test)]
impl SystemPrompt {
    /// The names `session` has captured.
    fn captured_names(&self, session: &str) -> Vec<String> {
        let registry = self.registry.lock().unwrap();
        registry
            .captured
            .iter()
            .filter(|captured| captured.session == session)
            .flat_map(|captured| captured.names.keys().cloned())
            .collect()
    }
}

/// One effective section of an assembly before rendering.
struct Effective {
    section: PromptSection,
    lifecycle: SectionLifecycle,
    retire: bool,
}

#[cfg(test)]
mod tests {
    use super::interpolate;

    #[test]
    fn interpolates_registered_variables_and_rejects_unknown_ones() {
        let vars = vec![("model".to_owned(), Some("m".to_owned()))];
        assert_eq!(
            interpolate("powered by {{model}}.", &vars, "section", "s").unwrap(),
            "powered by m."
        );
        assert_eq!(
            interpolate("literal {{ only", &vars, "section", "s").unwrap(),
            "literal {{ only"
        );
        assert!(interpolate("{{provider}}", &vars, "section", "s")
            .unwrap_err()
            .contains("registered variables: model"));
    }
}

#[cfg(test)]
mod lifecycle_tests {
    //! packages/core/system-prompt/tests/admission.spec.ts and
    //! system-prompt.spec.ts: section retirement, replacement and complete
    //! prompts, from the registry through admission into committed state.
    use super::*;
    use crate::plugins::context::testkit::{self, Clock, TestAgent};
    use crate::system_prompt::{Committed, Presentation};
    use std::collections::HashMap;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Session {
        agent: AgentRef,
        committed: Committed,
        nodes: usize,
    }

    fn session(id: &str) -> Session {
        Session {
            agent: TestAgent::new(id, &Clock::at(0.0)),
            committed: Committed::default(),
            nodes: 0,
        }
    }

    /// As the agent loop assembles: with the Session's committed names.
    fn assemble(prompt: &SystemPrompt, session: &Session) -> Assembly {
        prompt
            .assemble_admitted(
                &AssembleContext {
                    agent: Some(session.agent.clone()),
                    provider: "mock".into(),
                    model: "mock".into(),
                },
                Some(&session.committed.section_names()),
            )
            .unwrap()
    }

    /// The `system/message` data each admission would append.
    fn writes(session: &Session, assembly: Assembly) -> Vec<serde_json::Value> {
        let presentation = Presentation::from_admission(assembly.admission);
        session
            .committed
            .updates(&presentation, (1, 1), session.nodes == 0, Vec::new())
            .unwrap()
            .into_iter()
            .map(|input| serde_json::from_str(input.data.get()).unwrap())
            .collect()
    }

    /// Admit `assembly` (or a fresh one); each admitted message's texts.
    fn admit(session: &mut Session, assembly: Assembly) -> Vec<String> {
        let presentation = Presentation::from_admission(assembly.admission);
        let updates = session
            .committed
            .updates(&presentation, (1, 1), session.nodes == 0, Vec::new())
            .unwrap();
        let mut texts = Vec::new();
        for input in updates {
            let row = format!(r#"{{"type":"system/message","data":{}}}"#, input.data.get());
            let row: crate::session_history::Fields = serde_json::from_str(&row).unwrap();
            session.committed.observe("system/message", &row);
            session.nodes += 1;
            let data: serde_json::Value = serde_json::from_str(input.data.get()).unwrap();
            let text: Vec<String> = data["message"]["content"]
                .as_array()
                .unwrap()
                .iter()
                .filter_map(|block| block["text"].as_str())
                .filter(|text| !text.is_empty())
                .map(str::to_owned)
                .collect();
            texts.push(text.join("\n\n"));
        }
        texts
    }

    fn commit(prompt: &SystemPrompt, session: &mut Session) -> Vec<String> {
        let assembly = assemble(prompt, session);
        admit(session, assembly)
    }

    fn section(name: &str, order: f64, text: Text) -> PromptSection {
        PromptSection { name: name.into(), order, text, interpolate: true }
    }

    fn fixed(text: &str) -> Text {
        Text::Static(text.into())
    }

    fn shared(text: &Arc<Mutex<String>>) -> Text {
        let text = text.clone();
        Text::Provided(Arc::new(move |_: &AssembleContext| text.lock().unwrap().clone()))
    }

    fn retiring(notice: &str) -> SectionLifecycle {
        SectionLifecycle { retirement: Some(notice.into()), ..SectionLifecycle::default() }
    }

    fn complete() -> SectionLifecycle {
        SectionLifecycle { complete: true, ..SectionLifecycle::default() }
    }

    fn setup() -> (tempfile::TempDir, Context, Arc<SystemPrompt>) {
        let dir = testkit::scratch("sp-lifecycle");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        (dir, ctx, SystemPrompt::new())
    }

    /// An agent-scoped (receiver) registration (`childCtx.systemPrompt`):
    /// visible only to that agent's assemblies, over the global layer, with
    /// context names unique per layer, and withdrawn with its scope.
    #[test]
    fn scoped_sections_and_contexts_are_seen_only_by_their_agent() {
        struct Scoped;
        impl crate::plugin_host::Plugin for Scoped {
            fn name(&self) -> &str {
                "scoped"
            }
            fn apply(&self, _ctx: &Context, _config: serde_json::Value) -> Result<(), String> {
                Ok(())
            }
        }
        let (_dir, ctx, prompt) = setup();
        let scope = |id: &str| {
            let fiber = ctx
                .plugin(
                    Arc::new(Scoped),
                    serde_json::Value::Null,
                    crate::plugin_host::context::Scope { receiver: Some(id.into()), ..Default::default() },
                )
                .unwrap();
            (ctx.for_fiber(fiber.clone()), fiber)
        };
        let context = |name: &str, text: &str| PromptContext {
            name: name.into(),
            order: 1.0,
            text: Text::Static(text.into()),
            interpolate: false,
        };
        let (child, child_fiber) = scope("child");
        let (other, _other_fiber) = scope("other");
        prompt.context(&ctx, context("shared", "global")).unwrap();
        prompt.context(&child, context("shared", "child override")).unwrap();
        prompt.context(&child, context("delegation", "delegated")).unwrap();
        prompt.context(&other, context("delegation", "other delegated")).unwrap();
        assert_eq!(
            prompt.context(&child, context("delegation", "again")).err().unwrap(),
            "prompt context \"delegation\" is already registered in this scope"
        );
        assert_eq!(
            prompt.context(&ctx, context("shared", "again")).err().unwrap(),
            "prompt context \"shared\" is already registered"
        );
        prompt.section(&ctx, section("base", 1.0, fixed("Base."))).unwrap();
        prompt.section(&child, section("persona", 0.5, fixed("Child persona."))).unwrap();
        prompt.section(&child, section("base", 1.0, fixed("Child base."))).unwrap();
        let view = |id: Option<&str>| {
            let agent = id.map(|id| session(id).agent);
            let assembly = prompt
                .assemble(&AssembleContext { agent, provider: "mock".into(), model: "mock".into() })
                .unwrap();
            let texts = |rendered: &[Rendered]| rendered.iter().map(|entry| entry.text.clone()).collect::<Vec<_>>();
            (texts(&assembly.sections), texts(&assembly.contexts))
        };
        assert_eq!(view(None), (vec!["Base.".to_owned()], vec!["global".to_owned()]));
        assert_eq!(view(Some("parent")), (vec!["Base.".to_owned()], vec!["global".to_owned()]));
        assert_eq!(
            view(Some("child")),
            (
                vec!["Child persona.".to_owned(), "Child base.".to_owned()],
                vec!["child override".to_owned(), "delegated".to_owned()]
            )
        );
        assert_eq!(view(Some("other")), (vec!["Base.".to_owned()], vec!["global".to_owned(), "other delegated".to_owned()]));
        child_fiber.stop(&ctx);
        assert_eq!(view(Some("child")).1, vec!["global".to_owned()]);
        prompt.context(&ctx, context("delegation", "now global")).unwrap();
        assert_eq!(view(Some("other")).1, vec!["global".to_owned(), "other delegated".to_owned()]);
    }

    #[test]
    fn introduces_sections_in_order_and_sends_only_changed_rendered_text() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let directory = Arc::new(Mutex::new("/first".to_owned()));
        let value = directory.clone();
        prompt
            .variable(&ctx, "directory", Arc::new(move |_: &AssembleContext| Some(value.lock().unwrap().clone())))
            .unwrap();
        prompt.section(&ctx, section("stable", 1.0, fixed("Stable instructions."))).unwrap();
        prompt
            .section_with(
                &ctx,
                section("directory", 2.0, fixed("Directory: {{directory}}")),
                SectionLifecycle { replacement: Some("The directory has changed.".into()), ..SectionLifecycle::default() },
            )
            .unwrap();
        let prepared = writes(&h, assemble(&prompt, &h));
        assert_eq!(
            prepared[0]["message"]["source"]["sections"],
            serde_json::json!([
                {"name": "stable", "order": 1, "state": "active", "contentIndex": 0},
                {"name": "directory", "order": 2, "state": "active", "contentIndex": 1},
            ])
        );
        assert_eq!(
            serde_json::to_string(&prepared[0]["message"]["source"]["sections"][0]).unwrap(),
            r#"{"name":"stable","order":1,"state":"active","contentIndex":0}"#
        );
        assert_eq!(commit(&prompt, &mut h), ["Stable instructions.\n\nDirectory: /first"]);
        assert!(commit(&prompt, &mut h).is_empty());
        *directory.lock().unwrap() = "/second".into();
        let changed = writes(&h, assemble(&prompt, &h));
        assert_eq!(
            changed[0]["message"]["source"]["sections"],
            serde_json::json!([{"name": "directory", "order": 2, "state": "active", "contentIndex": 1, "noticeIndex": [0]}])
        );
        assert_eq!(commit(&prompt, &mut h), ["The directory has changed.\n\nDirectory: /second"]);
        assert!(commit(&prompt, &mut h).is_empty());
    }

    #[test]
    fn retires_through_producer_disposal_without_calling_its_text_callback_again() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = calls.clone();
        let producer = prompt
            .section_with(
                &ctx,
                section(
                    "plugin",
                    1.0,
                    Text::Provided(Arc::new(move |_: &AssembleContext| {
                        counted.fetch_add(1, Ordering::SeqCst);
                        "Plugin instructions.".into()
                    })),
                ),
                retiring("Plugin instructions no longer apply."),
            )
            .unwrap();
        assert_eq!(commit(&prompt, &mut h), ["Plugin instructions."]);
        producer.dispose();
        assert_eq!(commit(&prompt, &mut h), ["Plugin instructions no longer apply."]);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert!(commit(&prompt, &mut h).is_empty());
        let mut fresh = session("fresh");
        assert_eq!(commit(&prompt, &mut fresh), [""]);
        prompt.section(&ctx, section("plugin", 1.0, fixed("Plugin instructions."))).unwrap();
        assert_eq!(commit(&prompt, &mut h), ["Plugin instructions."]);
    }

    #[test]
    fn coalesces_retirement_and_reentry_before_admission() {
        for changed in [false, true] {
            let (_dir, ctx, prompt) = setup();
            let mut h = session("sections");
            let register = |text: &str| {
                prompt
                    .section_with(&ctx, section("plugin", 1.0, fixed(text)), retiring("Plugin instructions no longer apply."))
                    .unwrap()
            };
            let producer = register("Plugin instructions.");
            assert_eq!(commit(&prompt, &mut h), ["Plugin instructions."]);
            producer.dispose();
            let retired = assemble(&prompt, &h).admission.into_iter().find(|entry| entry.name == "plugin").unwrap();
            assert!(retired.retire);
            assert_eq!(retired.text, "Plugin instructions no longer apply.");
            let _again = register(if changed { "Updated plugin instructions." } else { "Plugin instructions." });
            if changed {
                assert_eq!(
                    commit(&prompt, &mut h),
                    ["The following replaces the earlier instructions from plugin.\n\nUpdated plugin instructions."]
                );
            } else {
                assert!(commit(&prompt, &mut h).is_empty());
            }
            assert!(commit(&prompt, &mut h).is_empty());
        }
    }

    #[test]
    fn admits_blank_text_updates_and_retires_once_when_disposed() {
        for blank in ["", "\n", " \n\t "] {
            let (_dir, ctx, prompt) = setup();
            let mut h = session("sections");
            let text = Arc::new(Mutex::new("Current instructions.".to_owned()));
            let release = prompt.section(&ctx, section("plugin", 1.0, shared(&text))).unwrap();
            commit(&prompt, &mut h);
            *text.lock().unwrap() = blank.into();
            assert_eq!(commit(&prompt, &mut h), ["The earlier instructions from plugin no longer apply."]);
            *text.lock().unwrap() = "\n\n".into();
            assert!(commit(&prompt, &mut h).is_empty());
            *text.lock().unwrap() = "Live again.".into();
            commit(&prompt, &mut h);
            release.dispose();
            assert_eq!(commit(&prompt, &mut h), ["The earlier instructions from plugin no longer apply."]);
            assert!(commit(&prompt, &mut h).is_empty());
        }
    }

    #[test]
    fn shares_one_source_definition_across_sessions_without_sharing_retirement_progress() {
        let (_dir, ctx, prompt) = setup();
        let mut first = session("first");
        let mut second = session("second");
        let release = prompt.section(&ctx, section("shared", 1.0, fixed("Shared."))).unwrap();
        commit(&prompt, &mut first);
        commit(&prompt, &mut second);
        release.dispose();
        assert_eq!(commit(&prompt, &mut first), ["The earlier instructions from shared no longer apply."]);
        assert!(commit(&prompt, &mut first).is_empty());
        assert_eq!(commit(&prompt, &mut second), ["The earlier instructions from shared no longer apply."]);
        assert!(commit(&prompt, &mut second).is_empty());
        let retired = writes(&first, assemble(&prompt, &first));
        assert!(retired.is_empty());
    }

    #[test]
    fn uses_the_final_disposed_definition_when_all_owners_leave_between_assemblies() {
        for first_out in [false, true] {
            let (_dir, ctx, prompt) = setup();
            let mut h = session("sections");
            let a = prompt.section_with(&ctx, section("shared", 1.0, fixed("A.")), retiring("A retired.")).unwrap();
            let b = prompt.section_with(&ctx, section("shared", 1.0, fixed("B.")), retiring("B retired.")).unwrap();
            assert_eq!(commit(&prompt, &mut h), ["B."]);
            if first_out {
                a.dispose();
                b.dispose();
            } else {
                b.dispose();
                a.dispose();
            }
            assert_eq!(commit(&prompt, &mut h), [if first_out { "B retired." } else { "A retired." }]);
            assert!(commit(&prompt, &mut h).is_empty());
            let events = writes(&h, assemble(&prompt, &h));
            assert!(events.is_empty());
        }
    }

    #[test]
    fn keeps_a_captured_name_active_while_any_owner_lives() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let first = prompt.section_with(&ctx, section("shared", 1.0, fixed("Same.")), retiring("First retired.")).unwrap();
        let _second = prompt.section_with(&ctx, section("shared", 1.0, fixed("Same.")), retiring("Second retired.")).unwrap();
        assert_eq!(commit(&prompt, &mut h), ["Same."]);
        first.dispose();
        assert!(commit(&prompt, &mut h).is_empty());
    }

    #[test]
    fn forgets_a_name_once_its_retirement_is_committed_or_it_was_never_admitted() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let admitted = prompt.section(&ctx, section("admitted", 1.0, fixed("Admitted."))).unwrap();
        let _kept = prompt.section(&ctx, section("kept", 2.0, fixed("Kept."))).unwrap();
        commit(&prompt, &mut h);
        let unseen = prompt.section(&ctx, section("unseen", 3.0, fixed("Unseen."))).unwrap();
        let accepted = assemble(&prompt, &h);
        drop(accepted);
        unseen.dispose();
        admitted.dispose();
        assert_eq!(commit(&prompt, &mut h), ["The earlier instructions from admitted no longer apply."]);
        assert_eq!(prompt.captured_names("sections"), ["admitted", "kept"]);
        assert!(commit(&prompt, &mut h).is_empty());
        assert_eq!(prompt.captured_names("sections"), ["kept"]);
    }

    #[test]
    fn a_later_agent_of_the_same_session_receives_the_retirement() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let release = prompt.section(&ctx, section("policy", 1.0, fixed("Policy."))).unwrap();
        commit(&prompt, &mut h);
        h.agent = TestAgent::new("sections", &Clock::at(0.0));
        release.dispose();
        assert_eq!(commit(&prompt, &mut h), ["The earlier instructions from policy no longer apply."]);
    }

    #[test]
    fn records_retirements_with_the_original_section_state() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let release = prompt.section_with(&ctx, section("shared", 1.0, fixed("Shared.")), retiring("Shared retired.")).unwrap();
        commit(&prompt, &mut h);
        release.dispose();
        let retired = writes(&h, assemble(&prompt, &h));
        assert_eq!(
            serde_json::to_string(&retired[0]["message"]["source"]).unwrap(),
            r#"{"kind":"system-prompt","sections":[{"name":"shared","state":"retired","noticeIndex":[0]}]}"#
        );
    }

    #[test]
    fn does_not_retire_rejected_candidates_or_sources_never_captured() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let release = prompt.section(&ctx, section("policy", 1.0, fixed("Uncommitted."))).unwrap();
        assert_eq!(writes(&h, assemble(&prompt, &h)).len(), 1);
        release.dispose();
        assert_eq!(commit(&prompt, &mut h), [""]);
        let other = prompt.section(&ctx, section("transient", 1.0, fixed("Unobserved."))).unwrap();
        other.dispose();
        assert!(commit(&prompt, &mut h).is_empty());
    }

    #[test]
    fn keeps_an_accepted_assembly_stable_when_its_registration_is_disposed_before_admission() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let release = prompt.section(&ctx, section("policy", 1.0, fixed("Accepted instructions."))).unwrap();
        let accepted = assemble(&prompt, &h);
        release.dispose();
        assert_eq!(admit(&mut h, accepted), ["Accepted instructions."]);
        assert_eq!(commit(&prompt, &mut h), ["The earlier instructions from policy no longer apply."]);
    }

    #[test]
    fn preserves_history_through_complete_prompt_entry_changes_empty_text_and_exit() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        prompt.section(&ctx, section("normal", 1.0, fixed("Ordinary instructions."))).unwrap();
        commit(&prompt, &mut h);
        let text = Arc::new(Mutex::new("Exclusive instructions.".to_owned()));
        let dispose = prompt.section_with(&ctx, section("exclusive", 2.0, shared(&text)), complete()).unwrap();
        let entry = writes(&h, assemble(&prompt, &h));
        assert_eq!(entry[0]["message"]["source"]["reset"], true);
        assert_eq!(entry[0]["message"]["source"]["complete"], true);
        assert_eq!(
            commit(&prompt, &mut h),
            ["From this point onward, the following complete system prompt replaces all earlier system-prompt sections.\n\nExclusive instructions."]
        );
        assert!(commit(&prompt, &mut h).is_empty());
        *text.lock().unwrap() = "Changed exclusive instructions.".into();
        assert_eq!(
            commit(&prompt, &mut h),
            ["From this point onward, the following complete system prompt replaces all earlier system-prompt sections.\n\nChanged exclusive instructions."]
        );
        *text.lock().unwrap() = String::new();
        assert_eq!(commit(&prompt, &mut h), ["From this point onward, none of the earlier system-prompt sections apply."]);
        assert!(commit(&prompt, &mut h).is_empty());
        dispose.dispose();
        assert_eq!(
            commit(&prompt, &mut h),
            ["From this point onward, the following system-prompt sections replace all earlier system-prompt sections.\n\nOrdinary instructions.\n\nThe earlier instructions from exclusive no longer apply."]
        );
        assert!(commit(&prompt, &mut h).is_empty());
        assert_eq!(h.nodes, 5);
    }

    #[test]
    fn exits_complete_text_into_no_active_sections() {
        for text in ["", "Exclusive instructions."] {
            let (_dir, ctx, prompt) = setup();
            let mut h = session("sections");
            let dispose = prompt.section_with(&ctx, section("exclusive", 1.0, fixed(text)), complete()).unwrap();
            assert_eq!(commit(&prompt, &mut h), [text]);
            assert!(commit(&prompt, &mut h).is_empty());
            dispose.dispose();
            assert_eq!(
                commit(&prompt, &mut h),
                ["From this point onward, none of the earlier system-prompt sections apply.\n\nThe earlier instructions from exclusive no longer apply."]
            );
            assert!(commit(&prompt, &mut h).is_empty());
            prompt.section(&ctx, section("exclusive", 1.0, fixed("Ordinary instructions."))).unwrap();
            assert_eq!(commit(&prompt, &mut h), ["Ordinary instructions."]);
        }
    }

    #[test]
    fn restores_unchanged_ordinary_text_after_a_complete_override_with_the_same_name() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let remove = prompt.section(&ctx, section("policy", 1.0, fixed("Same instructions."))).unwrap();
        commit(&prompt, &mut h);
        remove.dispose();
        let leave = prompt.section_with(&ctx, section("policy", 1.0, fixed("Same instructions.")), complete()).unwrap();
        assert_eq!(
            commit(&prompt, &mut h),
            ["From this point onward, the following complete system prompt replaces all earlier system-prompt sections.\n\nSame instructions."]
        );
        leave.dispose();
        prompt.section(&ctx, section("policy", 1.0, fixed("Same instructions."))).unwrap();
        assert_eq!(
            commit(&prompt, &mut h),
            ["From this point onward, the following system-prompt sections replace all earlier system-prompt sections.\n\nSame instructions."]
        );
        assert!(commit(&prompt, &mut h).is_empty());
    }

    #[test]
    fn includes_a_producer_retirement_notice_when_leaving_a_complete_override() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let leave = prompt
            .section_with(
                &ctx,
                section("exclusive", 1.0, fixed("Exclusive instructions.")),
                SectionLifecycle { complete: true, retirement: Some("The exclusive task has ended.".into()), ..SectionLifecycle::default() },
            )
            .unwrap();
        commit(&prompt, &mut h);
        leave.dispose();
        assert_eq!(
            commit(&prompt, &mut h),
            ["From this point onward, none of the earlier system-prompt sections apply.\n\nThe exclusive task has ended."]
        );
        assert!(commit(&prompt, &mut h).is_empty());
    }

    #[test]
    fn allows_a_text_update_without_a_replacement_notice() {
        let (_dir, ctx, prompt) = setup();
        let mut h = session("sections");
        let text = Arc::new(Mutex::new("Before.".to_owned()));
        prompt
            .section_with(
                &ctx,
                section("policy", 1.0, shared(&text)),
                SectionLifecycle { replacement: Some(String::new()), ..SectionLifecycle::default() },
            )
            .unwrap();
        commit(&prompt, &mut h);
        *text.lock().unwrap() = "After.".into();
        let update = writes(&h, assemble(&prompt, &h));
        assert_eq!(
            update[0]["message"]["source"]["sections"],
            serde_json::json!([{"name": "policy", "order": 1, "state": "active", "contentIndex": 0}])
        );
        assert_eq!(update[0]["message"]["content"], serde_json::json!([{"type": "text", "text": "After."}]));
        assert_eq!(commit(&prompt, &mut h), ["After."]);
    }

    #[test]
    fn restores_one_complete_section_and_rejects_two() {
        let (_dir, ctx, prompt) = setup();
        let none = AssembleContext { agent: None, provider: "p".into(), model: "m".into() };
        prompt.section_with(&ctx, section("complete", 10.0, fixed("Exact prompt.")), complete()).unwrap();
        prompt.section(&ctx, section("extra", 20.0, fixed("extra"))).unwrap();
        let assembly = prompt.assemble(&none).unwrap();
        assert_eq!(
            assembly.sections,
            [Rendered { name: "complete".into(), order: 10.0, text: "Exact prompt.".into() }]
        );
        assert!(assembly.admission[0].complete);
        let (_dir, ctx, prompt) = setup();
        prompt.section_with(&ctx, section("first", 10.0, fixed("first")), complete()).unwrap();
        prompt.section_with(&ctx, section("second", 20.0, fixed("second")), complete()).unwrap();
        assert_eq!(
            prompt.assemble(&none).err().unwrap(),
            "multiple complete prompt sections are active: \"first\", \"second\""
        );
    }

    #[test]
    fn rejects_blank_retirements_and_non_finite_orders() {
        let (_dir, ctx, prompt) = setup();
        assert_eq!(
            prompt.section_with(&ctx, section("blank", 1.0, fixed("x")), retiring(" \n")).err().unwrap(),
            "retirement for prompt section \"blank\" requires nonempty literal text"
        );
        assert_eq!(
            prompt.section(&ctx, section("nan", f64::NAN, fixed("x"))).err().unwrap(),
            "prompt section \"nan\" order must be a finite number"
        );
    }
}
