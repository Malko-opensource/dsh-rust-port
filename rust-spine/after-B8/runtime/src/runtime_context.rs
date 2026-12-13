//! Durable, model-facing runtime context updates.
use crate::{
    session_history::Fields,
    sqlite_sessions::{SessionEventInput, SessionSurfaceOperation},
    wire::WireText,
};
use serde::{Deserialize, Serialize};

const SOURCE: &str = "runtime-context";
const CLEARED: &str = "<system-reminder>\nCurrent runtime context: none. Earlier runtime-context snapshots no longer apply.\n</system-reminder>";

#[derive(Deserialize, Serialize, PartialEq, Eq)]
pub(crate) struct Section {
    name: WireText,
    text: WireText,
}

impl Section {
    pub(crate) fn new(name: &str, text: &str) -> Self {
        Self {
            name: name.into(),
            text: text.into(),
        }
    }

    pub(crate) fn working_directory(directory: &WireText) -> Result<Self, String> {
        let quoted = quoted_path(directory)?;
        Ok(Self {
            name: "working-directory:current".into(),
            text: format!("Current working directory: {quoted}.")
                .as_str()
                .into(),
        })
    }
}

pub(crate) fn quoted_path(path: &WireText) -> Result<String, String> {
    serde_json::to_string(path).map_err(|error| error.to_string())
}

#[derive(Default)]
pub(crate) struct Projection {
    ever: bool,
    retained: Option<(usize, Option<Vec<Section>>)>,
}

impl Projection {
    pub(crate) fn observe(
        &mut self,
        seq: usize,
        event: &str,
        row: &Fields,
        sources: Option<&[usize]>,
    ) {
        if event == "user/message" {
            if let Some(sections) = sections_in(row) {
                self.ever = true;
                self.retained = Some((seq, sections));
                return;
            }
        }
        if row
            .get("surfaceOp")
            .is_some_and(|raw| raw.get().trim_start().starts_with('{'))
            && self
                .retained
                .as_ref()
                .is_some_and(|(seq, _)| sources.is_some_and(|seqs| seqs.contains(seq)))
        {
            self.retained = None;
        }
    }

    // Loading a Session restores the newest snapshot still on the model surface.
    pub(crate) fn restore(&mut self, rows: impl Iterator<Item = (usize, Fields)>) {
        if self.ever && self.retained.is_none() {
            for (seq, row) in rows {
                if let Some(sections) = sections_in(&row) {
                    self.retained = Some((seq, sections));
                    break;
                }
            }
        }
    }

    pub(crate) fn project(
        &self,
        sections: Vec<Section>,
    ) -> Result<Option<SessionEventInput>, String> {
        if (!self.ever && sections.is_empty())
            || self
                .retained
                .as_ref()
                .and_then(|(_, sections)| sections.as_ref())
                == Some(&sections)
        {
            return Ok(None);
        }
        let text = if sections.is_empty() {
            CLEARED.into()
        } else {
            self.render(&sections)
        };
        user_message(
            text,
            Snapshot {
                kind: SOURCE,
                form: "snapshot",
                sections,
            },
        )
        .map(Some)
    }

    fn render(&self, sections: &[Section]) -> WireText {
        let mut text: Vec<u16> = "<system-reminder>\n".encode_utf16().collect();
        let intro = if self.ever {
            "The following information describes your current session. It replaces earlier versions of this context, including any retained in conversation summaries."
        } else {
            "The following information describes your current session:"
        };
        text.extend(intro.encode_utf16());
        let mut body = Vec::new();
        for (index, section) in sections.iter().enumerate() {
            if index != 0 {
                body.extend([10, 10]);
            }
            body.extend_from_slice(&section.text.0);
        }
        text.extend([10, 10]);
        escape_closing_tags(&body, &mut text);
        text.extend("\n</system-reminder>".encode_utf16());
        WireText(text)
    }
}

#[derive(Serialize)]
struct Snapshot {
    kind: &'static str,
    form: &'static str,
    sections: Vec<Section>,
}

