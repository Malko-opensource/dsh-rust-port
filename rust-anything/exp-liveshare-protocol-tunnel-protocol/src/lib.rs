//! JS bindings for `packages/experimental/liveshare-protocol/src/tunnel-protocol.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// mimalloc: faster than the system allocator per call, and batches on all cores do not
/// serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_string())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "unknown panic".into())
}

#[allow(dead_code)]
fn run<T>(f: impl FnOnce() -> Result<T, String>) -> napi::Result<T> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)) {
        Ok(result) => result.map_err(napi::Error::from_reason),
        Err(payload) => Err(napi::Error::from_reason(format!(
            "Rust panic: {}",
            panic_message(&*payload)
        ))),
    }
}

/// `viewerRequestFields`.
#[napi(js_name = "viewerRequestFields")]
pub fn viewer_request_fields(body: String) -> napi::Result<String> {
    crate::run(move || {
        let body = crate::js::from_json(&body)?;
        let out = port::viewer_request_fields(body)?;
        crate::js::to_json(&out)
    })
}

/// `parseGatewayFrame`.
#[napi(js_name = "parseGatewayFrame")]
pub fn parse_gateway_frame(text: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::parse_gateway_frame(text)?;
        crate::js::to_json(&out)
    })
}

/// `parseRelayFrame`.
#[napi(js_name = "parseRelayFrame")]
pub fn parse_relay_frame(text: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::parse_relay_frame(text)?;
        crate::js::to_json(&out)
    })
}

/// `unsupportedFrameRefusal`.
#[napi(js_name = "unsupportedFrameRefusal")]
pub fn unsupported_frame_refusal(text: String) -> napi::Result<String> {
    crate::run(move || {
        let out = port::unsupported_frame_refusal(text)?;
        crate::js::to_json(&out)
    })
}

/// `rejectedCommandShareId`.
#[napi(js_name = "rejectedCommandShareId")]
pub fn rejected_command_share_id(value: String) -> napi::Result<String> {
    crate::run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::rejected_command_share_id(value)?;
        crate::js::to_json(&out)
    })
}

/// `parseShareAccessState`.
#[napi(js_name = "parseShareAccessState")]
pub fn parse_share_access_state(value: String) -> napi::Result<String> {
    crate::run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::parse_share_access_state(value)?;
        crate::js::to_json(&out)
    })
}

/// `parseTunnelWorkerCommand`.
#[napi(js_name = "parseTunnelWorkerCommand")]
pub fn parse_tunnel_worker_command(value: String) -> napi::Result<String> {
    crate::run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::parse_tunnel_worker_command(value)?;
        crate::js::to_json(&out)
    })
}

/// `parseTunnelWorkerEvent`.
#[napi(js_name = "parseTunnelWorkerEvent")]
pub fn parse_tunnel_worker_event(value: String) -> napi::Result<String> {
    crate::run(move || {
        let value = crate::js::from_json(&value)?;
        let out = port::parse_tunnel_worker_event(value)?;
        crate::js::to_json(&out)
    })
}

// ---- the binary wire ------------------------------------------------------------------------

type WireBuffers = (
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint8Array,
    napi::bindgen_prelude::Uint32Array,
);

thread_local! {
    static WIRE: std::cell::RefCell<Option<WireBuffers>> = const { std::cell::RefCell::new(None) };
    static PENDING: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
    static SCRATCH: std::cell::RefCell<Vec<u8>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Registers the argument, result and argument-length buffers `index.cjs` uses.
#[napi(js_name = "rustAnythingWireInit")]
pub fn rust_anything_wire_init(
    input: napi::bindgen_prelude::Uint8Array,
    output: napi::bindgen_prelude::Uint8Array,
    mut len: napi::bindgen_prelude::Uint32Array,
) {
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        if let Some((_, _, old)) = w.as_mut() {
            // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
            let old = unsafe { old.as_mut() };
            if let Some(owner) = old.get_mut(1) {
                *owner = 0;
            }
        }
        // SAFETY: the call is synchronous; JS does not touch `wLen` until it returns.
        if let Some(owner) = unsafe { len.as_mut() }.get_mut(1) {
            *owner = 1;
        }
        *w = Some((input, output, len));
    });
}

