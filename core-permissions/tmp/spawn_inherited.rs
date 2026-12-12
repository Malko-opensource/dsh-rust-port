/// Spawn suspended with the caller's stdio, assign a kill-on-close Job, then
/// resume (`spawnInheritedJobProcess`). The child receives launch copies of
/// the stdio (and control) handles; the caller's own handles are never made
/// inheritable.
pub fn spawn_inherited(token: &Handle, command: &str, args: &[String], cwd: &str, control_fd: Option<i32>) -> AclResult<JobChild> {
    use std::os::windows::io::AsRawHandle;
    // Closing the job on any failure below kills whatever it holds.
    let job = Handle(create_kill_on_close_job()?);
    let info = (|| {
        let stdio = [
            std::io::stdin().as_raw_handle() as HANDLE,
            std::io::stdout().as_raw_handle() as HANDLE,
            std::io::stderr().as_raw_handle() as HANDLE,
        ];
        for (handle, label) in stdio.iter().zip(["stdin", "stdout", "stderr"]) {
            if handle.is_null() {
                return fail_last("GetStdHandle", Some(format!("null {label} handle")));
            }
        }
        let control = match control_fd {
            Some(fd) => Some(os_handle(fd, "control")?),
            None => None,
        };
        let mut launch = LaunchHandles::new();
        let child_stdio = [
            launch.add(stdio[0], "stdin")?,
            launch.add(stdio[1], "stdout")?,
            launch.add(stdio[2], "stderr")?,
        ];
        let child_control = match control {
            Some(control) => Some(launch.add(control, "control")?),
            None => None,
        };
        let block = match child_control {
            Some(control) => Some(control_descriptor_block(child_stdio, control)?),
            None => None,
        };
        let mut startup = startup_info(child_stdio[0], child_stdio[1], child_stdio[2]);
        if let Some(block) = &block {
            startup.cbReserved2 = block.len() as u16;
            startup.lpReserved2 = block.as_ptr() as *mut u8;
        }
        create_restricted_process(token, command, args, cwd, abi::CREATE_SUSPENDED, &startup, &launch.0)
    })()?;
    if unsafe { AssignProcessToJobObject(job.0, info.hProcess) } == 0 {
        let code = last_error();
        unsafe { TerminateProcess(info.hProcess, 1) };
        close_best_effort(info.hThread);
        close_best_effort(info.hProcess);
        return Err(AclError::win32("AssignProcessToJobObject", code, Some(format!("pid {}", info.dwProcessId))));
    }
    if unsafe { ResumeThread(info.hThread) } == 0xFFFF_FFFF {
        let code = last_error();
        close_best_effort(info.hThread);
        close_best_effort(info.hProcess);
        return Err(AclError::win32("ResumeThread", code, Some(format!("pid {}", info.dwProcessId))));
    }
    close_best_effort(info.hThread);
    Ok(JobChild {
        pid: info.dwProcessId,
        process: Handle(info.hProcess),
        job,
    })
}