fn sections_in(row: &Fields) -> Option<Option<Vec<Section>>> {
    if crate::session_history::get::<String>(row, "type").as_deref() != Some("user/message") {
        return None;
    }
    #[derive(Deserialize)]
    struct Source {
        kind: String,
        form: Option<String>,
        sections: Option<Vec<Section>>,
    }
    #[derive(Deserialize)]
    struct Data {
        source: Source,
    }
    let Data { source } = serde_json::from_str(row.get("data")?.get()).ok()?;
    (source.kind == SOURCE).then(|| {
        if source.form.as_deref() == Some("snapshot") {
            source.sections
        } else {
            None
        }
    })
}

fn escape_closing_tags(mut body: &[u16], text: &mut Vec<u16>) {
    let closing = b"</system-reminder";
    while let Some(open) = body.iter().position(|&unit| unit == u16::from(b'<')) {
        text.extend_from_slice(&body[..=open]);
        let tag = &body[open..];
        if let Some((stem, trailing)) = tag.split_at_checked(closing.len()) {
            if stem.iter().zip(closing).all(|(&unit, &byte)| {
                u8::try_from(unit).is_ok_and(|value| value.eq_ignore_ascii_case(&byte))
            }) && crate::scalar_ops::trim_start(trailing).first() == Some(&u16::from(b'>'))
            {
                text.push(u16::from(b'\\'));
            }
        }
        body = &body[open + 1..];
    }
    text.extend_from_slice(body);
}

pub(crate) fn recovery_notice(from: &WireText, to: &WireText) -> Result<SessionEventInput, String> {
    #[derive(Serialize)]
    struct Source {
        kind: &'static str,
    }
    let from = quoted_path(from)?;
    let to = quoted_path(to)?;
    user_message(
        format!("The working directory {from} is unavailable. The working directory is now {to}.")
            .as_str()
            .into(),
        Source {
            kind: "working-directory",
        },
    )
}

fn user_message(text: WireText, source: impl Serialize) -> Result<SessionEventInput, String> {
    #[derive(Serialize)]
    struct Block {
        #[serde(rename = "type")]
        kind: &'static str,
        text: WireText,
    }
    #[derive(Serialize)]
    struct Message<S> {
        role: &'static str,
        content: [Block; 1],
        source: S,
        id: String,
    }
    let data = Message {
        role: "user",
        content: [Block { kind: "text", text }],
        source,
        id: uuid::Uuid::new_v4().to_string(),
    };
    let mut input = SessionEventInput::from_payload("user/message".into(), &data)?;
    input.surface_op = Some(SessionSurfaceOperation::Append);
    Ok(input)
}

#[derive(Clone, Copy)]
pub(crate) enum Context<'a> {
    Disabled,
    Empty,
    WorkingDirectory {
        original: Option<&'a WireText>,
        default: &'a WireText,
    },
}

pub(crate) async fn ensure_working_directory(
    session: &crate::sqlite_sessions::BufferedSessionEvents,
    original: Option<&WireText>,
    default: &WireText,
    cancelled: impl Fn() -> bool,
) -> Result<(), String> {
    let original_or_default = original.unwrap_or(default);
    loop {
        let recorded = session.working_directory()?;
        let current = recorded.as_ref().unwrap_or(original_or_default);
        let present = is_directory(current).await?;
        if cancelled() {
            return Err("Working directory validation was cancelled".into());
        }
        if present {
            if recorded.is_none() && original.is_none() {
                if !session.commit_working_directory(None, current, None, &cancelled)? {
                    continue;
                }
            } else if session.working_directory()? != recorded {
                continue;
            }
            return Ok(());
        }
        if current == original_or_default || !is_directory(original_or_default).await? {
            let original = quoted_path(original_or_default)?;
            let current = quoted_path(current)?;
            return Err(format!(
                "working-directory: directory does not exist: {original}; the current working directory {current} is also unavailable"
            ));
        }
        if session.commit_working_directory(
            recorded.as_ref(),
            original_or_default,
            Some(current),
            &cancelled,
        )? {
            return Ok(());
        }
    }
}

async fn is_directory(directory: &WireText) -> Result<bool, String> {
    let path = crate::workspaces::input_path(&directory.0)?;
    match tokio::fs::metadata(path).await {
        Ok(info) => Ok(info.is_dir()),
        Err(error)
            if matches!(
                error.kind(),
                std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
            ) =>
        {
            Ok(false)
        }
        Err(error) => Err(format!("working-directory: {error}")),
    }
}
