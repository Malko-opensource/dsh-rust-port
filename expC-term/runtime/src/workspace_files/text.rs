//! The line protocol counts decoded UTF-8 bytes in the returned page. Raw
//! bytes outside the page are sampled for binary detection by the local host.
use super::*;
use crate::{remote_details::D_workspace_file_not_text, scalar_ops::number_text};
use std::io::Read;

#[derive(Default, Debug, Deserialize)]
pub struct TextRange {
    #[serde(default, deserialize_with = "present")]
    pub offset: Option<f64>,
    #[serde(default, deserialize_with = "present")]
    pub limit: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct TextPage {
    #[serde(flatten)]
    pub stat: WorkspaceStat,
    pub offset: u64,
    pub text: String,
    pub lines: u64,
    pub eof: bool,
}

fn not_text(path: &WireText, message: WireText) -> Failure {
    RemoteFailure {
        message,
        failure: RemoteDetails::workspace_file_not_text(D_workspace_file_not_text {
            f_path: path.clone(),
        }),
    }
    .into()
}

struct Page<'a> {
    path: &'a WireText,
    offset: u64,
    last: f64,
    max_bytes: u64,
    admitted: u64,
    number: u64,
    lines: u64,
    current: String,
    text: String,
}

impl Page<'_> {
    fn admit(&mut self, count: usize) -> Result<()> {
        if count as u64 > self.max_bytes - self.admitted {
            return Err(too_large(
                self.path,
                self.max_bytes,
                contract::page_cap(
                    self.offset,
                    &number_text(self.last),
                    self.path,
                    self.max_bytes,
                ),
            ));
        }
        self.admitted += count as u64;
        Ok(())
    }

    fn complete(&mut self) -> Result<()> {
        if self.lines > 0 {
            self.admit(1)?;
            self.text.push_str(contract::PAGE_JOIN);
        }
        if self.lines == 0 {
            self.text = std::mem::take(&mut self.current);
        } else {
            self.text.push_str(&self.current);
            self.current.clear();
        }
        self.lines += 1;
        Ok(())
    }

    // A page ending in LF reaches EOF only when the next decoded chunk
    // contains no further characters.
    fn consume(&mut self, chunk: &str) -> Result<bool> {
        for piece in chunk.split_inclusive(contract::PAGE_SEPARATOR) {
            if self.number as f64 > self.last {
                return Ok(false);
            }
            let segment = piece.strip_suffix(contract::PAGE_SEPARATOR);
            if self.number >= self.offset {
                let content = segment.unwrap_or(piece);
                self.admit(content.len())?;
                self.current.push_str(content);
                if segment.is_some() {
                    self.complete()?;
                }
            }
            if segment.is_some() {
                self.number += 1;
            }
        }
        Ok(true)
    }

    fn read(&mut self, reader: &mut impl Read, cancelled: &CancelCheck<'_>) -> Result<bool> {
        // Match the local source stream's 64 KiB reads while allowing one
        // incomplete UTF-8 scalar to straddle two adjacent chunks.
        const CHUNK: usize = 64 * 1024;
        let mut buffer = vec![0; CHUNK + 3];
        let mut tail = 0;
        let mut sample_left = contract::BINARY_SAMPLE_BYTES;
        let mut at_start = true;
        loop {
            active(cancelled)?;
            let count = match reader.read(&mut buffer[tail..tail + CHUNK]) {
                Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
                other => other.map_err(internal)?,
            };
            let sample = count.min(sample_left);
            if buffer[tail..tail + sample].contains(&0) {
                return Err(not_text(self.path, contract::page_encoding(self.path)));
            }
            sample_left -= sample;
            let len = tail + count;
            let (valid, remaining) = match std::str::from_utf8(&buffer[..len]) {
                Ok(valid) => (valid, 0),
                Err(e) if count != 0 && e.error_len().is_none() => {
                    let valid = std::str::from_utf8(&buffer[..e.valid_up_to()]).unwrap();
                    (valid, len - valid.len())
                }
                Err(_) => return Err(not_text(self.path, contract::page_encoding(self.path))),
            };
            let decoded = if at_start && !valid.is_empty() {
                at_start = false;
                valid.strip_prefix('\u{feff}').unwrap_or(valid)
            } else {
                valid
            };
            if !self.consume(decoded)? {
                return Ok(false);
            }
            if count == 0 {
                if !self.current.is_empty() {
                    self.complete()?;
                }
                return Ok(true);
            }
            buffer.copy_within(len - remaining..len, 0);
            tail = remaining;
        }
    }
}

impl OfficeWorkspaceFiles {
    pub fn with_max_lines(mut self, max_lines: f64) -> std::result::Result<Self, String> {
        if !max_lines.is_finite() || max_lines.fract() != 0.0 || max_lines < 1.0 {
            return Err("Invalid workspace file line limit".into());
        }
        self.max_lines = max_lines;
        Ok(self)
    }

    pub fn read_text(
        &self,
        scope: &Scope,
        path: &WireText,
        range: &TextRange,
        cancelled: &CancelCheck<'_>,
    ) -> Result<TextPage> {
        let offset = range
            .offset
            .map(|n| integer_at_least(n, 1, "offset"))
            .transpose()?
            .unwrap_or(1);
        let limit = range
            .limit
            .map(|n| integer_at_least(n, 1, "limit"))
            .transpose()?
            .map(|n| n as f64)
            .unwrap_or(self.max_lines);
        if limit > self.max_lines {
            return Err(bad_request(contract::page_limit(&number_text(
                self.max_lines,
            ))));
        }
        let mut file = self.open(scope, path, true, cancelled)?.require(path)?;
        let stat = WorkspaceStat::from(file.stat());
        let mut page = Page {
            path,
            offset,
            last: offset as f64 + limit - 1.0,
            max_bytes: self.max_bytes,
            admitted: 0,
            number: 1,
            lines: 0,
            current: String::new(),
            text: String::new(),
        };
        let eof = page.read(file.reader(), cancelled)?;
        if page.text.contains('\0') {
            return Err(not_text(path, contract::page_nul(path)));
        }
        self.current_root(scope, cancelled)?;
        Ok(TextPage {
            stat,
            offset,
            text: page.text,
            lines: page.lines,
            eof,
        })
    }
}
