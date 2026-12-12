//! JS bindings for `packages/util/workspace-path/src/index.ts`: generated from the signatures in `port.rs` by rust-anything.
//! Regenerate with `rust-anything refresh` after changing them.

use napi_derive::napi;

pub mod js;
pub mod port;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/file_address.rs"]
#[allow(dead_code, clippy::all)]
#[rustfmt::skip]
pub mod file_address;
#[path = "/Volumes/Backup/dsh-rust-port/runtime/src/file_address_contract.rs"]
#[rustfmt::skip]
pub mod file_address_contract;
/// The generated `FileAddress` record \`file_address\` builds, reduced to its fields.
#[allow(non_snake_case, non_camel_case_types)]
pub mod wire_records {
    pub mod port_file_address_4d0ea3dab377 {
        use crate::wire::WireText;
        #[derive(Debug, PartialEq)]
        pub struct N_13_T_FileAddress_V0 {
            pub f_sessionId: WireText,
            pub f_path: WireText,
        }
        #[derive(Debug, PartialEq)]
        pub struct N_13_T_FileAddress_V1 {
            pub f_path: WireText,
        }
        #[derive(Debug, PartialEq)]
        pub enum T_FileAddress {
            V0(N_13_T_FileAddress_V0),
            V1(N_13_T_FileAddress_V1),
        }
        impl T_FileAddress {
            pub fn from_session(f_sessionId: WireText, f_path: WireText) -> Self {
                Self::V0(N_13_T_FileAddress_V0 {
                    f_sessionId,
                    f_path,
                })
            }
            pub fn from_absolute(f_path: WireText) -> Self {
                Self::V1(N_13_T_FileAddress_V1 { f_path })
            }
        }
    }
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

/// `isAbsoluteWorkspacePath`.
#[napi(js_name = "isAbsoluteWorkspacePath")]
pub fn is_absolute_workspace_path(path: String) -> napi::Result<bool> {
    crate::run(move || {
        let path = crate::js::from_json(&path)?;
        let out = port::is_absolute_workspace_path(path)?;
        Ok(out)
    })
}

/// `resolveWorkspacePath`.
#[napi(js_name = "resolveWorkspacePath")]
pub fn resolve_workspace_path(cwd: String, path: String) -> napi::Result<String> {
    crate::run(move || {
        let cwd = crate::js::from_json(&cwd)?;
        let path = crate::js::from_json(&path)?;
        let out = port::resolve_workspace_path(cwd, path)?;
        crate::js::to_json(&out)
    })
}

/// `abbreviateHomePath`.
#[napi(js_name = "abbreviateHomePath")]
pub fn abbreviate_home_path(path: String, home: String) -> napi::Result<String> {
    crate::run(move || {
        let path = crate::js::from_json(&path)?;
        let home = crate::js::from_json(&home)?;
        let out = port::abbreviate_home_path(path, home)?;
        crate::js::to_json(&out)
    })
}

/// `workspaceTitleOf`.
#[napi(js_name = "workspaceTitleOf")]
pub fn workspace_title_of(path: String) -> napi::Result<String> {
    crate::run(move || {
        let path = crate::js::from_json(&path)?;
        let out = port::workspace_title_of(path)?;
        crate::js::to_json(&out)
    })
}

/// `pathPartsOf`.
#[napi(js_name = "pathPartsOf")]
pub fn path_parts_of(path: String) -> napi::Result<String> {
    crate::run(move || {
        let path = crate::js::from_json(&path)?;
        let out = port::path_parts_of(path)?;
        crate::js::to_json(&out)
    })
}

/// `fileAddressFor`.
#[napi(js_name = "fileAddressFor")]
pub fn file_address_for(session_id: String, cwd: String, path: String) -> napi::Result<String> {
    crate::run(move || {
        let session_id = crate::js::from_json(&session_id)?;
        let cwd = crate::js::from_json(&cwd)?;
        let path = crate::js::from_json(&path)?;
        let out = port::file_address_for(session_id, cwd, path)?;
        Ok(out)
    })
}

/// `relativizeToCwd`.
#[napi(js_name = "relativizeToCwd")]
pub fn relativize_to_cwd(text_in: String, cwd: String) -> napi::Result<String> {
    crate::run(move || {
        let text_in = crate::js::from_json(&text_in)?;
        let cwd = crate::js::from_json(&cwd)?;
        let out = port::relativize_to_cwd(text_in, cwd)?;
        crate::js::to_json(&out)
    })
}

/// `fileMediaUrl`.
#[napi(js_name = "fileMediaUrl")]
pub fn file_media_url(
    base: String,
    path: String,
) -> napi::Result<napi::bindgen_prelude::Either<String, ()>> {
    crate::run(move || {
        let base = crate::js::from_json(&base)?;
        let path = crate::js::from_json(&path)?;
        let out = port::file_media_url(base, path)?;
        Ok(out.map_or(
            napi::bindgen_prelude::Either::B(()),
            napi::bindgen_prelude::Either::A,
        ))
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

static S_IS_ABSOLUTE_WORKSPACE_PATH_0: wire::Schema = wire::Schema::Dyn;

/// `isAbsoluteWorkspacePath` over the binary wire.
#[napi(js_name = "isAbsoluteWorkspacePathWire")]
pub fn is_absolute_workspace_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let path: serde_json::Value = wire::read_value(r, &S_IS_ABSOLUTE_WORKSPACE_PATH_0)?;
        let out = &port::is_absolute_workspace_path(path)?;
        w.bool(*out);
        Ok(())
    })
}

static S_RESOLVE_WORKSPACE_PATH_1: wire::Schema = wire::Schema::Dyn;
static S_RESOLVE_WORKSPACE_PATH_OUT: wire::Schema = wire::Schema::Str16;

/// `resolveWorkspacePath` over the binary wire.
#[napi(js_name = "resolveWorkspacePathWire")]
pub fn resolve_workspace_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let cwd: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let path: serde_json::Value = wire::read_value(r, &S_RESOLVE_WORKSPACE_PATH_1)?;
        let out = &port::resolve_workspace_path(cwd, path)?;
        wire::write_value(w, out, &S_RESOLVE_WORKSPACE_PATH_OUT)?;
        Ok(())
    })
}