/// Copies a result that did not fit into the (now larger) result buffer.
#[napi(js_name = "rustAnythingWireFlush")]
pub fn rust_anything_wire_flush() -> f64 {
    let bytes = PENDING.with(|p| std::mem::take(&mut *p.borrow_mut()));
    WIRE.with(|w| {
        let mut w = w.borrow_mut();
        let Some((_, output, _)) = w.as_mut() else {
            return -1.0;
        };
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = bytes.len().min(out.len());
        out[..n].copy_from_slice(&bytes[..n]);
        n as f64
    })
}

/// Reads the argument bytes (`wLen[0]` of them), runs `f`, and writes its result; a negative
/// return is the size of a result that did not fit, kept for `rustAnythingWireFlush`.
fn wire_io(
    f: impl FnOnce(&mut wire::Reader, &mut wire::Writer) -> Result<(), String>,
) -> napi::Result<f64> {
    WIRE.with(|cell| {
        let mut guard = cell.borrow_mut();
        let Some((input, output, len)) = guard.as_mut() else {
            return Err(napi::Error::from_reason(
                "rust-anything: the wire buffers are not registered",
            ));
        };
        let len = (len.first().copied().unwrap_or(0) as usize).min(input.len());
        let mut w = wire::Writer(SCRATCH.with(|s| std::mem::take(&mut *s.borrow_mut())));
        w.0.clear();
        let result = run(|| f(&mut wire::Reader::new(&input[..len]), &mut w));
        let keep = |w: wire::Writer| SCRATCH.with(|s| *s.borrow_mut() = w.0);
        match result {
            // A result of another shape than the TS type: JS runs the call through JSON.
            Err(e) if e.reason.starts_with(wire::MISMATCH) => {
                keep(w);
                return Ok(f64::NAN);
            }
            Err(e) => {
                keep(w);
                let mut m = wire::Writer::default();
                m.string16(&e.reason);
                // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
                let out = unsafe { output.as_mut() };
                if m.0.len() > out.len() {
                    return Err(e);
                }
                out[..m.0.len()].copy_from_slice(&m.0);
                return Ok(f64::INFINITY);
            }
            Ok(()) => {}
        }
        // SAFETY: the call is synchronous; JS does not touch `output` until it returns.
        let out = unsafe { output.as_mut() };
        let n = w.0.len();
        if n > out.len() {
            PENDING.with(|p| *p.borrow_mut() = w.0);
            return Ok(-(n as f64));
        }
        out[..n].copy_from_slice(&w.0);
        keep(w);
        Ok(n as f64)
    })
}

static S_VIEWER_REQUEST_FIELDS_0: wire::Schema = wire::Schema::Dyn;
static S_VIEWER_REQUEST_FIELDS_OUT: wire::Schema = wire::Schema::Obj(&[
    ("op", wire::Schema::Str16),
    ("streamId", wire::Schema::Str16),
]);

/// `viewerRequestFields` over the binary wire.
#[napi(js_name = "viewerRequestFieldsWire")]
pub fn viewer_request_fields_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let body: serde_json::Value = wire::read_value(r, &S_VIEWER_REQUEST_FIELDS_0)?;
        let out = &port::viewer_request_fields(body)?;
        wire::write_value(w, out, &S_VIEWER_REQUEST_FIELDS_OUT)?;
        Ok(())
    })
}

