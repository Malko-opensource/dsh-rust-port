//! Bounded webhook body intake (`packages/experimental/webhook-github/src/body.ts`).

/// An HTTP failure the route answers with its status and message (`WebhookHttpError`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WebhookHttpError {
    /// 400, 401, 405, 413, 415, or 503.
    pub status: u16,
    pub message: String,
}

impl WebhookHttpError {
    pub fn new(status: u16, message: &str) -> Self {
        Self {
            status,
            message: message.to_string(),
        }
    }
}

/// One request body as a list of received chunks: a test and host stand-in for the connection, read through
/// [`ReceivedBody::into_reader`] like any other stream.
#[derive(Clone, Debug, Default)]
pub struct ReceivedBody {
    /// The `content-length` header, when the request carried one.
    pub content_length: Option<String>,
    pub chunks: Vec<Vec<u8>>,
    /// The stream failed after `chunks`.
    pub errored: bool,
    /// `request.complete`.
    pub complete: bool,
}

/// What the reader asks of the connection: drain the rest (`request.resume()`).
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Drain(pub bool);

fn content_length_value(value: Option<&str>) -> Result<Option<f64>, WebhookHttpError> {
    let Some(value) = value else { return Ok(None) };
    let b = value.as_bytes();
    let valid = value == "0"
        || (!b.is_empty() && (b'1'..=b'9').contains(&b[0]) && b.iter().all(u8::is_ascii_digit));
    if !valid {
        return Err(WebhookHttpError::new(400, "invalid Content-Length"));
    }
    let length: f64 = value.parse().unwrap_or(f64::INFINITY);
    if !(length.is_finite() && length <= 9_007_199_254_740_991.0) {
        return Err(WebhookHttpError::new(413, "request body is too large"));
    }
    Ok(Some(length))
}

/// Streaming intake of one body (`readBoundedUtf8Body`): the declared `Content-Length` is checked before any
/// byte is read, and the running byte count before each chunk is kept, so no more than `max_body_bytes` is ever
/// held. A refusal carries whether the connection must drain the rest (`request.resume()`).
#[derive(Debug)]
pub struct BodyIntake {
    max_body_bytes: f64,
    size: f64,
    bytes: Vec<u8>,
}

impl BodyIntake {
    /// Check the declared length against the limit before reading.
    pub fn start(
        content_length: Option<&str>,
        max_body_bytes: f64,
    ) -> Result<Self, (WebhookHttpError, Drain)> {
        let declared = content_length_value(content_length).map_err(|e| (e, Drain(false)))?;
        if declared.is_some_and(|d| d > max_body_bytes) {
            return Err((
                WebhookHttpError::new(413, "request body is too large"),
                Drain(true),
            ));
        }
        Ok(Self {
            max_body_bytes,
            size: 0.0,
            bytes: Vec::new(),
        })
    }

    /// Count one received chunk; refuses as soon as the running total exceeds the limit, before keeping it.
    pub fn push(&mut self, chunk: &[u8]) -> Result<(), (WebhookHttpError, Drain)> {
        self.size += chunk.len() as f64;
        if self.size > self.max_body_bytes {
            self.bytes = Vec::new();
            return Err((
                WebhookHttpError::new(413, "request body is too large"),
                Drain(true),
            ));
        }
        self.bytes.extend_from_slice(chunk);
        Ok(())
    }

    /// The end of the stream: `errored` when it failed, `complete` as `request.complete`.
    pub fn finish(self, complete: bool, errored: bool) -> Result<String, WebhookHttpError> {
        if errored || !complete {
            return Err(WebhookHttpError::new(400, "request body was aborted"));
        }
        // TextDecoder fatal: invalid UTF-8 fails; a leading BOM is removed.
        match String::from_utf8(self.bytes) {
            Ok(text) => Ok(match text.strip_prefix('\u{feff}') {
                Some(rest) => rest.to_string(),
                None => text,
            }),
            Err(_) => Err(WebhookHttpError::new(
                400,
                "request body is not valid UTF-8",
            )),
        }
    }
}

