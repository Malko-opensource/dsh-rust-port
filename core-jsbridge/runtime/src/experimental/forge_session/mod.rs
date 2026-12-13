//! Port of `@deepseek-ai/dsh-experimental-forge-session` (partial): the command and output
//! readers of `src/commands.ts` and `simpleOf` of `src/references.ts`. The shell tokenizer
//! (`shell-quote` parse in `simpleCommands`), the projection fold, the reference lookups, and
//! the Session service are not ported yet.

pub mod commands;
pub mod js_regex;

#[cfg(test)]
mod tests;
