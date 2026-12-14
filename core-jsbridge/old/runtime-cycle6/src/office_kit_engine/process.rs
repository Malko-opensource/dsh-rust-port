use super::{contract, error, Budget, Result};
#[cfg(windows)]
use std::fs::File;
use std::{
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::atomic::{AtomicBool, Ordering},
    time::Duration,
};

#[cfg(windows)]
fn pipe() -> io::Result<(File, File)> {
    use std::{
        os::windows::io::{FromRawHandle, OwnedHandle},
        ptr::null_mut,
    };
    use windows_sys::Win32::{
        Foundation::LocalFree,
        Security::{
            Authorization::{
                ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
            },
            SECURITY_ATTRIBUTES,
        },
        System::Pipes::CreatePipe,
    };
    let sddl: Vec<_> = "D:(A;;GRGW;;;WD)\0".encode_utf16().collect();
    let mut descriptor = null_mut();
    // Match the native adapter's pipe DACL for existing restricted tokens. Handles
    // are initially non-inheritable; Command duplicates only the three child ends.
    unsafe {
        if ConvertStringSecurityDescriptorToSecurityDescriptorW(
            sddl.as_ptr(),
            SDDL_REVISION_1,
            &mut descriptor,
            null_mut(),
        ) == 0
        {
            return Err(io::Error::last_os_error());
        }
        let attributes = SECURITY_ATTRIBUTES {
            nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
            lpSecurityDescriptor: descriptor,
            bInheritHandle: 0,
        };
        let mut read = null_mut();
        let mut write = null_mut();
        let ok = CreatePipe(&mut read, &mut write, &attributes, 0);
        let failed = (ok == 0).then(io::Error::last_os_error);
        LocalFree(descriptor);
        if let Some(e) = failed {
            return Err(e);
        }
        Ok((
            OwnedHandle::from_raw_handle(read).into(),
            OwnedHandle::from_raw_handle(write).into(),
        ))
    }
}

#[cfg(windows)]
fn spawn(
    cmd: &mut Command,
) -> io::Result<(
    Child,
    Box<dyn Write + Send>,
    Box<dyn Read + Send>,
    Box<dyn Read + Send>,
)> {
    use std::os::windows::process::CommandExt;
    let (child_in, input) = pipe()?;
    let (output, child_out) = pipe()?;
    let (err, child_err) = pipe()?;
    let p = cmd
        .stdin(Stdio::from(child_in))
        .stdout(Stdio::from(child_out))
        .stderr(Stdio::from(child_err))
        .creation_flags(windows_sys::Win32::System::Threading::CREATE_NO_WINDOW)
        .spawn()?;
    Ok((p, Box::new(input), Box::new(output), Box::new(err)))
}

#[cfg(not(windows))]
fn spawn(
    cmd: &mut Command,
) -> io::Result<(
    Child,
    Box<dyn Write + Send>,
    Box<dyn Read + Send>,
    Box<dyn Read + Send>,
)> {
    let mut p = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdin = p.stdin.take().unwrap();
    let stdout = p.stdout.take().unwrap();
    let stderr = p.stderr.take().unwrap();
    Ok((p, Box::new(stdin), Box::new(stdout), Box::new(stderr)))
}

pub(super) struct Request<'a> {
    pub executable: &'a Path,
    pub directory: &'a Path,
    pub format: &'a str,
    pub source: &'a [u8],
    pub output: &'a Path,
    pub profile: &'a Path,
    pub fonts: &'a [PathBuf],
    pub output_limit: u64,
    pub resolution: u64,
}
fn command(request: &Request<'_>) -> Command {
    let mut cmd = Command::new(request.executable);
    cmd.arg(contract::ARG_PROGRAM_DIRECTORY)
        .arg(request.directory)
        .arg(contract::ARG_INPUT_BYTES)
        .arg(request.source.len().to_string())
        .arg(contract::ARG_INPUT_FORMAT)
        .arg(request.format)
        .arg(contract::ARG_OUTPUT_PATH)
        .arg(request.output)
        .arg(contract::ARG_PROFILE_DIRECTORY)
        .arg(request.profile)
        .arg(contract::ARG_MAX_OUTPUT_BYTES)
        .arg(request.output_limit.to_string())
        .arg(contract::ARG_MAX_IMAGE_RESOLUTION)
        .arg(request.resolution.to_string())
        .args([
            contract::ARG_FORMAT,
            "pdf",
            contract::ARG_RECALCULATE,
            "false",
        ]);
    for font in request.fonts {
        cmd.arg(contract::ARG_FONT_FILE).arg(font);
    }
    cmd.env_clear();
    for key in contract::ENV {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    for key in ["HOME", "USERPROFILE", "TMPDIR", "TMP", "TEMP"] {
        cmd.env(key, request.profile);
    }
    cmd.env("SAL_DISABLE_PRINTERLIST", "1")
        .env("SAL_DISABLE_DEFAULTPRINTER", "1");
    cmd
}

pub(super) fn run_with_paths(
    root: &Path,
    request: &Request<'_>,
    budget: &Budget<'_>,
) -> Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::ffi::OsStrExt;
        if [request.executable, request.directory]
            .iter()
            .any(|p| p.as_os_str().encode_wide().count() >= 260)
        {
            let link = request.profile.join("engine");
            let root = dunce::canonicalize(root).map_err(|_| error("failed"))?;
            let relative = request
                .directory
                .strip_prefix(&root)
                .map_err(|_| error("failed"))?;
            junction::create(&root, &link).map_err(|_| error("failed"))?;
            let result = (|| {
                let short = request.profile.join("dsoffice.exe");
                let mut source = File::open(request.executable).map_err(|_| error("failed"))?;
                let mut file = File::options()
                    .write(true)
                    .create_new(true)
                    .open(&short)
                    .map_err(|_| error("failed"))?;
                io::copy(&mut source, &mut file).map_err(|_| error("failed"))?;
                drop(file);
                run(
                    &Request {
                        executable: &short,
                        directory: &link.join(relative),
                        ..*request
                    },
                    budget,
                )
            })();
            junction::delete(&link).map_err(|_| error("failed"))?;
            return result;
        }
    }
    #[cfg(not(windows))]
    let _ = root;
    run(request, budget)
}

