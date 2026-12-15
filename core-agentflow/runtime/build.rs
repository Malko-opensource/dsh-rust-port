use std::{
    env, fs,
    path::{Path, PathBuf},
    process::Command,
};
fn checked(command: &mut Command) {
    let status = command.status().expect("start raster codec build tool");
    assert!(status.success(), "raster codec build failed: {command:?}");
}
fn copy_asset(from: &Path, to: &Path) {
    let bytes = fs::read(from).unwrap_or_else(|e| panic!("{}: {e}", from.display()));
    if fs::read(to).ok().as_deref() != Some(bytes.as_slice()) {
        fs::write(to, bytes).unwrap();
    }
}
fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest.parent().unwrap();
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let sources = out.join("raster-src");
    let artifacts = out.join("raster-codec");
    fs::create_dir_all(&artifacts).unwrap();
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap();
    let win = os == "windows";
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap();
    let platform = match os.as_str() {
        "windows" => "win32",
        "macos" => "darwin",
        "linux" if env::var("CARGO_CFG_TARGET_ENV").unwrap_or_default() == "musl" => "linuxmusl",
        "linux" => "linux",
        _ => panic!("unsupported desktop codec target {os}"),
    };
    let cpu = match arch.as_str() {
        "x86_64" => "x64",
        "x86" => "ia32",
        "aarch64" => "arm64",
        v => v,
    };
    let platform = format!("{platform}-{cpu}");
    let modules = root.join("node_modules");
    let img = modules.join("@img");
    let dev = img.join("sharp-libvips-dev");
    let libs = img.join(format!("sharp-libvips-{platform}")).join("lib");
    let generator = root.join("tools/raster-native.mjs");
    for input in [
        &generator,
        &manifest.join("native/raster"),
        &modules.join("sharp/src"),
        &dev,
        &libs,
        &root.join("package-lock.json"),
    ] {
        println!("cargo:rerun-if-changed={}", input.display());
    }
    checked(Command::new("node").arg(&generator).arg(&sources));
    let tool = cc::Build::new()
        .cpp(true)
        .cargo_metadata(false)
        .get_compiler();
    let base = || {
        let mut c = tool.to_command();
        c.current_dir(&sources);
        if win {
            assert!(tool.is_like_msvc(), "the Windows codec uses the MSVC ABI");
            c.args([
                "/nologo",
                "/LD",
                "/EHsc",
                "/std:c++17",
                "/O2",
                "/MD",
                "/D_ALLOW_KEYWORD_MACROS",
                "/D_HAS_EXCEPTIONS=1",
                "/DNOMINMAX",
            ]);
        } else {
            c.args(["-std=c++17", "-fPIC", "-O2", "-shared"]);
        }
        for path in [
            dev.join("include"),
            dev.join("include/glib-2.0"),
            libs.join("glib-2.0/include"),
        ] {
            if win {
                c.arg(format!("/I{}", path.display()));
            } else {
                c.arg("-I").arg(path);
            }
        }
        c
    };
    let codec = if win {
        "atlas_raster.dll"
    } else if os == "macos" {
        "libatlas_raster.dylib"
    } else {
        "libatlas_raster.so"
    };
    let mut cmd = base();
    let mut binaries = vec![codec.to_owned()];
    if win {
        // VImage exposes a C++ ABI. Build its wrapper with the same MSVC CRT as
        // the caller, following the pinned dependency's Windows build recipe.
        let mut cpp = base();
        cpp.args([
            "/D_VIPS_PUBLIC=__declspec(dllexport)",
            "/DG_DISABLE_ASSERT",
            "/DG_DISABLE_CAST_CHECKS",
            "/DG_DISABLE_CHECKS",
        ]);
        for src in ["VConnection", "VError", "VImage", "VInterpolate", "VRegion"] {
            cpp.arg(dev.join("cplusplus").join(format!("{src}.cpp")));
        }
        let implib = sources.join("atlas-vipscpp.lib");
        let shim = "atlas-vipscpp.dll";
        cpp.arg(libs.join("libvips.lib"))
            .arg("/link")
            .arg(format!("/OUT:{}", artifacts.join(shim).display()))
            .arg(format!("/IMPLIB:{}", implib.display()));
        checked(&mut cpp);
        cmd.arg("/D_FILE_OFFSET_BITS=64")
            .args(["bridge.cc", "common.cc", "operations.cc"])
            .arg(implib)
            .arg(libs.join("libvips.lib"))
            .arg("/link")
            .arg(format!("/OUT:{}", artifacts.join(codec).display()));
        copy_asset(
            &libs.join("libvips-42.dll"),
            &artifacts.join("libvips-42.dll"),
        );
        binaries.extend([shim.to_owned(), "libvips-42.dll".into()]);
    } else {
        let vendor = if os == "macos" {
            "libvips-cpp.8.18.7.dylib"
        } else {
            "libvips-cpp.so.8.18.7"
        };
        cmd.args(["bridge.cc", "common.cc", "operations.cc"])
            .arg(libs.join(vendor));
        if os == "macos" {
            cmd.arg("-Wl,-rpath,@loader_path");
        } else {
            cmd.arg("-Wl,-rpath,$ORIGIN");
        }
        cmd.arg("-o").arg(artifacts.join(codec));
        copy_asset(&libs.join(vendor), &artifacts.join(vendor));
        binaries.push(vendor.into());
    }
    checked(&mut cmd);
    // The profile directory: OUT_DIR is `<profile>/build/<pkg>-<hash>/out`
    // (cargo <= 1.99) or `<profile>/build/<pkg>/<hash>/out` (cargo 1.100's
    // build-dir layout). raster/codec.rs looks for the codec there.
    let profile = out
        .ancestors()
        .find(|dir| dir.file_name().is_some_and(|name| name == "build"))
        .and_then(Path::parent)
        .expect("OUT_DIR lies under <profile>/build");
    let delivery = profile.join("raster-codec");
    fs::create_dir_all(&delivery).unwrap();
    for file in binaries {
        copy_asset(&artifacts.join(&file), &delivery.join(file));
    }
    for (name, path) in [
        ("sharp-LICENSE", modules.join("sharp/LICENSE")),
        (
            "vendor-LICENSE",
            img.join(format!("sharp-{platform}")).join("LICENSE"),
        ),
    ] {
        if path.is_file() {
            copy_asset(&path, &delivery.join(name));
        }
    }
}
