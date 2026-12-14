//! Port of `@deepseek-ai/dsh-experimental-webhook-github`: the GitHub webhook HTTP route as a
//! function from one received request to one response. The web server, credential store, and
//! webhook runtime stay with the host and reach the handler as closures.

pub mod body;
pub mod handler;

#[cfg(test)]
mod tests;
