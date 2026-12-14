//! `render.ts`: model and UI rendering of persistent terminal tool results, every text bounded to a UTF-8 byte cap
//! with the original's truncation markers and cut points.
use crate::leaf_modules::output_retention::{Chunk, TextRetainer, TextRetentionStrategy};

const TRUNCATED: &str = "\n[output truncated]";

/// A terminal session's status (`RenderedSessionStatus`).
#[derive(Clone, Debug, PartialEq)]
pub enum SessionStatus {
    Running,
    Exited {
        exit_code: Option<i64>,
        signal: Option<String>,
    },
}

/// One session as listed (`RenderedSessionSnapshot`).
#[derive(Clone, Debug, PartialEq)]
pub struct SessionSnapshot {
    pub session_id: String,
    pub name: Option<String>,
    pub r#type: String,
    pub pid: Option<i64>,
    pub status: SessionStatus,
}

/// Why a send settled (`TerminalWaitReason`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaitReason {
    StdinRead,
    InferredIdle,
    Timeout,
    SessionExit,
}

impl WaitReason {
    pub fn as_str(self) -> &'static str {
        match self {
            WaitReason::StdinRead => "stdin_read",
            WaitReason::InferredIdle => "inferred_idle",
            WaitReason::Timeout => "timeout",
            WaitReason::SessionExit => "session_exit",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        Some(match text {
            "stdin_read" => WaitReason::StdinRead,
            "inferred_idle" => WaitReason::InferredIdle,
            "timeout" => WaitReason::Timeout,
            "session_exit" => WaitReason::SessionExit,
            _ => return None,
        })
    }
}

/// A settled interactive send (`RenderedSendResult`).
#[derive(Clone, Debug, PartialEq)]
pub struct SendResult {
    pub viewport: String,
    pub wait_reason: WaitReason,
    pub session_status: SessionStatus,
    pub truncated: bool,
}

/// One retained-output page (`RenderedReadResult`).
#[derive(Clone, Debug, PartialEq)]
pub struct ReadResult {
    pub text: String,
    pub total_lines: i64,
    pub line_begin: i64,
    pub line_end: i64,
    pub truncated: bool,
}

/// `new TextRetainer({ kind, maxBytes })`, one push, `finish().text`. The caps here are always non-negative
/// integers and the chunk a string, so the retainer cannot fail.
fn retain(text: &str, max_bytes: usize, head: bool) -> String {
    let max_bytes = max_bytes as f64;
    let strategy = if head {
        TextRetentionStrategy::Head { max_bytes }
    } else {
        TextRetentionStrategy::Tail { max_bytes }
    };
    let mut retainer = TextRetainer::new(strategy).expect("a non-negative integer budget");
    retainer
        .push(Chunk::Bytes(text.as_bytes().to_vec()))
        .expect("a byte chunk");
    let kept = retainer.finish().expect("byte chunks only");
    String::from_utf16_lossy(&kept.text)
}

fn fit_with_suffix(content: &str, suffix: &str, max_bytes: usize) -> String {
    let fixed = suffix.len();
    if fixed >= max_bytes {
        return retain(suffix, max_bytes, false);
    }
    format!("{}{suffix}", retain(content, max_bytes - fixed, false))
}

fn fit_with_prefix(prefix: &str, content: &str, max_bytes: usize) -> String {
    let fixed = format!("{prefix}{TRUNCATED}");
    if fixed.len() >= max_bytes {
        return retain(&fixed, max_bytes, true);
    }
    format!(
        "{prefix}{}{TRUNCATED}",
        retain(content, max_bytes - fixed.len(), false)
    )
}

fn bound_body_with_suffix(
    content: &str,
    metadata: &str,
    upstream_truncated: bool,
    max_bytes: usize,
) -> String {
    let suffix = format!(
        "{metadata}{}",
        if upstream_truncated { TRUNCATED } else { "" }
    );
    let complete = format!("{content}{suffix}");
    if complete.len() <= max_bytes {
        return complete;
    }
    fit_with_suffix(content, &format!("{metadata}{TRUNCATED}"), max_bytes)
}

