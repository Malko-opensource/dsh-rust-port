//! Port of `@deepseek-ai/dsh-experimental-forge-github` (partial): remote and pull request URL
//! parsing (`src/urls.ts`) and the `gh` command rule with its `select` (`src/commands.ts`).
//! The `gh`/GraphQL provider (status, reviews, threads, viewer lists, writes) is not ported.

pub mod commands;
pub mod urls;

#[cfg(test)]
pub(crate) mod tests;