static S_ABBREVIATE_HOME_PATH_0: wire::Schema = wire::Schema::Dyn;
static S_ABBREVIATE_HOME_PATH_OUT: wire::Schema = wire::Schema::Str16;

/// `abbreviateHomePath` over the binary wire.
#[napi(js_name = "abbreviateHomePathWire")]
pub fn abbreviate_home_path_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let path: serde_json::Value = wire::read_value(r, &S_ABBREVIATE_HOME_PATH_0)?;
        let home: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::abbreviate_home_path(path, home)?;
        wire::write_value(w, out, &S_ABBREVIATE_HOME_PATH_OUT)?;
        Ok(())
    })
}

static S_WORKSPACE_TITLE_OF_0: wire::Schema = wire::Schema::Dyn;
static S_WORKSPACE_TITLE_OF_OUT: wire::Schema = wire::Schema::Str16;

/// `workspaceTitleOf` over the binary wire.
#[napi(js_name = "workspaceTitleOfWire")]
pub fn workspace_title_of_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let path: serde_json::Value = wire::read_value(r, &S_WORKSPACE_TITLE_OF_0)?;
        let out = &port::workspace_title_of(path)?;
        wire::write_value(w, out, &S_WORKSPACE_TITLE_OF_OUT)?;
        Ok(())
    })
}

static S_PATH_PARTS_OF_0: wire::Schema = wire::Schema::Dyn;
static S_PATH_PARTS_OF_OUT: wire::Schema = wire::Schema::Obj(&[
    ("directory", wire::Schema::Str16),
    ("name", wire::Schema::Str16),
]);

/// `pathPartsOf` over the binary wire.
#[napi(js_name = "pathPartsOfWire")]
pub fn path_parts_of_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let path: serde_json::Value = wire::read_value(r, &S_PATH_PARTS_OF_0)?;
        let out = &port::path_parts_of(path)?;
        wire::write_value(w, out, &S_PATH_PARTS_OF_OUT)?;
        Ok(())
    })
}

static S_FILE_ADDRESS_FOR_0: wire::Schema = wire::Schema::Dyn;
static S_FILE_ADDRESS_FOR_2: wire::Schema = wire::Schema::Dyn;

/// `fileAddressFor` over the binary wire.
#[napi(js_name = "fileAddressForWire")]
pub fn file_address_for_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let session_id: serde_json::Value = wire::read_value(r, &S_FILE_ADDRESS_FOR_0)?;
        let cwd: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let path: serde_json::Value = wire::read_value(r, &S_FILE_ADDRESS_FOR_2)?;
        let out = &port::file_address_for(session_id, cwd, path)?;
        w.string16(out);
        Ok(())
    })
}

static S_RELATIVIZE_TO_CWD_0: wire::Schema = wire::Schema::Dyn;
static S_RELATIVIZE_TO_CWD_OUT: wire::Schema = wire::Schema::Str16;

/// `relativizeToCwd` over the binary wire.
#[napi(js_name = "relativizeToCwdWire")]
pub fn relativize_to_cwd_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let text_in: serde_json::Value = wire::read_value(r, &S_RELATIVIZE_TO_CWD_0)?;
        let cwd: Option<serde_json::Value> = wire::read_dyn_opt(r)?;
        let out = &port::relativize_to_cwd(text_in, cwd)?;
        wire::write_value(w, out, &S_RELATIVIZE_TO_CWD_OUT)?;
        Ok(())
    })
}

static S_FILE_MEDIA_URL_0: wire::Schema = wire::Schema::Dyn;
static S_FILE_MEDIA_URL_1: wire::Schema = wire::Schema::Dyn;

/// `fileMediaUrl` over the binary wire.
#[napi(js_name = "fileMediaUrlWire")]
pub fn file_media_url_wire() -> napi::Result<f64> {
    wire_io(|r, w| {
        let base: serde_json::Value = wire::read_value(r, &S_FILE_MEDIA_URL_0)?;
        let path: serde_json::Value = wire::read_value(r, &S_FILE_MEDIA_URL_1)?;
        let out = &port::file_media_url(base, path)?;
        match out {
            Some(x0) => {
                w.tag(1);
                w.string16(x0);
            }
            None => w.tag(0),
        }
        Ok(())
    })
}