fn status_text(status: &SessionStatus) -> String {
    match status {
        SessionStatus::Running => "running".into(),
        SessionStatus::Exited { exit_code, signal } => format!(
            "exited code={} signal={}",
            exit_code.map_or("null".to_string(), |code| code.to_string()),
            signal.as_deref().unwrap_or("null")
        ),
    }
}

/// `boundTerminalText`: one complete acknowledgement bounded to `max_bytes`, cut at UTF-8 boundaries, with the
/// truncation marker when it fits.
pub fn bound_terminal_text(text: &str, max_bytes: usize) -> String {
    if text.len() <= max_bytes {
        return text.to_string();
    }
    if TRUNCATED.len() >= max_bytes {
        return retain(TRUNCATED, max_bytes, false);
    }
    format!(
        "{}{TRUNCATED}",
        retain(text, max_bytes - TRUNCATED.len(), true)
    )
}

/// `renderSpawn`: a created session and its bounded MOTD.
pub fn render_spawn(snapshot: &SessionSnapshot, motd: &str, max_bytes: usize) -> String {
    let label = match &snapshot.name {
        None => snapshot.session_id.clone(),
        Some(name) => format!("{} ({name})", snapshot.session_id),
    };
    let prefix = format!(
        "started terminal session {label} [type: {}]\n",
        snapshot.r#type
    );
    let motd = if motd.is_empty() {
        "(no startup output)"
    } else {
        motd
    };
    let complete = format!("{prefix}{motd}");
    if complete.len() <= max_bytes {
        complete
    } else {
        fit_with_prefix(&prefix, motd, max_bytes)
    }
}

/// `renderSend`: a settled send's output plus its wait and session markers.
pub fn render_send(result: &SendResult, max_bytes: usize) -> String {
    let output = if result.viewport.is_empty() {
        "(no new output)"
    } else {
        &result.viewport
    };
    bound_body_with_suffix(
        output,
        &format!(
            "\n[wait: {}]\n[session: {}]",
            result.wait_reason.as_str(),
            status_text(&result.session_status)
        ),
        result.truncated,
        max_bytes,
    )
}

/// `renderSendRead`: one incremental background read, its delta and upstream truncation marker.
pub fn render_send_read(delta: &str, truncated: bool) -> String {
    let separator = if delta.ends_with('\n') || delta.is_empty() {
        ""
    } else {
        "\n"
    };
    format!(
        "{delta}{}",
        if truncated {
            format!("{separator}[output truncated]")
        } else {
            String::new()
        }
    )
}

/// `renderRead`: one bounded scrollback page with its pagination and truncation markers.
pub fn render_read(result: &ReadResult, max_bytes: usize) -> String {
    let output = if result.text.is_empty() {
        "(no retained output)"
    } else {
        &result.text
    };
    bound_body_with_suffix(
        output,
        &format!(
            "\n[lines: {}-{} of {}]",
            result.line_begin, result.line_end, result.total_lines
        ),
        result.truncated,
        max_bytes,
    )
}

/// `renderList`: one line per owner-visible session, or the empty marker.
pub fn render_list(sessions: &[SessionSnapshot], max_bytes: usize) -> String {
    if sessions.is_empty() {
        return "(no terminal sessions)".into();
    }
    let text = sessions
        .iter()
        .map(|session| {
            let name = session
                .name
                .as_ref()
                .map_or(String::new(), |name| format!(" ({name})"));
            let pid = session
                .pid
                .map_or(String::new(), |pid| format!(" pid={pid}"));
            format!(
                "{}{name} [{}] {}{pid}",
                session.session_id,
                session.r#type,
                status_text(&session.status)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    bound_body_with_suffix(&text, "", false, max_bytes)
}
