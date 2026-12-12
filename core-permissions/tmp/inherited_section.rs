fn os_handle(fd: i32, label: &str) -> AclResult<HANDLE> {
    let handle = quiet_crt(|| unsafe { _get_osfhandle(fd) });
    if handle == 0 || handle == -1 || handle == -2 {
        return Err(AclError::message(format!(
            "uv_get_osfhandle returned an invalid handle for target {label} fd {fd}"
        )));
    }
    Ok(handle as HANDLE)
}
