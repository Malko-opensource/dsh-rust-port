//! Port of `@deepseek-ai/dsh-experimental-forge-gitlab` (partial): project and merge request
//! URL parsing (`src/urls.ts`) and the `glab` command rule with its `select`
//! (`src/commands.ts`). The `glab`/REST provider is not ported.

pub mod commands;
pub mod uri;
pub mod urls;

#[cfg(test)]
mod tests;