fn read_response(reader: &mut dyn Read) -> io::Result<Vec<u8>> {
    let mut data = Vec::new();
    let mut start = 0;
    let mut units = 0usize;
    let mut buf = [0; 8192];
    loop {
        let n = reader.read(&mut buf)?;
        if n == 0 {
            break;
        }
        data.extend_from_slice(&buf[..n]);
        // Node counts decoded UTF-16 units. Leave incomplete UTF-8 at the
        // chunk boundary for the next read; malformed sequences emit U+FFFD.
        while start < data.len() {
            match std::str::from_utf8(&data[start..]) {
                Ok(s) => {
                    units += s.encode_utf16().count();
                    start = data.len();
                }
                Err(e) => {
                    let valid = e.valid_up_to();
                    units += std::str::from_utf8(&data[start..start + valid])
                        .unwrap()
                        .encode_utf16()
                        .count();
                    start += valid;
                    let Some(invalid) = e.error_len() else {
                        break;
                    };
                    units += 1;
                    start += invalid;
                }
            }
        }
        if units > contract::RESPONSE_LIMIT {
            return Err(io::Error::other("Oversized helper response"));
        }
    }
    if units + usize::from(start < data.len()) > contract::RESPONSE_LIMIT {
        return Err(io::Error::other("Oversized helper response"));
    }
    Ok(data)
}

pub(super) fn run(request: &Request<'_>, budget: &Budget<'_>) -> Result<()> {
    budget.check()?;
    let mut cmd = command(request);
    let (mut child, mut stdin, mut stdout, mut stderr) = spawn(&mut cmd).map_err(|e| {
        if e.kind() == io::ErrorKind::NotFound {
            error("unavailable")
        } else {
            error("failed")
        }
    })?;
    // Release Command's original child-side pipe handles before waiting for EOF.
    drop(cmd);
    let transport_error = AtomicBool::new(false);
    std::thread::scope(|scope| {
        let write = scope.spawn(|| {
            let ok = stdin.write_all(request.source);
            drop(stdin);
            if ok.is_err() {
                transport_error.store(true, Ordering::Release);
            }
            ok
        });
        let read = scope.spawn(|| {
            read_response(&mut stdout)
                .inspect_err(|_| transport_error.store(true, Ordering::Release))
        });
        let drain = scope.spawn(|| {
            io::copy(&mut stderr, &mut io::sink())
                .inspect_err(|_| transport_error.store(true, Ordering::Release))
        });
        let status = loop {
            let active = budget.check().and_then(|_| {
                if transport_error.load(Ordering::Acquire) {
                    Err(error("failed"))
                } else {
                    Ok(())
                }
            });
            if let Err(e) = active {
                let _ = child.kill();
                let _ = child.wait();
                break Err(e);
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => std::thread::sleep(Duration::from_millis(5)),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(error("failed"));
                }
            }
        };
        let status = status?;
        write
            .join()
            .map_err(|_| error("failed"))?
            .map_err(|_| error("failed"))?;
        let stdout = read
            .join()
            .map_err(|_| error("failed"))?
            .map_err(|_| error("failed"))?;
        drain
            .join()
            .map_err(|_| error("failed"))?
            .map_err(|_| error("failed"))?;
        budget.check()?;
        let text = String::from_utf8_lossy(&stdout);
        if text.encode_utf16().count() > contract::RESPONSE_LIMIT {
            return Err(error("failed"));
        }
        let response: serde_json::Value =
            serde_json::from_str(&text).map_err(|_| error("failed"))?;
        if !status.success() || response["ok"] != true {
            let code = response["code"]
                .as_str()
                .filter(|s| contract::HELPER_CODES.contains(s))
                .unwrap_or("failed");
            return Err(error(code));
        }
        Ok(())
    })
}
