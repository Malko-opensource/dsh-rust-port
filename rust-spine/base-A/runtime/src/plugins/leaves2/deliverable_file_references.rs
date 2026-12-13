//! `@deepseek-ai/dsh-deliverable-file-references`
//! (packages/deliverables/deliverable-file-references/src/index.ts): the
//! desktop file-reference guidance section, registered without a GUI.
//!
//! Known difference: the original section also declares a `retirement`
//! text; the port's `systemPrompt` has no retirement slot yet (spine ask 10).
use crate::plugin_host::fiber::{Inject, Plugin};
use crate::plugin_host::registries::system_prompt::{PromptSection, SystemPrompt, Text};
use crate::plugin_host::Context;
use serde_json::Value;
use std::sync::Arc;

pub const PACKAGE: &str = "@deepseek-ai/dsh-deliverable-file-references";
/// Stable Loader identity.
pub const NAME: &str = "deliverable-file-references";
/// The section name.
pub const SECTION: &str = "ui:deliverable-file-references";
/// The original's `retirement` text (not delivered yet; see the module docs).
pub const RETIREMENT: &str = "The instructions for ui:deliverable-file-references no longer apply.";

/// Static guidance for primary outputs and existing-file references.
pub const FILE_REFERENCE_PROMPT: &str = concat!(
    "Prefer showing the primary results within your final response alongside a brief explanation. ",
    "Use ![Description](</absolute/path/to/image.png>) when an image supports an explanation or comparison. Use [Description](</absolute/path/to/image.png>) when referring to an image or listing files. Enclose Markdown file destinations in angle brackets, especially paths containing spaces. ",
    "Do not call present just to list edited source files, or run commands to check whether a diff view will appear. ",
    "Use present to publish complete deliverables, including images, Office documents, spreadsheets, and slide decks, when separate access helps the user. Hosts that support file cards can show the presented file with preview and open actions. ",
    "Avoid repeating results already shown inline unless the separate card adds useful access. ",
    "Outside commands, configuration expressions, and code blocks, link every mention of an existing file, including repeats and tables, to its absolute path; append #L24 or #L24-L30 to the target for known lines. ",
    "Use the filename or a clear alias as the label, adding only enough parent directories to distinguish files; keep full paths out of labels. Default to the name alone; when precise locations matter, append :24 or :24\u{2013}30, with no # or L in the line suffix.",
);

struct DeliverableFileReferences;

impl Plugin for DeliverableFileReferences {
    fn name(&self) -> &str {
        NAME
    }
    fn inject(&self) -> Inject {
        Inject::required(&["systemPrompt"])
    }
    fn apply(&self, ctx: &Context, _config: Value) -> Result<(), String> {
        let prompt = ctx
            .get::<SystemPrompt>("systemPrompt")
            .ok_or("the systemPrompt service is unavailable")?;
        prompt.section(
            ctx,
            PromptSection {
                name: SECTION.into(),
                order: crate::plugins::core::section_order("DELIVERABLE_FILE_REFERENCES")?,
                text: Text::Static(FILE_REFERENCE_PROMPT.into()),
                interpolate: true,
            },
        )?;
        Ok(())
    }
}

pub fn plugin() -> Arc<dyn Plugin> {
    Arc::new(DeliverableFileReferences)
}

#[cfg(test)]
mod tests {
    //! packages/deliverables/deliverable-file-references/tests/prompt.spec.ts
    use super::*;
    use crate::plugin_host::registries::system_prompt::AssembleContext;
    use crate::plugins::context::testkit;
    use std::collections::HashMap;

    /// The inline snapshot of the original spec, verbatim.
    const EXPECTED: &str = "Prefer showing the primary results within your final response alongside a brief explanation. Use ![Description](</absolute/path/to/image.png>) when an image supports an explanation or comparison. Use [Description](</absolute/path/to/image.png>) when referring to an image or listing files. Enclose Markdown file destinations in angle brackets, especially paths containing spaces. Do not call present just to list edited source files, or run commands to check whether a diff view will appear. Use present to publish complete deliverables, including images, Office documents, spreadsheets, and slide decks, when separate access helps the user. Hosts that support file cards can show the presented file with preview and open actions. Avoid repeating results already shown inline unless the separate card adds useful access. Outside commands, configuration expressions, and code blocks, link every mention of an existing file, including repeats and tables, to its absolute path; append #L24 or #L24-L30 to the target for known lines. Use the filename or a clear alias as the label, adding only enough parent directories to distinguish files; keep full paths out of labels. Default to the name alone; when precise locations matter, append :24 or :24–30, with no # or L in the line suffix.";

    fn section(prompt: &SystemPrompt) -> Option<(String, f64)> {
        let context = AssembleContext { agent: None, provider: "mock".into(), model: "mock".into() };
        prompt
            .assemble(&context)
            .unwrap()
            .sections
            .into_iter()
            .find(|entry| entry.name == SECTION)
            .map(|entry| (entry.text, entry.order))
    }

    #[test]
    fn registers_final_response_file_reference_guidance_only_while_mounted() {
        let dir = testkit::scratch("dfr");
        let ctx = testkit::root_at(dir.path(), HashMap::new());
        let prompt = SystemPrompt::new();
        ctx.provide("systemPrompt", prompt.clone(), None).unwrap();
        let fiber = testkit::mount(&ctx, plugin(), Value::Null);
        assert_eq!(section(&prompt), Some((EXPECTED.to_owned(), 9000.0)));
        fiber.stop(&ctx);
        assert_eq!(section(&prompt), None);
    }
}
