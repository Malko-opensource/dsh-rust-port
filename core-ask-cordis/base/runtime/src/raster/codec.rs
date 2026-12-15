use libloading::Library;
use std::{
    ffi::{c_char, c_int, c_void, CStr},
    io,
    path::{Path, PathBuf},
    ptr,
    sync::{Mutex, OnceLock},
};

// Layout and allocator ownership are shared with native/raster/bridge.cc.
#[repr(C)]
#[derive(Default)]
struct Raw {
    error: *mut c_char,
    format: *mut c_char,
    depth: *mut c_char,
    space: *mut c_char,
    data: *mut c_void,
    length: usize,
    width: c_int,
    height: c_int,
    orientation: c_int,
    pages: c_int,
    retained: c_int,
    alpha: c_int,
}
type Run = unsafe extern "C" fn(c_int, *const u8, usize, c_int, c_int, c_int, c_int, *mut Raw);
type Release = unsafe extern "C" fn(*mut Raw);

#[derive(Clone, Copy)]
pub(super) enum Resize {
    Inside(i32, i32),
    Width(i32),
    Height(i32),
}
pub(super) struct Codec {
    run: Run,
    release: Release,
    _library: Library,
}
struct Output<'a> {
    raw: Raw,
    api: &'a Codec,
}
impl Drop for Output<'_> {
    fn drop(&mut self) {
        unsafe { (self.api.release)(&mut self.raw) }
    }
}
fn location() -> io::Result<PathBuf> {
    location_for(&std::env::current_exe()?)
}
/// The codec next to `exe`, or, for a test or example binary that cargo runs
/// from below the profile directory, the profile's `raster-codec` (where
/// build.rs delivers it): `<profile>/deps/`, `<profile>/examples/`, or the
/// unit's `<profile>/build/<pkg>/<hash>/out/` (cargo 1.100's build-dir layout).
fn location_for(exe: &Path) -> io::Result<PathBuf> {
    let parent = exe
        .parent()
        .ok_or_else(|| io::Error::other("Missing executable directory"))?;
    let name = libloading::library_filename("atlas_raster");
    let path = parent.join("raster-codec").join(&name);
    if !path.exists() {
        let profile = match parent.file_name().and_then(|p| p.to_str()) {
            Some("examples" | "deps") => parent.parent(),
            Some("out") => parent
                .ancestors()
                .nth(3)
                .filter(|build| build.file_name().is_some_and(|dir| dir == "build"))
                .and_then(Path::parent),
            _ => None,
        };
        if let Some(profile) = profile {
            return Ok(profile.join("raster-codec").join(name));
        }
    }
    Ok(path)
}
pub(super) fn load() -> io::Result<&'static Codec> {
    static CODEC: OnceLock<Codec> = OnceLock::new();
    static LOADING: Mutex<()> = Mutex::new(());
    if let Some(api) = CODEC.get() {
        return Ok(api);
    }
    let _guard = LOADING.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(api) = CODEC.get() {
        return Ok(api);
    }
    let path = location()?;
    unsafe {
        #[cfg(windows)]
        let lib: Library = libloading::os::windows::Library::load_with_flags(&path, 0x100 | 0x800)
            .map_err(io::Error::other)?
            .into();
        #[cfg(not(windows))]
        let lib = Library::new(&path).map_err(io::Error::other)?;
        let run = *lib
            .get::<Run>(b"atlas_raster_run\0")
            .map_err(io::Error::other)?;
        let release = *lib
            .get::<Release>(b"atlas_raster_release\0")
            .map_err(io::Error::other)?;
        Ok(CODEC.get_or_init(|| Codec {
            run,
            release,
            _library: lib,
        }))
    }
}
pub(super) struct Info {
    pub format: String,
    pub depth: String,
    pub space: String,
    pub width: i32,
    pub height: i32,
    pub orientation: i32,
    pub pages: i32,
    pub retained: bool,
    pub alpha: bool,
}
impl Codec {
    fn invoke(
        &self,
        op: i32,
        data: &[u8],
        width: i32,
        height: i32,
        quality: i32,
        effort: i32,
    ) -> io::Result<Output<'_>> {
        let mut output = Output {
            raw: Raw::default(),
            api: self,
        };
        unsafe {
            (self.run)(
                op,
                data.as_ptr(),
                data.len(),
                width,
                height,
                quality,
                effort,
                &mut output.raw,
            );
        }
        if !output.raw.error.is_null() {
            return Err(io::Error::other(
                unsafe { CStr::from_ptr(output.raw.error) }
                    .to_string_lossy()
                    .into_owned(),
            ));
        }
        Ok(output)
    }
    pub fn inspect(&self, data: &[u8]) -> io::Result<Info> {
        let result = self.invoke(0, data, 0, 0, 0, 0)?;
        let raw = &result.raw;
        let string = |p: *const c_char| -> io::Result<String> {
            if p == ptr::null() {
                return Err(io::Error::other("Missing image metadata"));
            }
            Ok(unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned())
        };
        Ok(Info {
            format: string(raw.format)?,
            depth: string(raw.depth)?,
            space: string(raw.space)?,
            width: raw.width,
            height: raw.height,
            orientation: raw.orientation,
            pages: raw.pages,
            retained: raw.retained != 0,
            alpha: raw.alpha != 0,
        })
    }
    pub fn decode(&self, data: &[u8]) -> io::Result<()> {
        self.invoke(1, data, 0, 0, 0, 0).map(drop)
    }
    pub fn encode(
        &self,
        data: &[u8],
        alpha: bool,
        resize: Resize,
        quality: i32,
        effort: i32,
    ) -> io::Result<(Vec<u8>, i32, i32)> {
        let (op, width, height) = match resize {
            Resize::Inside(w, h) => (2, w, h),
            Resize::Width(w) => (4, w, -1),
            Resize::Height(h) => (4, -1, h),
        };
        let result = self.invoke(op + i32::from(alpha), data, width, height, quality, effort)?;
        let raw = &result.raw;
        if raw.length > isize::MAX as usize || raw.length != 0 && raw.data.is_null() {
            return Err(io::Error::other("Invalid encoded buffer"));
        }
        let bytes = if raw.length == 0 {
            Vec::new()
        } else {
            unsafe { std::slice::from_raw_parts(raw.data.cast::<u8>(), raw.length) }.to_vec()
        };
        Ok((bytes, raw.width, raw.height))
    }
}

