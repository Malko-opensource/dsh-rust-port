//! Minimal RFC 6455 framing over blocking std streams for the hub (the original used `ws`).
//! Server reads require masked client frames and enforce the payload bound
//! (`maxSourceFrameBytes`, the original `maxPayload`); fragmented messages are reassembled.

use base64::Engine;
use std::io::{self, Read, Write};

const GUID: &str = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11";

/// `Sec-WebSocket-Accept` for a client key.
pub fn accept_key(key: &str) -> String {
    let mut sha = sha1_smol::Sha1::new();
    sha.update(key.trim().as_bytes());
    sha.update(GUID.as_bytes());
    base64::engine::general_purpose::STANDARD.encode(sha.digest().bytes())
}

#[derive(Debug, PartialEq, Eq)]
pub enum Message {
    Text(String),
    Binary(Vec<u8>),
    Ping(Vec<u8>),
    Pong,
    /// Peer close: code (absent for an empty payload) and UTF-8 reason.
    Close(Option<u16>, String),
}

#[derive(Debug)]
pub enum ReadError {
    Io(io::Error),
    /// Protocol violation: close with this code.
    Protocol(u16, &'static str),
}

impl From<io::Error> for ReadError {
    fn from(error: io::Error) -> Self {
        ReadError::Io(error)
    }
}

struct Frame {
    fin: bool,
    opcode: u8,
    payload: Vec<u8>,
}

fn read_frame(stream: &mut impl Read, max_payload: u64, require_mask: bool) -> Result<Frame, ReadError> {
    let mut head = [0u8; 2];
    stream.read_exact(&mut head)?;
    let fin = head[0] & 0x80 != 0;
    if head[0] & 0x70 != 0 {
        return Err(ReadError::Protocol(1002, "reserved bits set"));
    }
    let opcode = head[0] & 0x0f;
    let masked = head[1] & 0x80 != 0;
    if require_mask && !masked {
        return Err(ReadError::Protocol(1002, "client frames must be masked"));
    }
    let mut len = u64::from(head[1] & 0x7f);
    if len == 126 {
        let mut ext = [0u8; 2];
        stream.read_exact(&mut ext)?;
        len = u64::from(u16::from_be_bytes(ext));
    } else if len == 127 {
        let mut ext = [0u8; 8];
        stream.read_exact(&mut ext)?;
        len = u64::from_be_bytes(ext);
    }
    if opcode >= 8 && (len > 125 || !fin) {
        return Err(ReadError::Protocol(1002, "invalid control frame"));
    }
    if len > max_payload {
        return Err(ReadError::Protocol(1009, "message too big"));
    }
    let mut mask = [0u8; 4];
    if masked {
        stream.read_exact(&mut mask)?;
    }
    let mut payload = vec![0u8; len as usize];
    stream.read_exact(&mut payload)?;
    if masked {
        for (i, byte) in payload.iter_mut().enumerate() {
            *byte ^= mask[i % 4];
        }
    }
    Ok(Frame { fin, opcode, payload })
}

/// `ws`'s `isValidStatusCode`: codes a peer may send in a close frame.
pub fn valid_close_code(code: u16) -> bool {
    (1000..=1014).contains(&code) && !matches!(code, 1004..=1006) || (3000..=4999).contains(&code)
}

/// Stateful message reader: a partial fragmented message survives control frames
/// (Ping/Pong) that arrive between its fragments, as RFC 6455 section 5.4 allows.
pub struct MessageReader {
    max_payload: u64,
    require_mask: bool,
    data: Vec<u8>,
    opcode: Option<u8>,
}

impl MessageReader {
    pub fn new(max_payload: u64, require_mask: bool) -> Self {
        Self { max_payload, require_mask, data: Vec::new(), opcode: None }
    }