/// Reads a [`ReceivedBody`] chunk by chunk: end of stream when it completed, an error when it failed or stopped
/// early (both are `request body was aborted`).
/// It owns the body (`B = ReceivedBody`, for a `'static` request) or borrows it.
#[derive(Debug)]
pub struct ReceivedBodyReader<B: std::borrow::Borrow<ReceivedBody> = ReceivedBody> {
    body: B,
    chunk: usize,
    offset: usize,
}

impl ReceivedBody {
    pub fn into_reader(self) -> ReceivedBodyReader {
        ReceivedBodyReader {
            body: self,
            chunk: 0,
            offset: 0,
        }
    }

    /// A reader over the body without copying it.
    pub fn reader(&self) -> ReceivedBodyReader<&ReceivedBody> {
        ReceivedBodyReader {
            body: self,
            chunk: 0,
            offset: 0,
        }
    }
}

impl<B: std::borrow::Borrow<ReceivedBody>> std::io::Read for ReceivedBodyReader<B> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let body = self.body.borrow();
        while let Some(chunk) = body.chunks.get(self.chunk) {
            if self.offset < chunk.len() {
                let n = buf.len().min(chunk.len() - self.offset);
                buf[..n].copy_from_slice(&chunk[self.offset..self.offset + n]);
                self.offset += n;
                return Ok(n);
            }
            self.chunk += 1;
            self.offset = 0;
        }
        if body.errored {
            return Err(std::io::Error::other("request stream failed"));
        }
        if !body.complete {
            return Err(std::io::ErrorKind::UnexpectedEof.into());
        }
        Ok(0)
    }
}

/// Bytes the reader asks the connection for at a time; no more than this is held beyond what the intake keeps.
pub const READ_CHUNK_BYTES: usize = 16 * 1024;

/// `readBoundedUtf8Body` at the HTTP reader: the declared length is checked before reading, and the body is read
/// in [`READ_CHUNK_BYTES`] pieces through [`BodyIntake`], which refuses as soon as the total passes the limit, so
/// an oversized or endless chunked body never accumulates.
pub fn read_bounded_body(
    content_length: Option<&str>,
    reader: &mut dyn std::io::Read,
    max_body_bytes: f64,
) -> (Result<String, WebhookHttpError>, Drain) {
    let mut intake = match BodyIntake::start(content_length, max_body_bytes) {
        Ok(intake) => intake,
        Err((error, drain)) => return (Err(error), drain),
    };
    let mut buffer = vec![0u8; READ_CHUNK_BYTES];
    loop {
        match reader.read(&mut buffer) {
            Ok(0) => return (intake.finish(true, false), Drain(false)),
            Ok(n) => {
                if let Err((error, drain)) = intake.push(&buffer[..n]) {
                    return (Err(error), drain);
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(_) => return (intake.finish(false, true), Drain(false)),
        }
    }
}

/// [`read_bounded_body`] over a [`ReceivedBody`] with its own `content-length`.
pub fn read_bounded_utf8_body(
    body: &ReceivedBody,
    max_body_bytes: f64,
) -> (Result<String, WebhookHttpError>, Drain) {
    read_bounded_body(
        body.content_length.as_deref(),
        &mut body.reader(),
        max_body_bytes,
    )
}

/// The `maxBodyBytes` schema (`z.number().step(1).min(1).max(Number.MAX_SAFE_INTEGER).required()`): a positive
/// safe integer, with schemastery's messages.
pub fn validate_max_body_bytes(value: f64) -> Result<(), String> {
    let got = crate::scalar_ops::number_text(value);
    if value > 9_007_199_254_740_991.0 {
        return Err(format!(
            "$.maxBodyBytes expected number <= 9007199254740991 but got {got}"
        ));
    }
    if value < 1.0 {
        return Err(format!("$.maxBodyBytes expected number >= 1 but got {got}"));
    }
    if (value - 1.0) % 1.0 != 0.0 {
        return Err(format!(
            "$.maxBodyBytes expected number multiple of 1 but got {got}"
        ));
    }
    Ok(())
}
