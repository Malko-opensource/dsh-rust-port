//! Thrown values as the original's MCP stack carries them: JavaScript
//! `Error`s with a name, a message, an optional errno-style `code`, a
//! `cause` chain, and the class identity the classifiers test
//! (`SdkError`, `SdkHttpError`, `ProtocolError`, `McpLocalError`, …).
use serde_json::Value;

/// Class identity of one error value.
#[derive(Clone, Debug, PartialEq)]
pub enum ErrorKind {
    /// A plain `Error` (or a subclass the classifiers do not test).
    Plain,
    /// A thrown non-Error value; `message` holds `String(value)`.
    NonError,
    /// `SdkError` with its `SdkErrorCode` string (`REQUEST_TIMEOUT`, …).
    Sdk { code: String, data: Option<Value> },
    /// `SdkHttpError`: an `SdkError` with the HTTP status and response text.
    SdkHttp {
        code: String,
        status: u16,
        status_text: String,
        text: Option<String>,
    },
    /// `ProtocolError`: a JSON-RPC error answer.
    Protocol { code: i64, data: Option<Value> },
    /// `UnauthorizedError` of the SDK auth layer.
    Unauthorized,
    /// `InsufficientScopeError` of the SDK auth layer.
    InsufficientScope,
    /// `McpLocalError` with its code.
    McpLocal { code: String },
    /// `McpToolError` with its code.
    McpTool { code: String },
}

/// One error value and its cause chain.
#[derive(Clone, Debug, PartialEq)]
pub struct ErrorValue {
    pub name: String,
    pub message: String,
    /// Errno-style `code` of system errors (`ENOENT`, `ECONNREFUSED`).
    pub errno: Option<String>,
    pub cause: Option<Box<ErrorValue>>,
    pub kind: ErrorKind,
    /// Extra classification marks used by the client (session refusal,
    /// authorization reason, missing template value).
    pub mark: Mark,
}

/// Subclass marks of `McpLocalError` / `McpToolError`.
#[derive(Clone, Debug, PartialEq, Default)]
pub enum Mark {
    #[default]
    None,
    /// `McpSessionRefused` (an `McpToolError` `MCP_SERVER_UNAVAILABLE`).
    SessionRefused,
    /// `McpAuthorizationRequired` with its reason.
    AuthorizationRequired(String),
    /// `MissingTemplateValue` (`MCP_CREDENTIAL_NOT_FOUND`).
    MissingTemplate,
    /// `McpToolRegistrationError`.
    Registration,
}

impl ErrorValue {
    pub fn plain(message: impl Into<String>) -> Self {
        Self::named("Error", message, ErrorKind::Plain)
    }

    pub fn named(name: &str, message: impl Into<String>, kind: ErrorKind) -> Self {
        Self {
            name: name.to_owned(),
            message: message.into(),
            errno: None,
            cause: None,
            kind,
            mark: Mark::None,
        }
    }

    /// A thrown non-Error value, already stringified.
    pub fn non_error(text: impl Into<String>) -> Self {
        Self::named("", text, ErrorKind::NonError)
    }

    pub fn sdk(code: &str, message: impl Into<String>) -> Self {
        Self::named(
            "SdkError",
            message,
            ErrorKind::Sdk {
                code: code.to_owned(),
                data: None,
            },
        )
    }

    pub fn sdk_http(code: &str, message: impl Into<String>, status: u16, status_text: &str, text: Option<String>) -> Self {
        Self::named(
            "SdkHttpError",
            message,
            ErrorKind::SdkHttp {
                code: code.to_owned(),
                status,
                status_text: status_text.to_owned(),
                text,
            },
        )
    }

    pub fn protocol(code: i64, message: impl Into<String>, data: Option<Value>) -> Self {
        Self::named("ProtocolError", message, ErrorKind::Protocol { code, data })
    }

    pub fn local(message: impl Into<String>, code: &str) -> Self {
        Self::named(
            "McpLocalError",
            message,
            ErrorKind::McpLocal {
                code: code.to_owned(),
            },
        )
    }

    pub fn tool(message: impl Into<String>, code: &str) -> Self {
        Self::named(
            "McpToolError",
            message,
            ErrorKind::McpTool {
                code: code.to_owned(),
            },
        )
    }

    pub fn with_cause(mut self, cause: ErrorValue) -> Self {
        self.cause = Some(Box::new(cause));
        self
    }

    pub fn with_errno(mut self, errno: &str) -> Self {
        self.errno = Some(errno.to_owned());
        self
    }

    pub fn with_mark(mut self, mark: Mark) -> Self {
        self.mark = mark;
        self
    }

    pub fn is_error(&self) -> bool {
        self.kind != ErrorKind::NonError
    }

    /// `String(error)` (`Error.prototype.toString`).
    pub fn display(&self) -> String {
        if !self.is_error() {
            return self.message.clone();
        }
        if self.name.is_empty() {
            self.message.clone()
        } else if self.message.is_empty() {
            self.name.clone()
        } else {
            format!("{}: {}", self.name, self.message)
        }
    }

    /// The SDK error code (`error.code` of an `SdkError`).
    pub fn sdk_code(&self) -> Option<&str> {
        match &self.kind {
            ErrorKind::Sdk { code, .. } | ErrorKind::SdkHttp { code, .. } => Some(code),
            _ => None,
        }
    }

    /// The harness code of an `McpLocalError` / `McpToolError`.
    pub fn harness_code(&self) -> Option<&str> {
        match &self.kind {
            ErrorKind::McpLocal { code } | ErrorKind::McpTool { code } => Some(code),
            _ => None,
        }
    }

    pub fn is_local(&self) -> bool {
        matches!(self.kind, ErrorKind::McpLocal { .. })
    }
}

/// `SdkErrorCode` strings used by the port.
pub mod sdk_code {
    pub const NOT_CONNECTED: &str = "NOT_CONNECTED";
    pub const REQUEST_TIMEOUT: &str = "REQUEST_TIMEOUT";
    pub const CONNECTION_CLOSED: &str = "CONNECTION_CLOSED";
    pub const INVALID_RESULT: &str = "INVALID_RESULT";
    pub const UNSUPPORTED_RESULT_TYPE: &str = "UNSUPPORTED_RESULT_TYPE";
    pub const LIST_PAGINATION_EXCEEDED: &str = "LIST_PAGINATION_EXCEEDED";
    pub const ERA_NEGOTIATION_FAILED: &str = "ERA_NEGOTIATION_FAILED";
    pub const METHOD_NOT_SUPPORTED: &str = "METHOD_NOT_SUPPORTED_BY_PROTOCOL_VERSION";
    pub const CAPABILITY_NOT_SUPPORTED: &str = "CAPABILITY_NOT_SUPPORTED";
    pub const CLIENT_HTTP_NOT_IMPLEMENTED: &str = "CLIENT_HTTP_NOT_IMPLEMENTED";
    pub const CLIENT_HTTP_AUTHENTICATION: &str = "CLIENT_HTTP_AUTHENTICATION";
    pub const CLIENT_HTTP_FORBIDDEN: &str = "CLIENT_HTTP_FORBIDDEN";
    pub const CLIENT_HTTP_FAILED_TO_OPEN_STREAM: &str = "CLIENT_HTTP_FAILED_TO_OPEN_STREAM";
    pub const CLIENT_HTTP_UNEXPECTED_CONTENT: &str = "CLIENT_HTTP_UNEXPECTED_CONTENT";
}
