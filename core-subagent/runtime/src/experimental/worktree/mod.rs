//! Port of `@deepseek-ai/dsh-experimental-worktree` (partial) and the tool declarations of
//! `tool-worktree`: request checks, generated names, the Git command lines the service runs,
//! the remote-branch choice of a fetch, worktree-list field reading, the Session projection,
//! and the error codes. Running Git under the sandbox, the working-directory moves, and archive
//! reclamation need the host's subprocess, sandbox, fs, and Session services.

pub mod spec;
pub mod tool;

#[cfg(test)]
mod tests;
