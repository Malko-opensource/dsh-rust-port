//! JS bindings for `packages/util/output-retention/src/index.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
pub mod probe;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/scalar_ops.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
pub mod scalar_ops;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/scalar_pattern.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
pub mod scalar_pattern;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/scalar_functions/port_index_544e5c853a7d.rs"]
#[allow(clippy::all)]
#[rustfmt::skip]
pub mod truncate_generated;
/// The product's `js_text` trims, as `scalar_ops` imports them.
pub mod js_text {
    pub use crate::port::leaf::js_ops::{trim, trim_end, trim_start};
}
pub mod wire;

#[allow(unused_imports)]
use serde_json::Value;

/// mimalloc: faster than the system allocator per call, and batches on all cores do not
/// serialize on it.
#[cfg(feature = "global-allocator")]
#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub mod utf16;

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

/// `describeOmitted`.
#[napi(js_name = "describeOmitted")]
pub fn describe_omitted(omitted: String, unit: String) -> napi::Result<String> {
    crate::run(move || {
        let omitted = crate::js::from_json(&omitted)?;
        let unit = crate::js::from_json(&unit)?;
        let out = port::describe_omitted(omitted, unit)?;
        crate::js::to_json(&out)
    })
}

/// `truncateWithoutSplittingSurrogatePair`.
#[napi(js_name = "truncateWithoutSplittingSurrogatePair")]
pub fn truncate_without_splitting_surrogate_pair(
    text: String,
    max_chars: f64,
) -> napi::Result<String> {
    crate::run(move || {
        let out = port::truncate_without_splitting_surrogate_pair(text, max_chars)?;
        crate::js::to_json(&out)
    })
}

/// Class `TextRetainer`.
#[napi(js_name = "TextRetainer")]
pub struct TextRetainer {
    inner: port::TextRetainer,
}

#[napi]
impl TextRetainer {
    #[napi(constructor)]
    pub fn new(strategy: String) -> napi::Result<Self> {
        crate::run(move || {
            let strategy = crate::js::from_json(&strategy)?;
            let out = port::TextRetainer::new(strategy)?;
            Ok(Self { inner: out })
        })
    }

    #[napi(js_name = "push")]
    pub fn push(&mut self, chunk: String) -> napi::Result<String> {
        let inner = &mut self.inner;
        crate::run(move || {
            let chunk = crate::js::from_json(&chunk)?;
            let out = inner.push(chunk)?;
            crate::js::to_json(&out)
        })
    }

    #[napi(js_name = "finish")]
    pub fn finish(&mut self) -> napi::Result<String> {
        let inner = &mut self.inner;
        crate::run(move || {
            let out = inner.finish()?;
            crate::js::to_json(&out)
        })
    }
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

static S_DESCRIBE_OMITTED_0: wire::Schema = wire::Schema::Dyn;
static S_DESCRIBE_OMITTED_1: wire::Schema = wire::Schema::Dyn;
static S_DESCRIBE_OMITTED_OUT: wire::Schema = wire::Schema::Str16;

/// `describeOmitted` over the binary wire.
#[napi(js_name = "describeOmittedWire")]
pub fn describe_omitted_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let omitted: serde_json::Value = wire::read_value(r, &S_DESCRIBE_OMITTED_0)?;
        let unit: serde_json::Value = wire::read_value(r, &S_DESCRIBE_OMITTED_1)?;
        let out = &port::describe_omitted(omitted, unit)?;
        wire::write_value(w, out, &S_DESCRIBE_OMITTED_OUT)?;
        Ok(())
    })
}

static S_TRUNCATE_WITHOUT_SPLITTING_SURROGATE_PAIR_OUT: wire::Schema = wire::Schema::Str16;

/// `truncateWithoutSplittingSurrogatePair` over the binary wire.
#[napi(js_name = "truncateWithoutSplittingSurrogatePairWire")]
pub fn truncate_without_splitting_surrogate_pair_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text: String = r.string16()?;
        let max_chars: f64 = r.f64()?;
        let out = &port::truncate_without_splitting_surrogate_pair(text, max_chars)?;
        wire::write_value(w, out, &S_TRUNCATE_WITHOUT_SPLITTING_SURROGATE_PAIR_OUT)?;
        Ok(())
    })
}
