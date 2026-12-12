//! Windows terminals over ConPTY, after node-pty 1.2.0-beta.15 `src/win/conpty.cc` (`startProcess`, `connect`,
//! `resize`, `kill`) and `lib/windowsPtyAgent.js` (`argsToCommandLine`). Type-checked on the Mac only; never run.
//!
//! Known differences:
//! - The original loads the bundled OpenConsole `conpty.dll` (`useConptyDll: true`); this uses kernel32's
//!   `CreatePseudoConsole` / `ResizePseudoConsole` / `ClosePseudoConsole`.
//! - Anonymous pipes instead of named pipes. Output is polled with `PeekNamedPipe` (1 to 16 ms back-off) and input
//!   is a direct `WriteFile`; no thread is started.
//! - There are no process groups: the foreground group is the shell, SIGINT is a `\x03` write (as the original),
//!   SIGTSTP and SIGHUP are refused, and SIGTERM / SIGKILL terminate the shell process.
use super::{
    ActivityState, TerminalActivity, TerminalError, TerminalForeground, TerminalHandle, TerminalOutcome,
    TerminalSignal, TerminalSpawnSpec,
};
use crate::plugin_host::BoxFuture;
use std::sync::{Arc, Mutex, Weak};
use tokio::sync::{mpsc, watch};
use tokio::time::{sleep, Duration};
use windows_sys::Win32::Foundation::{CloseHandle, GetLastError, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::Storage::FileSystem::{ReadFile, WriteFile};
use windows_sys::Win32::System::Console::{
    ClosePseudoConsole, CreatePseudoConsole, ResizePseudoConsole, COORD, HPCON,
};
use windows_sys::Win32::System::Pipes::{CreatePipe, PeekNamedPipe};
use windows_sys::Win32::System::Threading::{
    CreateProcessW, DeleteProcThreadAttributeList, GetExitCodeProcess, InitializeProcThreadAttributeList,
    TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject, CREATE_UNICODE_ENVIRONMENT,
    EXTENDED_STARTUPINFO_PRESENT, LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION,
    PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE, STARTF_USESTDHANDLES, STARTUPINFOEXW,
};

/// `argsToCommandLine(file, args)` for an argument array.
pub fn command_line(argv: &[String]) -> String {
    let mut result = String::new();
    for (index, arg) in argv.iter().enumerate() {
        if index > 0 {
            result.push(' ');
        }
        let chars: Vec<char> = arg.chars().collect();
        let first_quote = chars.first() == Some(&'"');
        let last_quote = chars.last() == Some(&'"');
        let lopsided = first_quote != last_quote;
        let no_enclosing = !first_quote && !last_quote;
        // `arg.length > 1` counts UTF-16 units.
        let quote = arg.is_empty()
            || ((arg.contains(' ') || arg.contains('\t'))
                && arg.encode_utf16().count() > 1
                && (lopsided || no_enclosing));
        if quote {
            result.push('"');
        }
        let mut backslashes = 0;
        for ch in chars {
            match ch {
                '\\' => backslashes += 1,
                '"' => {
                    result.push_str(&"\\".repeat(backslashes * 2 + 1));
                    result.push('"');
                    backslashes = 0;
                }
                other => {
                    result.push_str(&"\\".repeat(backslashes));
                    backslashes = 0;
                    result.push(other);
                }
            }
        }
        if quote {
            result.push_str(&"\\".repeat(backslashes * 2));
            result.push('"');
        } else {
            result.push_str(&"\\".repeat(backslashes));
        }
    }
    result
}

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// A double-NUL-terminated `KEY=VALUE` block (`CREATE_UNICODE_ENVIRONMENT`).
fn environment_block(env: &[(String, String)]) -> Vec<u16> {
    let mut block = Vec::new();
    for (key, value) in env {
        block.extend(format!("{key}={value}").encode_utf16());
        block.push(0);
    }
    block.push(0);
    block
}

fn last_error(what: &str) -> TerminalError {
    let code = unsafe { GetLastError() };
    TerminalError::error(format!("{what}: {}", std::io::Error::from_raw_os_error(code as i32)))
}

struct Handles {
    console: HPCON,
    input: HANDLE,
    output: HANDLE,
    process: HANDLE,
}

unsafe impl Send for Handles {}
unsafe impl Sync for Handles {}

pub(super) struct WindowsTerminal {
    me: Weak<WindowsTerminal>,
    pid: i64,
    grace: Duration,
    handles: Mutex<Option<Handles>>,
    outcome: watch::Sender<Option<TerminalOutcome>>,
    output: Mutex<Option<mpsc::Receiver<Vec<u8>>>>,
    cleanup: Mutex<Option<watch::Receiver<Option<Result<(), String>>>>>,
    quiescent: Mutex<bool>,
}

impl Drop for WindowsTerminal {
    fn drop(&mut self) {
        if let Some(handles) = self.handles.get_mut().ok().and_then(Option::take) {
            unsafe {
                ClosePseudoConsole(handles.console);
                CloseHandle(handles.input);
                CloseHandle(handles.output);
                TerminateProcess(handles.process, 1);
                CloseHandle(handles.process);
            }
        }
    }
}

pub(super) fn spawn(spec: TerminalSpawnSpec) -> Result<Arc<WindowsTerminal>, TerminalError> {
    if spec.argv.first().is_none_or(|program| program.is_empty()) {
        return Err(TerminalError::named(
            "SubprocessError",
            "subprocess-local: terminal argv must contain a program",
        ));
    }
    if spec.signal.as_ref().is_some_and(|signal| *signal.borrow()) {
        return Err(TerminalError::named("AbortError", "This operation was aborted"));
    }
    let extras: Vec<(String, Option<String>)> = spec
        .env
        .iter()
        .map(|(key, value)| (key.clone(), Some(value.clone())))
        .collect();
    let mut env = super::child_env(&extras, true);
    env.retain(|(key, _)| !key.eq_ignore_ascii_case("TERM"));
    env.push(("TERM".into(), spec.terminal_type.clone()));
    let mut command = wide(&command_line(&spec.argv));
    let cwd = wide(&spec.cwd);
    let block = environment_block(&env);
    unsafe {
        let (mut input_read, mut input_write, mut output_read, mut output_write): (HANDLE, HANDLE, HANDLE, HANDLE) =
            (std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut(), std::ptr::null_mut());
        if CreatePipe(&mut input_read, &mut input_write, std::ptr::null(), 0) == 0 {
            return Err(last_error("CreatePipe failed"));
        }
        if CreatePipe(&mut output_read, &mut output_write, std::ptr::null(), 0) == 0 {
            let error = last_error("CreatePipe failed");
            CloseHandle(input_read);
            CloseHandle(input_write);
            return Err(error);
        }
        let size = COORD {
            X: spec.cols.min(i16::MAX as u16) as i16,
            Y: spec.rows.min(i16::MAX as u16) as i16,
        };
        let mut console: HPCON = 0;
        let created = CreatePseudoConsole(size, input_read, output_write, 0, &mut console);
        // The pseudoconsole owns its ends now.
        CloseHandle(input_read);
        CloseHandle(output_write);
        if created < 0 {
            CloseHandle(input_write);
            CloseHandle(output_read);
            return Err(TerminalError::error(format!("CreatePseudoConsole failed: HRESULT {created:#x}")));
        }
        let mut startup: STARTUPINFOEXW = std::mem::zeroed();
        startup.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
        startup.StartupInfo.dwFlags |= STARTF_USESTDHANDLES;
        let mut list_size = 0usize;
        InitializeProcThreadAttributeList(std::ptr::null_mut(), 1, 0, &mut list_size);
        let mut list = vec![0u8; list_size];
        startup.lpAttributeList = list.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST;
        let fail = |what: &str| {
            let error = last_error(what);
            ClosePseudoConsole(console);
            CloseHandle(input_write);
            CloseHandle(output_read);
            error
        };
        if InitializeProcThreadAttributeList(startup.lpAttributeList, 1, 0, &mut list_size) == 0 {
            return Err(fail("InitializeProcThreadAttributeList failed"));
        }
        if UpdateProcThreadAttribute(
            startup.lpAttributeList,
            0,
            PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE as usize,
            console as *const std::ffi::c_void,
            std::mem::size_of::<HPCON>(),
            std::ptr::null_mut(),
            std::ptr::null(),
        ) == 0
        {
            DeleteProcThreadAttributeList(startup.lpAttributeList);
            return Err(fail("UpdateProcThreadAttribute failed"));
        }
        let mut process: PROCESS_INFORMATION = std::mem::zeroed();
        let ok = CreateProcessW(
            std::ptr::null(),
            command.as_mut_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            0,
            EXTENDED_STARTUPINFO_PRESENT | CREATE_UNICODE_ENVIRONMENT,
            block.as_ptr() as *const std::ffi::c_void,
            cwd.as_ptr(),
            &startup.StartupInfo,
            &mut process,
        );
        DeleteProcThreadAttributeList(startup.lpAttributeList);
        if ok == 0 {
            return Err(fail("Cannot create process"));
        }
        CloseHandle(process.hThread);
        let (tx, rx) = mpsc::channel(64);
        let terminal = Arc::new_cyclic(|me| WindowsTerminal {
            me: me.clone(),
            pid: process.dwProcessId as i64,
            grace: Duration::from_secs_f64(spec.grace_ms.max(1.0) / 1000.0),
            handles: Mutex::new(Some(Handles {
                console,
                input: input_write,
                output: output_read,
                process: process.hProcess,
            })),
            outcome: watch::channel(None).0,
            output: Mutex::new(Some(rx)),
            cleanup: Mutex::new(None),
            quiescent: Mutex::new(false),
        });
        tokio::spawn(pump(Arc::downgrade(&terminal), tx));
        tokio::spawn(wait_exit(Arc::downgrade(&terminal)));
        Ok(terminal)
    }
}

/// Poll the process handle for the exit (`onProcessExit`).
async fn wait_exit(terminal: Weak<WindowsTerminal>) {
    loop {
        let Some(owner) = terminal.upgrade() else {
            return;
        };
        let code = {
            let handles = owner.handles.lock().unwrap();
            let Some(handles) = handles.as_ref() else {
                return;
            };
            unsafe {
                if WaitForSingleObject(handles.process, 0) == WAIT_OBJECT_0 {
                    let mut code = 0u32;
                    GetExitCodeProcess(handles.process, &mut code);
                    Some(code)
                } else {
                    None
                }
            }
        };
        if let Some(code) = code {
            owner.outcome.send_replace(Some(TerminalOutcome {
                exit_code: Some(code as i64),
                signal: None,
            }));
            return;
        }
        drop(owner);
        sleep(Duration::from_millis(20)).await;
    }
}

/// Read the pseudoconsole output until it closes, or the shell exited and the pipe is drained.
async fn pump(terminal: Weak<WindowsTerminal>, tx: mpsc::Sender<Vec<u8>>) {
    let mut idle_ms = 1u64;
    let mut buffer = vec![0u8; 65536];
    loop {
        let Some(owner) = terminal.upgrade() else {
            break;
        };
        let read = {
            let handles = owner.handles.lock().unwrap();
            let Some(handles) = handles.as_ref() else {
                break;
            };
            unsafe {
                let mut available = 0u32;
                if PeekNamedPipe(
                    handles.output,
                    std::ptr::null_mut(),
                    0,
                    std::ptr::null_mut(),
                    &mut available,
                    std::ptr::null_mut(),
                ) == 0
                {
                    None
                } else if available == 0 {
                    Some(0)
                } else {
                    let mut count = 0u32;
                    let want = (available as usize).min(buffer.len()) as u32;
                    if ReadFile(handles.output, buffer.as_mut_ptr(), want, &mut count, std::ptr::null_mut()) == 0 {
                        None
                    } else {
                        Some(count as usize)
                    }
                }
            }
        };
        let exited = owner.outcome.borrow().is_some();
        drop(owner);
        match read {
            None => break,
            Some(0) if exited => break,
            Some(0) => {
                sleep(Duration::from_millis(idle_ms)).await;
                idle_ms = (idle_ms * 2).min(16);
            }
            Some(count) => {
                idle_ms = 1;
                let _ = tx.send(buffer[..count].to_vec()).await;
            }
        }
    }
}

impl WindowsTerminal {
    fn exited(&self) -> bool {
        self.outcome.borrow().is_some()
    }

    fn write_bytes(&self, bytes: &[u8]) -> Result<(), String> {
        let handles = self.handles.lock().unwrap();
        let Some(handles) = handles.as_ref() else {
            return Err("terminal process has exited".into());
        };
        let mut written = 0usize;
        while written < bytes.len() {
            let mut count = 0u32;
            let ok = unsafe {
                WriteFile(
                    handles.input,
                    bytes[written..].as_ptr(),
                    (bytes.len() - written) as u32,
                    &mut count,
                    std::ptr::null_mut(),
                )
            };
            if ok == 0 {
                return Err(std::io::Error::from_raw_os_error(unsafe { GetLastError() } as i32).to_string());
            }
            written += count as usize;
        }
        Ok(())
    }

    fn terminate_process(&self) {
        if let Some(handles) = self.handles.lock().unwrap().as_ref() {
            unsafe {
                TerminateProcess(handles.process, 1);
            }
        }
    }

    async fn close_once(&self) -> Result<(), String> {
        for _ in 0..2 {
            if self.exited() {
                break;
            }
            self.terminate_process();
            let mut outcome = self.outcome.subscribe();
            let _ = tokio::time::timeout(self.grace, outcome.wait_for(Option::is_some)).await;
        }
        if !self.exited() {
            return Err(format!("terminal cleanup failed; surviving pid: {}", self.pid));
        }
        // `kill`: close the pseudoconsole, then the pipe handles.
        if let Some(handles) = self.handles.lock().unwrap().as_ref() {
            unsafe {
                ClosePseudoConsole(handles.console);
            }
        }
        Ok(())
    }
}

async fn settled(mut cleanup: watch::Receiver<Option<Result<(), String>>>) -> Result<(), String> {
    match cleanup.wait_for(Option::is_some).await {
        Ok(value) => value.clone().unwrap(),
        Err(_) => Err("terminal cleanup was dropped".into()),
    }
}

impl TerminalHandle for WindowsTerminal {
    fn pid(&self) -> i64 {
        self.pid
    }

    fn take_output(&self) -> Option<mpsc::Receiver<Vec<u8>>> {
        self.output.lock().unwrap().take()
    }

    fn done(&self) -> BoxFuture<'static, Result<TerminalOutcome, String>> {
        let mut outcome = self.outcome.subscribe();
        Box::pin(async move {
            match outcome.wait_for(Option::is_some).await {
                Ok(value) => Ok(value.clone().unwrap()),
                Err(_) => Err("terminal process handle was dropped".into()),
            }
        })
    }

    fn write(&self, data: String) -> BoxFuture<'static, Result<(), String>> {
        let result = if self.exited() {
            Err("terminal process has exited".to_string())
        } else {
            self.write_bytes(data.as_bytes())
        };
        Box::pin(async move { result })
    }

    fn resize(&self, cols: u16, rows: u16) -> BoxFuture<'static, Result<(), String>> {
        let result = if self.exited() {
            Err("terminal process has exited".to_string())
        } else {
            match self.handles.lock().unwrap().as_ref() {
                Some(handles) => {
                    let size = COORD {
                        X: cols.min(i16::MAX as u16) as i16,
                        Y: rows.min(i16::MAX as u16) as i16,
                    };
                    let hr = unsafe { ResizePseudoConsole(handles.console, size) };
                    if hr < 0 {
                        Err(format!("ResizePseudoConsole failed: HRESULT {hr:#x}"))
                    } else {
                        Ok(())
                    }
                }
                None => Err("terminal process has exited".to_string()),
            }
        };
        Box::pin(async move { result })
    }

    fn inspect_foreground(&self) -> BoxFuture<'static, Result<Option<TerminalForeground>, String>> {
        let foreground = (!self.exited()).then_some(TerminalForeground {
            process_group_id: self.pid,
            input_waiting: false,
        });
        Box::pin(async move { Ok(foreground) })
    }

    fn inspect_activity(&self) -> BoxFuture<'static, Result<TerminalActivity, String>> {
        let state = if *self.quiescent.lock().unwrap() {
            ActivityState::Idle
        } else {
            ActivityState::Unknown
        };
        Box::pin(async move { Ok(TerminalActivity { state, revision: 1.0 }) })
    }

    fn signal_foreground(&self, signal: TerminalSignal) -> BoxFuture<'static, Result<i64, String>> {
        let pid = self.pid;
        let result = match signal {
            TerminalSignal::Kill => {
                Err("refusing to SIGKILL the terminal shell; terminate the terminal session instead".to_string())
            }
            TerminalSignal::Int => self.write_bytes(b"\x03").map(|()| pid),
            TerminalSignal::Tstp | TerminalSignal::Hup => Err(format!(
                "signal {} is unsupported on Windows; only SIGINT, SIGTERM, and SIGKILL are available",
                signal.name()
            )),
            TerminalSignal::Term => {
                self.terminate_process();
                Ok(pid)
            }
        };
        Box::pin(async move { result })
    }

    fn terminate(&self) -> BoxFuture<'static, Result<(), String>> {
        let mut cleanup = self.cleanup.lock().unwrap();
        if let Some(existing) = cleanup.clone() {
            return Box::pin(settled(existing));
        }
        let (tx, rx) = watch::channel(None);
        *cleanup = Some(rx.clone());
        drop(cleanup);
        let me = self.me.upgrade();
        tokio::spawn(async move {
            let Some(me) = me else {
                tx.send_replace(Some(Err("terminal process handle was dropped".into())));
                return;
            };
            let result = me.close_once().await;
            match &result {
                Ok(()) => *me.quiescent.lock().unwrap() = true,
                Err(_) => *me.cleanup.lock().unwrap() = None,
            }
            tx.send_replace(Some(result));
        });
        Box::pin(settled(rx))
    }
}

fn wincheck_probe() -> u32 { "not a number" }
