//! Newline-delimited JSON-RPC 2.0 output on stdout. Stdout belongs exclusively
//! to the protocol; every frame is one compact JSON object followed by `\n`.
use serde_json::{json, Value};
use std::io::Write;
use std::sync::{Arc, Mutex};

#[derive(Clone)]
pub(crate) struct Output(Arc<Mutex<std::io::Stdout>>);

impl Output {
    pub fn stdout() -> Self {
        Self(Arc::new(Mutex::new(std::io::stdout())))
    }
    fn write(&self, frame: &Value) {
        let mut line = frame.to_string();
        line.push('\n');
        let mut out = self.0.lock().unwrap_or_else(|e| e.into_inner());
        // A closed stdout ends the protocol; the reader loop observes EOF.
        let _ = out.write_all(line.as_bytes()).and_then(|()| out.flush());
    }
    pub fn notify(&self, method: &str, params: Value) {
        self.write(&json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }
    pub fn result(&self, id: &Value, result: Value) {
        self.write(&json!({"jsonrpc": "2.0", "id": id, "result": result}));
    }
    pub fn error(&self, id: &Value, code: i64, message: &str) {
        self.write(
            &json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}}),
        );
    }
}