    /// Read the next message or control frame.
    pub fn next(&mut self, stream: &mut impl Read) -> Result<Message, ReadError> {
        loop {
            let frame = read_frame(stream, self.max_payload, self.require_mask)?;
            match frame.opcode {
                0x8 => return close_message(&frame.payload),
                0x9 => return Ok(Message::Ping(frame.payload)),
                0xA => return Ok(Message::Pong),
                0x0 if self.opcode.is_none() => return Err(ReadError::Protocol(1002, "unexpected continuation")),
                0x1 | 0x2 if self.opcode.is_some() => return Err(ReadError::Protocol(1002, "interleaved message")),
                0x0 | 0x1 | 0x2 => {
                    if self.opcode.is_none() {
                        self.opcode = Some(frame.opcode);
                    }
                    if self.data.len() as u64 + frame.payload.len() as u64 > self.max_payload {
                        return Err(ReadError::Protocol(1009, "message too big"));
                    }
                    self.data.extend_from_slice(&frame.payload);
                    if frame.fin {
                        let data = std::mem::take(&mut self.data);
                        return match self.opcode.take() {
                            Some(0x1) => String::from_utf8(data)
                                .map(Message::Text)
                                .map_err(|_| ReadError::Protocol(1007, "invalid UTF-8")),
                            _ => Ok(Message::Binary(data)),
                        };
                    }
                }
                _ => return Err(ReadError::Protocol(1002, "unknown opcode")),
            }
        }
    }
}

/// A close frame body is empty or a valid code followed by UTF-8 text.
fn close_message(payload: &[u8]) -> Result<Message, ReadError> {
    match payload.len() {
        0 => Ok(Message::Close(None, String::new())),
        1 => Err(ReadError::Protocol(1002, "invalid close frame")),
        _ => {
            let code = u16::from_be_bytes([payload[0], payload[1]]);
            if !valid_close_code(code) {
                return Err(ReadError::Protocol(1002, "invalid close code"));
            }
            match std::str::from_utf8(&payload[2..]) {
                Ok(reason) => Ok(Message::Close(Some(code), reason.into())),
                Err(_) => Err(ReadError::Protocol(1007, "invalid UTF-8")),
            }
        }
    }
}

/// Read one message with a fresh reader (for peers that do not interleave control frames).
pub fn read_message(stream: &mut impl Read, max_payload: u64, require_mask: bool) -> Result<Message, ReadError> {
    MessageReader::new(max_payload, require_mask).next(stream)
}

/// `ws`'s `subprotocol.parse` plus its default selection: the offered list must be
/// comma-separated unique tokens, and without `handleProtocols` the first one is selected.
pub fn select_subprotocol(header: Option<&str>) -> Result<Option<String>, ()> {
    let Some(header) = header else { return Ok(None) };
    let tchar = |c: char| c.is_ascii_alphanumeric() || "!#$%&'*+-.^_`|~".contains(c);
    let mut offered: Vec<&str> = Vec::new();
    for token in header.split(',') {
        let token = token.trim_matches(|c| c == ' ' || c == '\t');
        if token.is_empty() || !token.chars().all(tchar) || offered.contains(&token) {
            return Err(());
        }
        offered.push(token);
    }
    Ok(offered.first().map(|t| t.to_string()))
}

/// Server handshake checks of `ws`'s `handleUpgrade`, plus the `Connection: Upgrade` token.
/// Returns the client key, or the status line and extra headers of the refusal.
pub fn validate_upgrade<'a>(
    method: &str,
    version: &str,
    header: impl Fn(&str) -> Option<&'a str>,
) -> Result<&'a str, (&'static str, &'static str)> {
    if method != "GET" {
        return Err(("405 Method Not Allowed", ""));
    }
    if version != "HTTP/1.1" {
        return Err(("400 Bad Request", ""));
    }
    let upgrade = header("upgrade").is_some_and(|v| v.eq_ignore_ascii_case("websocket"));
    let connection = header("connection")
        .is_some_and(|v| v.split(',').any(|token| token.trim().eq_ignore_ascii_case("upgrade")));
    if !upgrade || !connection {
        return Err(("400 Bad Request", ""));
    }
    let key = header("sec-websocket-key").unwrap_or("");
    let decoded = base64::engine::general_purpose::STANDARD.decode(key.trim()).ok();
    if key.trim().len() != 24 || decoded.map(|d| d.len()) != Some(16) {
        return Err(("400 Bad Request", ""));
    }
    if !matches!(header("sec-websocket-version").map(str::trim), Some("13" | "8")) {
        return Err(("400 Bad Request", "Sec-WebSocket-Version: 13, 8\r\n"));
    }
    Ok(key)
}

fn frame_bytes(opcode: u8, payload: &[u8], mask: Option<[u8; 4]>) -> Vec<u8> {
    let mut out = Vec::with_capacity(payload.len() + 14);
    out.push(0x80 | opcode);
    let mask_bit = if mask.is_some() { 0x80 } else { 0 };
    let len = payload.len();
    if len < 126 {
        out.push(mask_bit | len as u8);
    } else if len <= 0xffff {
        out.push(mask_bit | 126);
        out.extend_from_slice(&(len as u16).to_be_bytes());
    } else {
        out.push(mask_bit | 127);
        out.extend_from_slice(&(len as u64).to_be_bytes());
    }
    match mask {
        None => out.extend_from_slice(payload),
        Some(mask) => {
            out.extend_from_slice(&mask);
            out.extend(payload.iter().enumerate().map(|(i, b)| b ^ mask[i % 4]));
        }
    }
    out
}

/// Server-side (unmasked) text frame.
pub fn write_text(stream: &mut impl Write, text: &str) -> io::Result<()> {
    stream.write_all(&frame_bytes(0x1, text.as_bytes(), None))
}

pub fn write_pong(stream: &mut impl Write, payload: &[u8]) -> io::Result<()> {
    stream.write_all(&frame_bytes(0xA, payload, None))
}

/// Close frame; the reason is cut to the 123 bytes a control frame allows. Without a code the
/// payload is empty (and the reason is not sent).
pub fn write_close(stream: &mut impl Write, code: Option<u16>, reason: &str, masked: bool) -> io::Result<()> {
    let Some(code) = code else {
        return stream.write_all(&frame_bytes(0x8, &[], masked.then(random_mask)));
    };
    let mut payload = code.to_be_bytes().to_vec();
    let mut cut = reason.len().min(123);
    while !reason.is_char_boundary(cut) {
        cut -= 1;
    }
    payload.extend_from_slice(&reason.as_bytes()[..cut]);
    let mask = masked.then(random_mask);
    stream.write_all(&frame_bytes(0x8, &payload, mask))
}

/// Client-side (masked) text frame.
pub fn write_masked_text(stream: &mut impl Write, text: &str) -> io::Result<()> {
    stream.write_all(&frame_bytes(0x1, text.as_bytes(), Some(random_mask())))
}

fn random_mask() -> [u8; 4] {
    let bytes = uuid::Uuid::new_v4().into_bytes();
    [bytes[0], bytes[1], bytes[2], bytes[3]]
}

/// A random 16-byte `Sec-WebSocket-Key`.
pub fn client_key() -> String {
    base64::engine::general_purpose::STANDARD.encode(uuid::Uuid::new_v4().into_bytes())
}
