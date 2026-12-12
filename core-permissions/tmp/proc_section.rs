/// The CRT's invalid-parameter handler type.
type InvalidParameterHandler = Option<unsafe extern "C" fn(*const u16, *const u16, *const u16, u32, usize)>;

extern "C" {
    fn _set_thread_local_invalid_parameter_handler(handler: InvalidParameterHandler) -> InvalidParameterHandler;
}

unsafe extern "C" fn ignore_invalid_parameter(_: *const u16, _: *const u16, _: *const u16, _: u32, _: usize) {}

/// Run one CRT descriptor call with this thread's invalid-parameter handler
/// replaced by a no-op, so a bad descriptor returns its error (-1, EBADF)
/// instead of terminating the process. libuv installs the same no-op
/// handler (`uv__crt_invalid_parameter_handler`) before `_get_osfhandle`
/// and `_close`; here it is scoped to the one call on the one thread and the
/// previous handler is restored.
fn quiet_crt<T>(call: impl FnOnce() -> T) -> T {
    struct Restore(InvalidParameterHandler);
    impl Drop for Restore {
        fn drop(&mut self) {
            unsafe { _set_thread_local_invalid_parameter_handler(self.0) };
        }
    }
    let _restore = Restore(unsafe { _set_thread_local_invalid_parameter_handler(Some(ignore_invalid_parameter)) });
    call()
}

/// Close one C runtime descriptor (`closeSync(fd)`).
pub fn close_descriptor(fd: i32) {
    quiet_crt(|| unsafe { _close(fd) });
}

fn startup_info(stdin: HANDLE, stdout: HANDLE, stderr: HANDLE) -> STARTUPINFOW {
    let mut info: STARTUPINFOW = unsafe { std::mem::zeroed() };
    info.cb = std::mem::size_of::<STARTUPINFOW>() as u32;
    info.dwFlags = (abi::STARTF_USESTDHANDLES | abi::STARTF_USESHOWWINDOW) as _;
    info.wShowWindow = abi::SW_HIDE;
    info.hStdInput = stdin;
    info.hStdOutput = stdout;
    info.hStdError = stderr;
    info
}

/// The handles one launch hands its child: inheritable duplicates made for
/// this launch alone and closed when it ends. The source handles keep their
/// inheritance flag untouched, so no other launch in this process can pick
/// them up, and the launch's handle list names only these copies.
struct LaunchHandles(Vec<HANDLE>);

impl LaunchHandles {
    fn new() -> Self {
        Self(Vec::new())
    }

    fn add(&mut self, source: HANDLE, label: &str) -> AclResult<HANDLE> {
        let process = unsafe { GetCurrentProcess() };
        let mut copy: HANDLE = null_mut();
        if unsafe { DuplicateHandle(process, source, process, &mut copy, 0, 1, DUPLICATE_SAME_ACCESS) } == 0 {
            return fail_last("DuplicateHandle", Some(format!("{label} (inheritable launch copy)")));
        }
        if is_null(copy) {
            return fail_last("DuplicateHandle", Some(format!("null {label} launch copy")));
        }
        self.0.push(copy);
        Ok(copy)
    }
}

impl Drop for LaunchHandles {
    fn drop(&mut self) {
        for handle in self.0.drain(..) {
            close_best_effort(handle);
        }
    }
}

/// A one-entry PROC_THREAD_ATTRIBUTE_HANDLE_LIST: the child inherits
/// exactly `handles`, never any other inheritable handle of this process.
/// Windows keeps a pointer into `handles`, so both live together until the
/// launch returns.
struct HandleList {
    storage: Vec<u64>,
    handles: Vec<HANDLE>,
}

impl HandleList {
    fn new(handles: Vec<HANDLE>) -> AclResult<Self> {
        let mut size = 0usize;
        // Expected to fail with ERROR_INSUFFICIENT_BUFFER.
        unsafe { InitializeProcThreadAttributeList(null_mut(), 1, 0, &mut size) };
        if size == 0 {
            return fail_last("InitializeProcThreadAttributeList", Some("size query".to_owned()));
        }
        let mut storage = vec![0u64; size.div_ceil(8)];
        if unsafe { InitializeProcThreadAttributeList(storage.as_mut_ptr() as _, 1, 0, &mut size) } == 0 {
            return fail_last("InitializeProcThreadAttributeList", None);
        }
        let mut list = Self { storage, handles };
        let pointer = list.pointer();
        if unsafe {
            UpdateProcThreadAttribute(
                pointer,
                0,
                PROC_THREAD_ATTRIBUTE_HANDLE_LIST as usize,
                list.handles.as_ptr() as *const c_void,
                list.handles.len() * std::mem::size_of::<HANDLE>(),
                null_mut(),
                null(),
            )
        } == 0
        {
            return fail_last(
                "UpdateProcThreadAttribute",
                Some(format!("PROC_THREAD_ATTRIBUTE_HANDLE_LIST ({} handles)", list.handles.len())),
            );
        }
        Ok(list)
    }

    fn pointer(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.storage.as_mut_ptr() as LPPROC_THREAD_ATTRIBUTE_LIST
    }
}

impl Drop for HandleList {
    fn drop(&mut self) {
        let pointer = self.pointer();
        unsafe { DeleteProcThreadAttributeList(pointer) };
    }
}

