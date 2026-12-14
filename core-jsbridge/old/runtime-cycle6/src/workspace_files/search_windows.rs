//! Current-token search process. Restrict inherited handles to stdio and attach
//! the child to a kill-on-close Job during CreateProcessW.
use super::forward_env;
use crate::js_text;
use std::{
    ffi::{OsStr, OsString},
    fs::File,
    io::{self, PipeReader},
    os::windows::{
        ffi::OsStrExt,
        io::{AsRawHandle, FromRawHandle, OwnedHandle},
    },
    path::Path,
    ptr::{null, null_mut},
};
use windows_sys::Win32::{
    Foundation::*,
    System::{JobObjects::*, Threading::*},
};

fn handle(raw: HANDLE) -> io::Result<OwnedHandle> {
    if raw.is_null() || raw == INVALID_HANDLE_VALUE {
        Err(io::Error::last_os_error())
    } else {
        Ok(unsafe { OwnedHandle::from_raw_handle(raw) })
    }
}
fn checked(value: i32) -> io::Result<()> {
    if value == 0 {
        Err(io::Error::last_os_error())
    } else {
        Ok(())
    }
}
fn inherit(h: &impl AsRawHandle) -> io::Result<OwnedHandle> {
    let current = unsafe { GetCurrentProcess() };
    let mut copy = null_mut();
    checked(unsafe {
        DuplicateHandle(
            current,
            h.as_raw_handle(),
            current,
            &mut copy,
            0,
            1,
            DUPLICATE_SAME_ACCESS,
        )
    })?;
    handle(copy)
}
fn wide(s: &OsStr) -> io::Result<Vec<u16>> {
    let mut out: Vec<_> = s.encode_wide().collect();
    if out.contains(&0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "embedded NUL in ripgrep argument",
        ));
    }
    out.push(0);
    Ok(out)
}

fn quote(s: &OsStr) -> io::Result<Vec<u16>> {
    let mut input = wide(s)?;
    input.pop();
    if !input.is_empty() && !input.iter().any(|c| *c == 34 || js_text::space(c)) {
        return Ok(input);
    }
    let mut result = vec![34];
    let mut slashes = 0;
    for c in input {
        if c == 92 {
            slashes += 1;
            continue;
        }
        let copies = if c == 34 { slashes * 2 + 1 } else { slashes };
        result.extend(std::iter::repeat_n(92, copies));
        result.push(c);
        slashes = 0;
    }
    result.extend(std::iter::repeat_n(92, slashes * 2));
    result.push(34);
    Ok(result)
}
fn environment() -> Vec<u16> {
    let mut vars: Vec<_> = std::env::vars_os()
        .filter(|(k, _)| forward_env(k))
        .collect();
    vars.sort_by_cached_key(|(k, _)| {
        k.to_string_lossy()
            .to_uppercase()
            .encode_utf16()
            .collect::<Vec<_>>()
    });
    let mut block = Vec::new();
    for (k, v) in vars {
        block.extend(k.encode_wide());
        block.push(61);
        block.extend(v.encode_wide());
        block.push(0);
    }
    if block.is_empty() {
        block.push(0);
    }
    block.push(0);
    block
}

struct Attributes(Vec<usize>);
impl Attributes {
    fn new(count: u32) -> io::Result<Self> {
        let mut bytes = 0;
        unsafe { InitializeProcThreadAttributeList(null_mut(), count, 0, &mut bytes) };
        if bytes == 0 {
            return Err(io::Error::last_os_error());
        }
        let mut scratch = vec![0usize; bytes.div_ceil(size_of::<usize>())];
        checked(unsafe {
            InitializeProcThreadAttributeList(scratch.as_mut_ptr().cast(), count, 0, &mut bytes)
        })?;
        Ok(Self(scratch))
    }
    fn add(&mut self, attribute: u32, handles: &[HANDLE]) -> io::Result<()> {
        checked(unsafe {
            UpdateProcThreadAttribute(
                self.0.as_mut_ptr().cast(),
                0,
                attribute as usize,
                handles.as_ptr().cast(),
                size_of_val(handles),
                null_mut(),
                null(),
            )
        })
    }
}
impl Drop for Attributes {
    fn drop(&mut self) {
        unsafe { DeleteProcThreadAttributeList(self.0.as_mut_ptr().cast()) };
    }
}