#[cfg(test)]
mod location_tests {
    use super::location_for;

    #[test]
    fn test_and_example_binaries_find_the_profile_codec_in_both_cargo_layouts() {
        let root = tempfile::tempdir().unwrap();
        let profile = root.path().join("target").join("debug");
        let name = libloading::library_filename("atlas_raster");
        let codec = profile.join("raster-codec").join(&name);
        for exe in [
            profile.join("deps").join("ported_runtime-0123"),
            profile.join("examples").join("probe"),
            profile.join("build").join("ported-runtime").join("0123").join("out").join("ported_runtime-0123"),
        ] {
            assert_eq!(location_for(&exe).unwrap(), codec, "{}", exe.display());
        }
        // An installed binary keeps its own sidecar directory, and an `out`
        // directory that is not a cargo unit is not a profile.
        let installed = root.path().join("app").join("dsh");
        assert_eq!(location_for(&installed).unwrap(), root.path().join("app").join("raster-codec").join(&name));
        let stray = root.path().join("x").join("y").join("out").join("dsh");
        assert_eq!(location_for(&stray).unwrap(), root.path().join("x").join("y").join("out").join("raster-codec").join(&name));
        // A sidecar next to the binary wins over the profile's copy.
        let unit = profile.join("build").join("ported-runtime").join("0123").join("out");
        std::fs::create_dir_all(unit.join("raster-codec")).unwrap();
        std::fs::write(unit.join("raster-codec").join(&name), b"").unwrap();
        assert_eq!(location_for(&unit.join("t")).unwrap(), unit.join("raster-codec").join(&name));
    }
}