/// Create the restricted child. Inheritance is on, but restricted by the
/// launch's own handle list to exactly `inherit`: concurrent launches in
/// this process cannot leak handles into each other's children.
fn create_restricted_process(
    token: &Handle,
    command: &str,
    args: &[String],
    cwd: &str,
    flags: u32,
    startup: &STARTUPINFOW,
    inherit: &[HANDLE],
) -> AclResult<PROCESS_INFORMATION> {
    let mut command_line = wide(&build_command_line(command, args));
    let wide_cwd = wide(cwd);
    let mut list = HandleList::new(inherit.to_vec())?;
    let mut extended: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    extended.StartupInfo = *startup;
    extended.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
    extended.lpAttributeList = list.pointer();
    let mut info: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    // lpEnvironment stays NULL: the child inherits the runner's environment
    // block, which the runner rewrites (TMP/TEMP) before spawning.
    let created = unsafe {
        CreateProcessAsUserW(
            token.0,
            null(),
            command_line.as_mut_ptr(),
            null(),
            null(),
            1,
            (flags | EXTENDED_STARTUPINFO_PRESENT) as _,
            null(),
            wide_cwd.as_ptr(),
            &extended as *const STARTUPINFOEXW as *const STARTUPINFOW,
            &mut info,
        )
    };
    if created == 0 {
        return fail_last("CreateProcessAsUserW", Some(format!("command: {command}, cwd: {cwd}")));
    }
    drop(list);
    if info.hProcess.is_null() || info.hThread.is_null() {
        if !info.hProcess.is_null() {
            unsafe { TerminateProcess(info.hProcess, 1) };
        }
        close_best_effort(info.hThread);
        close_best_effort(info.hProcess);
        return Err(AclError::message(format!(
            "CreateProcessAsUserW succeeded but returned null process/thread handles (pid {})",
            info.dwProcessId
        )));
    }
    Ok(info)
}

/// A piped restricted child (`SpawnedPipedProcess`).
pub struct PipedChild {
    pub pid: u32,
    pub process: Handle,
    pub stdout_read: Handle,
    pub stderr_read: Handle,
}

/// One anonymous pipe; neither end is inheritable (the child gets a
/// launch copy of its end).
fn create_pipe(owned: &mut Vec<HANDLE>) -> AclResult<(HANDLE, HANDLE)> {
    let mut read: HANDLE = null_mut();
    let mut write: HANDLE = null_mut();
    if unsafe { CreatePipe(&mut read, &mut write, null(), 0) } == 0 {
        return fail_last("CreatePipe", None);
    }
    if read.is_null() || write.is_null() {
        close_best_effort(read);
        close_best_effort(write);
        return fail_last("CreatePipe", Some("null pipe handle".to_owned()));
    }
    owned.push(read);
    owned.push(write);
    Ok((read, write))
}

/// Spawn with anonymous-pipe stdout/stderr and immediate stdin EOF
/// (`spawnPipedProcess`).
pub fn spawn_piped(token: &Handle, command: &str, args: &[String], cwd: &str) -> AclResult<PipedChild> {
    let mut owned: Vec<HANDLE> = Vec::new();
    let result = (|| {
        let stdin = create_pipe(&mut owned)?;
        let stdout = create_pipe(&mut owned)?;
        let stderr = create_pipe(&mut owned)?;
        let mut launch = LaunchHandles::new();
        let child_stdin = launch.add(stdin.0, "stdin read end")?;
        let child_stdout = launch.add(stdout.1, "stdout write end")?;
        let child_stderr = launch.add(stderr.1, "stderr write end")?;
        let startup = startup_info(child_stdin, child_stdout, child_stderr);
        let info = create_restricted_process(token, command, args, cwd, 0, &startup, &launch.0)?;
        drop(launch);
        for handle in [stdin.0, stdin.1, stdout.1, stderr.1] {
            owned.retain(|entry| *entry != handle);
            close_best_effort(handle);
        }
        close_best_effort(info.hThread);
        owned.retain(|entry| *entry != stdout.0 && *entry != stderr.0);
        Ok(PipedChild {
            pid: info.dwProcessId,
            process: Handle(info.hProcess),
            stdout_read: Handle(stdout.0),
            stderr_read: Handle(stderr.0),
        })
    })();
    if result.is_err() {
        for handle in owned {
            close_best_effort(handle);
        }
    }
    result
}

/// Drain one pipe until the writer closes it; the handle is always closed
/// (`drainPipe`, as a blocking read on its own thread).
pub fn drain_pipe(handle: Handle) -> AclResult<Vec<u8>> {
    let mut out = Vec::new();
    let mut chunk = vec![0u8; 64 * 1024];
    let mut chunks = 0usize;
    let result = loop {
        let mut read = 0u32;
        if unsafe { ReadFile(handle.0, chunk.as_mut_ptr(), chunk.len() as u32, &mut read, null_mut()) } == 0 {
            let code = last_error();
            if code == abi::ERROR_BROKEN_PIPE || code == abi::ERROR_NO_DATA {
                break Ok(out);
            }
            break Err(AclError::win32("ReadFile", code, Some(format!("drain failure after {chunks} chunk(s)"))));
        }
        if read == 0 {
            break Ok(out);
        }
        out.extend_from_slice(&chunk[..read as usize]);
        chunks += 1;
    };
    drop(handle);
    result
}

/// Wait for a process and always close its handle (`waitForProcessExit`).
pub fn wait_for_exit(process: Handle) -> AclResult<u32> {
    let result = (|| {
        if unsafe { WaitForSingleObject(process.0, abi::INFINITE) } == abi::WAIT_FAILED {
            return fail_last("WaitForSingleObject", None);
        }
        let mut code = 0u32;
        if unsafe { GetExitCodeProcess(process.0, &mut code) } == 0 {
            return fail_last("GetExitCodeProcess", None);
        }
        Ok(code)
    })();
    drop(process);
    result
}