static S_PARSE_GATEWAY_FRAME_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseGatewayFrame` over the binary wire.
#[napi(js_name = "parseGatewayFrameWire")]
pub fn parse_gateway_frame_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::parse_gateway_frame(text)?;
        wire::write_value(w, out, &S_PARSE_GATEWAY_FRAME_OUT)?;
        Ok(())
    })
}

static S_PARSE_RELAY_FRAME_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseRelayFrame` over the binary wire.
#[napi(js_name = "parseRelayFrameWire")]
pub fn parse_relay_frame_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::parse_relay_frame(text)?;
        wire::write_value(w, out, &S_PARSE_RELAY_FRAME_OUT)?;
        Ok(())
    })
}

static S_UNSUPPORTED_FRAME_REFUSAL_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("type", wire::Schema::Str16),
    ("id", wire::Schema::Num),
    ("status", wire::Schema::Num),
    ("body", wire::Schema::Dyn),
]));

/// `unsupportedFrameRefusal` over the binary wire.
#[napi(js_name = "unsupportedFrameRefusalWire")]
pub fn unsupported_frame_refusal_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let out = &port::unsupported_frame_refusal(text)?;
        wire::write_value(w, out, &S_UNSUPPORTED_FRAME_REFUSAL_OUT)?;
        Ok(())
    })
}

static S_REJECTED_COMMAND_SHARE_ID_0: wire::Schema = wire::Schema::Dyn;
static S_REJECTED_COMMAND_SHARE_ID_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Str16);

/// `rejectedCommandShareId` over the binary wire.
#[napi(js_name = "rejectedCommandShareIdWire")]
pub fn rejected_command_share_id_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_REJECTED_COMMAND_SHARE_ID_0)?;
        let out = &port::rejected_command_share_id(value)?;
        wire::write_value(w, out, &S_REJECTED_COMMAND_SHARE_ID_OUT)?;
        Ok(())
    })
}

static S_PARSE_SHARE_ACCESS_STATE_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_SHARE_ACCESS_STATE_OUT: wire::Schema = wire::Schema::OptJs(&wire::Schema::Obj(&[
    ("type", wire::Schema::Str16),
    ("version", wire::Schema::Num),
    ("accessMode", wire::Schema::Str16),
    (
        "allowedSubjectIds",
        wire::Schema::List(&wire::Schema::Str16),
    ),
    ("sessionMode", wire::Schema::Str16),
    ("allowsFork", wire::Schema::OptJs(&wire::Schema::Bool)),
    ("expiresAt", wire::Schema::OptJs(&wire::Schema::Str16)),
]));

/// `parseShareAccessState` over the binary wire.
#[napi(js_name = "parseShareAccessStateWire")]
pub fn parse_share_access_state_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_SHARE_ACCESS_STATE_0)?;
        let out = &port::parse_share_access_state(value)?;
        wire::write_value(w, out, &S_PARSE_SHARE_ACCESS_STATE_OUT)?;
        Ok(())
    })
}

static S_PARSE_TUNNEL_WORKER_COMMAND_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_TUNNEL_WORKER_COMMAND_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseTunnelWorkerCommand` over the binary wire.
#[napi(js_name = "parseTunnelWorkerCommandWire")]
pub fn parse_tunnel_worker_command_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_TUNNEL_WORKER_COMMAND_0)?;
        let out = &port::parse_tunnel_worker_command(value)?;
        wire::write_value(w, out, &S_PARSE_TUNNEL_WORKER_COMMAND_OUT)?;
        Ok(())
    })
}

static S_PARSE_TUNNEL_WORKER_EVENT_0: wire::Schema = wire::Schema::Dyn;
static S_PARSE_TUNNEL_WORKER_EVENT_OUT: wire::Schema = wire::Schema::Dyn;

/// `parseTunnelWorkerEvent` over the binary wire.
#[napi(js_name = "parseTunnelWorkerEventWire")]
pub fn parse_tunnel_worker_event_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let value: serde_json::Value = wire::read_value(r, &S_PARSE_TUNNEL_WORKER_EVENT_0)?;
        let out = &port::parse_tunnel_worker_event(value)?;
        wire::write_value(w, out, &S_PARSE_TUNNEL_WORKER_EVENT_OUT)?;
        Ok(())
    })
}
