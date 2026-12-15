//! The MCP SDK wire layer the harness depends on
//! (@modelcontextprotocol/client 2.2.0), ported to run on its own thread.
pub mod client;
pub mod error;
pub mod http;
pub mod js_json;
pub mod param_headers;
pub mod proxy;
pub mod runtime;
pub mod shape;
pub mod signal;
pub mod stdio;
pub mod transport;

pub type BoxFuture<'a, T> = std::pin::Pin<Box<dyn std::future::Future<Output = T> + Send + 'a>>;

/// `String.prototype.trim` (ECMAScript white space and line terminators).
pub fn js_trim(text: &str) -> &str {
    text.trim_matches(|c: char| {
        matches!(c, '\u{9}' | '\u{a}' | '\u{b}' | '\u{c}' | '\u{d}' | ' ' | '\u{a0}' | '\u{1680}' | '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}' | '\u{feff}')
            || ('\u{2000}'..='\u{200a}').contains(&c)
    })
}