fn create_job() -> io::Result<OwnedHandle> {
    let job = handle(unsafe { CreateJobObjectW(null(), null()) })?;
    let mut bounds = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    bounds.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
    checked(unsafe {
        SetInformationJobObject(
            job.as_raw_handle(),
            JobObjectExtendedLimitInformation,
            (&raw const bounds).cast(),
            size_of_val(&bounds) as u32,
        )
    })?;
    Ok(job)
}

fn active_processes(job: &OwnedHandle) -> io::Result<u32> {
    let mut accounting = JOBOBJECT_BASIC_ACCOUNTING_INFORMATION::default();
    checked(unsafe {
        QueryInformationJobObject(
            job.as_raw_handle(),
            JobObjectBasicAccountingInformation,
            (&raw mut accounting).cast(),
            size_of_val(&accounting) as u32,
            null_mut(),
        )
    })?;
    Ok(accounting.ActiveProcesses)
}

fn taskkill(pid: u32) {
    use std::{
        os::windows::{ffi::OsStringExt, process::CommandExt},
        path::PathBuf,
        process::{Command, Stdio},
    };
    use windows_sys::Win32::System::SystemInformation::GetSystemDirectoryW;
    let mut chars = vec![0; 32768];
    let length = unsafe { GetSystemDirectoryW(chars.as_mut_ptr(), chars.len() as u32) } as usize;
    if length == 0 || length >= chars.len() {
        return;
    }
    let program = PathBuf::from(OsString::from_wide(&chars[..length])).join("taskkill.exe");
    let _ = Command::new(program)
        .args(["/PID", &pid.to_string(), "/T", "/F"])
        .creation_flags(CREATE_NO_WINDOW)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub struct Target {
    process: OwnedHandle,
    job: Option<OwnedHandle>,
    pid: u32,
    released: bool,
}
impl Target {
    pub fn launch(
        exe: &Path,
        cwd: &Path,
        args: &[OsString],
    ) -> io::Result<(Self, PipeReader, PipeReader)> {
        // An unavailable kill-on-close Job capability selects the ordinary
        // subprocess-local direct-child/taskkill fallback before launch.
        Self::launch_owned(exe, cwd, args, create_job().ok())
    }

    fn launch_owned(
        exe: &Path,
        cwd: &Path,
        args: &[OsString],
        job: Option<OwnedHandle>,
    ) -> io::Result<(Self, PipeReader, PipeReader)> {
        let application = wide(exe.as_os_str())?;
        let cwd = wide(cwd.as_os_str())?;
        let mut line = quote(exe.as_os_str())?;
        for arg in args {
            line.push(32);
            line.extend(quote(arg)?);
        }
        line.push(0);
        let env = environment();
        let (stdout, writer) = io::pipe()?;
        let (stderr, diagnostic) = io::pipe()?;
        let input = inherit(&File::open("NUL")?)?;
        let output = inherit(&writer)?;
        let error = inherit(&diagnostic)?;
        let handles = [
            input.as_raw_handle(),
            output.as_raw_handle(),
            error.as_raw_handle(),
        ];
        let jobs = job.as_ref().map(|j| [j.as_raw_handle()]);
        let mut attrs = Attributes::new(if job.is_some() { 2 } else { 1 })?;
        attrs.add(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &handles)?;
        if let Some(jobs) = &jobs {
            attrs.add(PROC_THREAD_ATTRIBUTE_JOB_LIST, jobs)?;
        }
        let mut start = STARTUPINFOEXW::default();
        start.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
        start.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
        start.StartupInfo.hStdInput = handles[0];
        start.StartupInfo.hStdOutput = handles[1];
        start.StartupInfo.hStdError = handles[2];
        start.lpAttributeList = attrs.0.as_mut_ptr().cast();
        let mut pi = PROCESS_INFORMATION::default();
        checked(unsafe {
            CreateProcessW(
                application.as_ptr(),
                line.as_mut_ptr(),
                null(),
                null(),
                1,
                CREATE_NO_WINDOW | EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
                env.as_ptr().cast(),
                cwd.as_ptr(),
                &start.StartupInfo,
                &mut pi,
            )
        })
        .map_err(|error| {
            let (code, detail) =
                super::super::contract::spawn_errno(error.raw_os_error().unwrap_or(-1));
            let message = if detail {
                format!("spawn {} {code}", exe.display())
            } else {
                format!("spawn {code}")
            };
            io::Error::new(error.kind(), message)
        })?;
        let process = handle(pi.hProcess)?;
        drop(handle(pi.hThread)?);
        Ok((
            Self {
                process,
                job,
                pid: pi.dwProcessId,
                released: false,
            },
            stdout,
            stderr,
        ))
    }
    pub fn terminate(&self, _force: bool) -> io::Result<()> {
        if let Some(job) = &self.job {
            return checked(unsafe { TerminateJobObject(job.as_raw_handle(), 1) });
        }
        match unsafe { WaitForSingleObject(self.process.as_raw_handle(), 0) } {
            WAIT_TIMEOUT => {
                taskkill(self.pid);
                Ok(())
            }
            WAIT_OBJECT_0 => Ok(()),
            _ => Err(io::Error::last_os_error()),
        }
    }
    pub fn outcome(&mut self) -> io::Result<Option<(Option<i64>, Option<&'static str>)>> {
        match unsafe { WaitForSingleObject(self.process.as_raw_handle(), 0) } {
            WAIT_TIMEOUT => return Ok(None),
            WAIT_OBJECT_0 => {}
            _ => return Err(io::Error::last_os_error()),
        }
        if let Some(job) = &self.job {
            if active_processes(job)? != 0 {
                return Ok(None);
            }
        }
        let mut code = 0;
        checked(unsafe { GetExitCodeProcess(self.process.as_raw_handle(), &mut code) })?;
        self.released = true;
        Ok(Some((Some(i64::from(code)), None)))
    }
}
impl Drop for Target {
    fn drop(&mut self) {
        if !self.released {
            let termination = self.terminate(true);
            if termination.is_err() {
                drop(self.job.take());
            } // kill-on-close
            unsafe { WaitForSingleObject(self.process.as_raw_handle(), INFINITE) };
            if let Some(job) = &self.job {
                while let Ok(1..) = active_processes(job) {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        io::BufRead,
        time::{Duration, Instant},
    };
    #[test]
    fn quoting_keeps_backslashes_quotes_whitespace_and_empty_arguments() {
        let quoted = |s: &str| String::from_utf16(&quote(OsStr::new(s)).unwrap()).unwrap();
        assert_eq!(quoted(""), "\"\"");
        assert_eq!(quoted("arg"), "arg");
        assert_eq!(quoted("a b\\"), "\"a b\\\\\"");
        assert_eq!(quoted("a\"b"), "\"a\\\"b\"");
    }
    #[test]
    fn unavailable_job_uses_the_held_pid_and_system_taskkill() {
        let dir = tempfile::tempdir().unwrap();
        let shell = std::path::PathBuf::from(std::env::var_os("SystemRoot").unwrap())
            .join("System32/WindowsPowerShell/v1.0/powershell.exe");
        let args = [
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "[Console]::WriteLine('ready'); Start-Sleep 30",
        ]
        .map(OsString::from);
        let (mut process, out, _err) =
            Target::launch_owned(&shell, dir.path(), &args, None).unwrap();
        let mut line = String::new();
        io::BufReader::new(out).read_line(&mut line).unwrap();
        assert_eq!(line.trim(), "ready");
        process.terminate(false).unwrap();
        let until = Instant::now() + Duration::from_secs(10);
        while process.outcome().unwrap().is_none() {
            assert!(Instant::now() < until, "fallback process did not exit");
            std::thread::sleep(Duration::from_millis(10));
        }
    }
}
