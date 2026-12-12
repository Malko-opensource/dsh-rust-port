//! The `systemPrompt` service (packages/core/system-prompt): prompt sections,
//! runtime-context contributions and prompt variables, assembled per step
//! from the live registrations.
use super::AgentRef;
use crate::plugin_host::{Context, Effect};
use std::sync::{Arc, Mutex};

/// What providers see while one step assembles.
pub struct AssembleContext {
    pub agent: Option<AgentRef>,
    pub provider: String,
    pub model: String,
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
    /// Active sections, by order then name, trimmed and interpolated.
    pub sections: Vec<Rendered>,
    /// Non-empty runtime contexts, by order.
    pub contexts: Vec<Rendered>,
}

#[derive(Default)]
struct Registry {
    next: u64,
    sections: Vec<(u64, PromptSection)>,
    contexts: Vec<(u64, PromptContext)>,
    variables: Vec<(u64, String, Arc<VariableProvider>)>,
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
            id
        };
        let this = Arc::downgrade(self);
        ctx.effect(move || {
            if let Some(this) = this.upgrade() {
                let mut registry = this.registry.lock().unwrap();
                registry.sections.retain(|(entry, _)| *entry != id);
                registry.contexts.retain(|(entry, _)| *entry != id);
                registry.variables.retain(|(entry, _, _)| *entry != id);
            }
        })
    }

    /// Contribute a section; the latest registration of a name wins.
    pub fn section(
        self: &Arc<Self>,
        ctx: &Context,
        section: PromptSection,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        self.insert(ctx, |registry, id| registry.sections.push((id, section)))
    }

    /// Contribute a runtime-context entry; names are unique.
    pub fn context(
        self: &Arc<Self>,
        ctx: &Context,
        context: PromptContext,
    ) -> Result<Effect, String> {
        crate::debug_assert_host_thread!();
        if self
            .registry
            .lock()
            .unwrap()
            .contexts
            .iter()
            .any(|(_, known)| known.name == context.name)
        {
            return Err(format!(
                "prompt context \"{}\" is already registered",
                context.name
            ));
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
        crate::debug_assert_host_thread!();
        let (sections, contexts, variables) = {
            let registry = self.registry.lock().unwrap();
            let mut by_name: Vec<PromptSection> = Vec::new();
            for (_, section) in &registry.sections {
                by_name.retain(|known| known.name != section.name);
                by_name.push(section.clone());
            }
            let contexts: Vec<PromptContext> =
                registry.contexts.iter().map(|(_, c)| c.clone()).collect();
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
            a.order
                .partial_cmp(&b.order)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| compare_names(&a.name, &b.name))
        });
        let mut rendered = Vec::new();
        for section in sections {
            let text = section
                .text
                .resolve(context)
                .map_err(|error| format!("system prompt section {:?} failed: {error}", section.name))?;
            let text = if section.interpolate {
                interpolate(&text, &variables, "section", &section.name)?
            } else {
                text
            };
            rendered.push(Rendered {
                name: section.name,
                order: section.order,
                text: text.trim().to_owned(),
            });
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
        })
    }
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
