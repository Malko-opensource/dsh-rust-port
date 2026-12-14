//! The Windows layer of the ACL backend: restricted tokens
//! (packages/sandbox/sandbox-windows-acl/src/token.ts), DACL grant and revoke
//! under the per-path lock (acl.ts), and restricted-token process creation
//! (spawn.ts over packages/subprocess/win32-process/src/process.ts). Every
//! Win32 call is checked and reported with its API name and exact code; a
//! child is never created unrestricted.
//!
//! The koffi binding table of the original becomes direct `windows-sys`
//! calls; buffers the original allocated through koffi are Rust-owned here,
//! so only SIDs and ACLs that Windows allocates are released with LocalFree.
#![cfg(windows)]
#![allow(clippy::missing_safety_doc)]

use super::abi;
use super::acl_bytes;
use super::command_line::build_command_line;
use super::error::{AclError, AclResult};
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{
    CloseHandle, DuplicateHandle, GetLastError, LocalFree, DUPLICATE_SAME_ACCESS, HANDLE,
    INVALID_HANDLE_VALUE,
};
use windows_sys::Win32::Security::Authorization::{
    ConvertStringSidToSidW, GetNamedSecurityInfoW, SetEntriesInAclW, SetNamedSecurityInfoW,
    EXPLICIT_ACCESS_W, TRUSTEE_W,
};
use windows_sys::Win32::Security::{
    AddMandatoryAce, CopySid, CreateRestrictedToken, CreateWellKnownSid, GetLengthSid,
    GetTokenInformation, InitializeAcl, IsValidSid, SetTokenInformation, ACL,
    SID_AND_ATTRIBUTES,
};
use windows_sys::Win32::Storage::FileSystem::{
    CreateFileW, GetFileType, GetTempPathW, LockFileEx, ReadFile, UnlockFileEx,
};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, SetInformationJobObject,
    JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CreateProcessAsUserW, DeleteProcThreadAttributeList, GetCurrentProcess, GetExitCodeProcess,
    InitializeProcThreadAttributeList, OpenProcess, OpenProcessToken, ResumeThread,
    TerminateProcess, UpdateProcThreadAttribute, WaitForSingleObject,
    EXTENDED_STARTUPINFO_PRESENT, LPPROC_THREAD_ATTRIBUTE_LIST, PROCESS_INFORMATION,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, STARTUPINFOEXW, STARTUPINFOW,
};
use windows_sys::Win32::System::IO::OVERLAPPED;

#[link(name = "kernel32")]
extern "system" {
    fn SetConsoleCtrlHandler(handler: *const c_void, add: i32) -> i32;
}

extern "C" {
    /// The CRT's OS handle of a C runtime descriptor (`uv_get_osfhandle`).
    fn _get_osfhandle(fd: i32) -> isize;
    fn _close(fd: i32) -> i32;
}

fn last_error() -> u32 {
    unsafe { GetLastError() }
}

fn fail_last<T>(api: &str, detail: impl Into<Option<String>>) -> AclResult<T> {
    Err(AclError::win32(api, last_error(), detail))
}

/// A NUL-terminated UTF-16 string.
pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

fn is_null(handle: HANDLE) -> bool {
    handle.is_null()
}

/// Close a handle and report a labelled failure (`closeHandleChecked`).
pub fn close_handle(handle: HANDLE, detail: &str) -> AclResult<()> {
    if unsafe { CloseHandle(handle) } == 0 {
        return fail_last("CloseHandle", Some(detail.to_owned()));
    }
    Ok(())
}

fn close_best_effort(handle: HANDLE) {
    if !is_null(handle) {
        unsafe { CloseHandle(handle) };
    }
}

// ------------------------------------------------------------------- SIDs

/// A SID: either Windows-allocated (`ConvertStringSidToSidW`, released with
/// LocalFree) or a Rust-owned buffer (well-known and copied SIDs).
pub enum Sid {
    Local(*mut c_void),
    Owned(Vec<u8>),
}

unsafe impl Send for Sid {}
unsafe impl Sync for Sid {}

impl Sid {
    pub fn as_ptr(&self) -> *mut c_void {
        match self {
            Self::Local(pointer) => *pointer,
            Self::Owned(bytes) => bytes.as_ptr() as *mut c_void,
        }
    }

    /// The SID's bytes, for the portable ACE comparisons.
    pub fn bytes(&self) -> &[u8] {
        let length = unsafe { GetLengthSid(self.as_ptr()) } as usize;
        unsafe { std::slice::from_raw_parts(self.as_ptr() as *const u8, length) }
    }

    /// Release a Windows-allocated SID; `label` names it in a failure.
    pub fn free(self, label: &str) -> AclResult<()> {
        if let Self::Local(pointer) = self {
            if !unsafe { LocalFree(pointer) }.is_null() {
                return fail_last("LocalFree", Some(label.to_owned()));
            }
        }
        Ok(())
    }
}

/// Parse an SDDL SID string (`ConvertStringSidToSidW`).
pub fn parse_sid(text: &str) -> AclResult<Sid> {
    let mut sid: *mut c_void = null_mut();
    let wide_text = wide(text);
    if unsafe { ConvertStringSidToSidW(wide_text.as_ptr(), &mut sid) } == 0 {
        return fail_last("ConvertStringSidToSidW", Some(text.to_owned()));
    }
    if sid.is_null() {
        return fail_last("ConvertStringSidToSidW", Some(format!("null SID for {text}")));
    }
    Ok(Sid::Local(sid))
}

/// Create one well-known SID and assert its validity (`makeWellKnownSid`).
pub fn make_well_known_sid(kind: i32) -> AclResult<Sid> {
    let mut buffer = vec![0u8; abi::SECURITY_MAX_SID_SIZE as usize];
    let mut size = abi::SECURITY_MAX_SID_SIZE;
    if unsafe { CreateWellKnownSid(kind as _, null_mut(), buffer.as_mut_ptr() as _, &mut size) } == 0 {
        return fail_last("CreateWellKnownSid", Some(format!("type {kind}")));
    }
    if unsafe { IsValidSid(buffer.as_mut_ptr() as _) } == 0 {
        return fail_last("IsValidSid", Some(format!("CreateWellKnownSid type {kind}")));
    }
    Ok(Sid::Owned(buffer))
}

// ------------------------------------------------------------------ token

/// A token, process, job or pipe handle closed on drop unless released.
pub struct Handle(pub HANDLE);
unsafe impl Send for Handle {}
unsafe impl Sync for Handle {}

impl Handle {
    /// Take the raw handle out; the wrapper no longer closes it.
    pub fn release(&mut self) -> HANDLE {
        std::mem::replace(&mut self.0, null_mut())
    }

    /// Close now and report a labelled failure (`closeHandleChecked`); a
    /// released or already closed wrapper is a no-op.
    pub fn close(&mut self, detail: &str) -> AclResult<()> {
        let raw = self.release();
        if is_null(raw) {
            return Ok(());
        }
        close_handle(raw, detail)
    }
}

impl Drop for Handle {
    fn drop(&mut self) {
        close_best_effort(self.release());
    }
}

/// Open the current process token with the rights CreateRestrictedToken
/// needs (`openCurrentProcessToken`).
pub fn open_current_process_token() -> AclResult<Handle> {
    let pid = std::process::id();
    let process = unsafe { OpenProcess(abi::PROCESS_QUERY_INFORMATION, 0, pid) };
    if is_null(process) {
        return fail_last("OpenProcess", Some(format!("pid {pid}")));
    }
    let mut token: HANDLE = null_mut();
    let rights = abi::TOKEN_QUERY | abi::TOKEN_DUPLICATE | abi::TOKEN_ADJUST_DEFAULT | abi::TOKEN_ASSIGN_PRIMARY;
    if unsafe { OpenProcessToken(process, rights, &mut token) } == 0 {
        let code = last_error();
        close_best_effort(process);
        return Err(AclError::win32("OpenProcessToken", code, Some(format!("pid {pid}"))));
    }
    close_handle(process, "OpenProcess process handle")?;
    if is_null(token) {
        return fail_last("OpenProcessToken", Some("null token handle".to_owned()));
    }
    Ok(Handle(token))
}

/// Query a token information class into 8-byte aligned storage. The records
/// carry pointers into this same buffer (TOKEN_DEFAULT_DACL points at the
/// ACL that follows it), so the caller must keep the returned buffer alive
/// for as long as it reads through those pointers.
fn token_information(token: HANDLE, class: i32, label: &str) -> AclResult<Vec<u64>> {
    let mut needed = 0u32;
    // Expected to fail with ERROR_INSUFFICIENT_BUFFER.
    unsafe { GetTokenInformation(token, class as _, null_mut(), 0, &mut needed) };
    if needed == 0 {
        return fail_last("GetTokenInformation", Some(format!("{label} size query")));
    }
    // 8-byte aligned storage: the records carry pointers.
    let mut words = vec![0u64; (needed as usize).div_ceil(8)];
    if unsafe { GetTokenInformation(token, class as _, words.as_mut_ptr() as _, needed, &mut needed) } == 0 {
        return fail_last("GetTokenInformation", Some(label.to_owned()));
    }
    Ok(words)
}

/// Find and copy the token's logon session SID (`findLogonSid`).
pub fn find_logon_sid(token: &Handle) -> AclResult<Sid> {
    let mut needed = 0u32;
    unsafe { GetTokenInformation(token.0, abi::TOKEN_GROUPS_CLASS as _, null_mut(), 0, &mut needed) };
    if needed == 0 {
        return fail_last("GetTokenInformation", Some("TokenGroups size query".to_owned()));
    }
    if needed < 8 {
        return fail_last("GetTokenInformation", Some(format!("implausible TokenGroups size {needed}")));
    }
    let mut words = vec![0u64; (needed as usize).div_ceil(8)];
    if unsafe { GetTokenInformation(token.0, abi::TOKEN_GROUPS_CLASS as _, words.as_mut_ptr() as _, needed, &mut needed) } == 0 {
        return fail_last("GetTokenInformation", Some("TokenGroups".to_owned()));
    }
    let base = words.as_ptr() as *const u8;
    let group_count = unsafe { *(base as *const u32) };
    let groups = unsafe { base.add(8) } as *const SID_AND_ATTRIBUTES;
    for index in 0..group_count as usize {
        let group = unsafe { &*groups.add(index) };
        let is_logon = group.Attributes & abi::SE_GROUP_LOGON_ID == abi::SE_GROUP_LOGON_ID;
        if group.Sid.is_null() || !is_logon {
            continue;
        }
        let length = unsafe { GetLengthSid(group.Sid) };
        if length == 0 {
            return fail_last("GetLengthSid", Some(format!("logon SID group {index}")));
        }
        let mut copy = vec![0u8; length as usize];
        if unsafe { CopySid(length, copy.as_mut_ptr() as _, group.Sid) } == 0 {
            return fail_last("CopySid", Some(format!("logon SID group {index}")));
        }
        return Ok(Sid::Owned(copy));
    }
    Err(AclError::message(format!(
        "CreateRestrictedToken prerequisite failed: no logon SID found among {group_count} token groups"
    )))
}

/// Pack one EXPLICIT_ACCESS_W naming `sid` (`buildExplicitAccess`).
pub fn explicit_access(sid: &Sid, mode: i32, permissions: u32, inheritance: u8) -> EXPLICIT_ACCESS_W {
    let mut entry: EXPLICIT_ACCESS_W = unsafe { std::mem::zeroed() };
    entry.grfAccessPermissions = permissions;
    entry.grfAccessMode = mode as _;
    entry.grfInheritance = inheritance as _;
    let mut trustee: TRUSTEE_W = unsafe { std::mem::zeroed() };
    trustee.MultipleTrusteeOperation = abi::NO_MULTIPLE_TRUSTEE as _;
    trustee.TrusteeForm = abi::TRUSTEE_IS_SID as _;
    trustee.TrusteeType = abi::TRUSTEE_IS_UNKNOWN as _;
    trustee.ptstrName = sid.as_ptr() as _;
    entry.Trustee = trustee;
    entry
}

/// Merge a full-access ACE for a restricting SID into the token's default
/// DACL, so new objects the confined child creates pass the write check
/// (`setTokenDefaultDaclGrant`).
pub fn set_token_default_dacl_grant(token: &Handle, sid: &Sid) -> AclResult<()> {
    // `info` owns the ACL `current` points into; it lives to the end of this
    // function, past SetEntriesInAclW's read of `current`.
    let info = token_information(token.0, abi::TOKEN_DEFAULT_DACL_CLASS, "TokenDefaultDacl")?;
    let current = info[0] as usize as *mut ACL;
    if current.is_null() {
        return Err(AclError::message("setTokenDefaultDaclGrant: the token carries no default DACL to extend"));
    }
    let entries = [explicit_access(sid, abi::GRANT_ACCESS, abi::FILE_ALL_ACCESS, abi::SUB_CONTAINERS_AND_OBJECTS_INHERIT)];
    let mut merged: *mut ACL = null_mut();
    let result = unsafe { SetEntriesInAclW(1, entries.as_ptr(), current, &mut merged) };
    if result != abi::ERROR_SUCCESS {
        return Err(AclError::win32("SetEntriesInAclW", result, Some("default DACL merge".to_owned())));
    }
    if merged.is_null() {
        return Err(AclError::win32("SetEntriesInAclW", result, Some("null merged default DACL".to_owned())));
    }
    let record: [usize; 1] = [merged as usize];
    if unsafe { SetTokenInformation(token.0, abi::TOKEN_DEFAULT_DACL_CLASS as _, record.as_ptr() as _, 8) } == 0 {
        let code = last_error();
        unsafe { LocalFree(merged as _) };
        return Err(AclError::win32("SetTokenInformation", code, Some("TokenDefaultDacl".to_owned())));
    }
    unsafe { LocalFree(merged as _) };
    Ok(())
}

/// Lower the token's integrity level to Low (`restrictTokenIntegrity`).
pub fn restrict_token_integrity(token: &Handle, low_label: &Sid) -> AclResult<()> {
    let length = unsafe { GetLengthSid(low_label.as_ptr()) };
    if length == 0 {
        return fail_last("GetLengthSid", Some("Low integrity label SID".to_owned()));
    }
    // TOKEN_MANDATORY_LABEL { SID_AND_ATTRIBUTES Label } plus room for the SID.
    let mut record = vec![0u64; (16 + length as usize).div_ceil(8)];
    record[0] = low_label.as_ptr() as u64;
    record[1] = abi::SE_GROUP_INTEGRITY as u64;
    if unsafe { SetTokenInformation(token.0, abi::TOKEN_INTEGRITY_LEVEL_CLASS as _, record.as_ptr() as _, 16 + length) } == 0 {
        return fail_last("SetTokenInformation", Some("TokenIntegrityLevel (Low)".to_owned()));
    }
    Ok(())
}

/// Create the write-restricted token with the mode-selected restricting list
/// (`createRestrictedToken`): read-only `[logon, Everyone]`, workspace-write
/// `[logon, Everyone, workspace SID, optional temp SID]`.
pub fn create_restricted_token(
    current: &Handle,
    logon: &Sid,
    write_sids: &[&Sid],
    world: &Sid,
    workspace_write: bool,
) -> AclResult<Handle> {
    let mut sids: Vec<*mut c_void> = vec![logon.as_ptr(), world.as_ptr()];
    if workspace_write {
        if write_sids.is_empty() {
            return Err(AclError::message(
                "createRestrictedToken: workspace-write restricting list requires at least one write SID",
            ));
        }
        sids.extend(write_sids.iter().map(|sid| sid.as_ptr()));
    }
    let restricting: Vec<SID_AND_ATTRIBUTES> = sids
        .iter()
        .map(|sid| SID_AND_ATTRIBUTES { Sid: *sid, Attributes: 0 })
        .collect();
    let mut token: HANDLE = null_mut();
    let created = unsafe {
        CreateRestrictedToken(
            current.0,
            (abi::DISABLE_MAX_PRIVILEGE | abi::WRITE_RESTRICTED) as _,
            0,
            null(),
            0,
            null(),
            restricting.len() as u32,
            restricting.as_ptr(),
            &mut token,
        )
    };
    if created == 0 {
        return fail_last("CreateRestrictedToken", Some(format!("restricting SIDs: {}", restricting.len())));
    }
    if is_null(token) {
        return fail_last("CreateRestrictedToken", Some("null token handle".to_owned()));
    }
    Ok(Handle(token))
}

// -------------------------------------------------------------------- ACL

/// The Windows temporary directory (`getTempPath`).
pub fn temp_path() -> AclResult<String> {
    let mut buffer = vec![0u16; abi::MAX_PATH as usize + 1];
    let length = unsafe { GetTempPathW(buffer.len() as u32, buffer.as_mut_ptr()) };
    if length == 0 {
        return fail_last("GetTempPathW", None);
    }
    if length as usize > buffer.len() {
        return Err(AclError::win32(
            "GetTempPathW",
            abi::ERROR_INSUFFICIENT_BUFFER,
            Some(format!(
                "required {length} chars exceed the {}-char buffer; nothing was written",
                buffer.len()
            )),
        ));
    }
    Ok(String::from_utf16_lossy(&buffer[..length as usize]))
}

/// `<GetTempPathW()>\dsh-acl-locks\<hash>.lock` (`lockFilePath`).
pub fn lock_file_path(path: &str) -> AclResult<String> {
    let root = std::path::PathBuf::from(temp_path()?);
    Ok(root
        .join("dsh-acl-locks")
        .join(acl_bytes::lock_file_name(path))
        .to_string_lossy()
        .into_owned())
}

/// Run `action` holding the per-path exclusive lock (`withPathLock`).
pub fn with_path_lock<T>(path: &str, action: impl FnOnce() -> AclResult<T>) -> AclResult<T> {
    let lock_path = lock_file_path(path)?;
    if let Some(parent) = std::path::Path::new(&lock_path).parent() {
        std::fs::create_dir_all(parent).map_err(|error| AclError::message(format!("{error}: {}", parent.display())))?;
    }
    let wide_path = wide(&lock_path);
    let handle = unsafe {
        CreateFileW(
            wide_path.as_ptr(),
            abi::GENERIC_READ | abi::GENERIC_WRITE,
            abi::FILE_SHARE_READ | abi::FILE_SHARE_WRITE,
            null(),
            abi::OPEN_ALWAYS as _,
            0,
            null_mut(),
        )
    };
    if handle.is_null() || handle == INVALID_HANDLE_VALUE {
        return fail_last("CreateFileW", Some(lock_path));
    }
    let mut overlapped: OVERLAPPED = unsafe { std::mem::zeroed() };
    if unsafe { LockFileEx(handle, abi::LOCKFILE_EXCLUSIVE_LOCK as _, 0, 1, 0, &mut overlapped) } == 0 {
        let code = last_error();
        close_best_effort(handle);
        return Err(AclError::win32("LockFileEx", code, Some(lock_path)));
    }
    let result = match action() {
        Ok(result) => result,
        Err(error) => {
            unsafe { UnlockFileEx(handle, 0, 1, 0, &mut overlapped) };
            close_best_effort(handle);
            return Err(error);
        }
    };
    if unsafe { UnlockFileEx(handle, 0, 1, 0, &mut overlapped) } == 0 {
        let code = last_error();
        close_best_effort(handle);
        return Err(AclError::win32("UnlockFileEx", code, Some(lock_path)));
    }
    close_handle(handle, &format!("lock file {lock_path}"))?;
    Ok(result)
}

/// The current explicit DACL and label ACL inside their owning descriptor
/// (`readCurrentSecurity`). Only the descriptor may be released.
struct Security {
    dacl: *mut ACL,
    label: *mut ACL,
    descriptor: *mut c_void,
}

impl Security {
    fn free_descriptor(&mut self) -> *mut c_void {
        if self.descriptor.is_null() {
            return null_mut();
        }
        let freed = unsafe { LocalFree(self.descriptor) };
        self.descriptor = null_mut();
        freed
    }
}

fn read_current_security(path: &str) -> AclResult<Security> {
    let wide_path = wide(path);
    let mut owner = null_mut();
    let mut group = null_mut();
    let mut dacl: *mut ACL = null_mut();
    let mut label: *mut ACL = null_mut();
    let mut descriptor = null_mut();
    let result = unsafe {
        GetNamedSecurityInfoW(
            wide_path.as_ptr(),
            abi::SE_FILE_OBJECT as _,
            abi::DACL_SECURITY_INFORMATION | abi::LABEL_SECURITY_INFORMATION,
            &mut owner,
            &mut group,
            &mut dacl,
            &mut label,
            &mut descriptor,
        )
    };
    if result != abi::ERROR_SUCCESS {
        return Err(AclError::win32("GetNamedSecurityInfoW", result, Some(path.to_owned())));
    }
    Ok(Security { dacl, label, descriptor })
}

/// The bytes of a live ACL (its header's AclSize).
fn acl_slice<'a>(acl: *const ACL) -> &'a [u8] {
    let size = unsafe { (*acl).AclSize } as usize;
    unsafe { std::slice::from_raw_parts(acl as *const u8, size) }
}

/// The Low no-write-up label ACL applied with every grant (`buildLowLabelAcl`).
pub fn build_low_label_acl(low_label: &Sid) -> AclResult<Vec<u64>> {
    let length = unsafe { GetLengthSid(low_label.as_ptr()) };
    if length == 0 {
        return fail_last("GetLengthSid", Some("Low mandatory label SID".to_owned()));
    }
    let acl_length = abi::ACL_HEADER_SIZE + abi::MANDATORY_ACE_OVERHEAD + length;
    let mut acl = vec![0u64; (acl_length as usize).div_ceil(8)];
    let pointer = acl.as_mut_ptr() as *mut ACL;
    if unsafe { InitializeAcl(pointer, acl_length, abi::ACL_REVISION as _) } == 0 {
        return fail_last("InitializeAcl", Some("Low mandatory label ACL".to_owned()));
    }
    if unsafe {
        AddMandatoryAce(
            pointer,
            abi::ACL_REVISION as _,
            abi::SUB_CONTAINERS_AND_OBJECTS_INHERIT as _,
            abi::SYSTEM_MANDATORY_LABEL_NO_WRITE_UP,
            low_label.as_ptr(),
        )
    } == 0
    {
        return fail_last("AddMandatoryAce", Some("Low mandatory label ACL".to_owned()));
    }
    Ok(acl)
}

enum LabelEdit {
    Apply(Vec<u64>),
    Clear,
    Keep,
}

/// Merge `entries` into the current DACL and apply it together with the
/// label edit in one SetNamedSecurityInfoW call (`mergeAndApply`).
fn merge_and_apply(path: &str, entries: &[EXPLICIT_ACCESS_W], mut security: Security, label_edit: LabelEdit, caller: &str) -> AclResult<()> {
    let mut merged: *mut ACL = null_mut();
    let result = unsafe { SetEntriesInAclW(entries.len() as u32, entries.as_ptr(), security.dacl, &mut merged) };
    if result != abi::ERROR_SUCCESS {
        security.free_descriptor();
        return Err(AclError::win32("SetEntriesInAclW", result, Some(format!("{caller}({path})"))));
    }
    if merged.is_null() {
        security.free_descriptor();
        return fail_last("SetEntriesInAclW", Some(format!("{caller}({path}): null new ACL")));
    }
    let had_descriptor = !security.descriptor.is_null();
    let freed_descriptor = security.free_descriptor();
    // Read each LocalFree failure code at once: later calls overwrite it.
    let descriptor_code = last_error();
    let information = match label_edit {
        LabelEdit::Keep => abi::DACL_SECURITY_INFORMATION,
        _ => abi::DACL_SECURITY_INFORMATION | abi::LABEL_SECURITY_INFORMATION,
    };
    let label_pointer = match &label_edit {
        LabelEdit::Apply(acl) => acl.as_ptr() as *const ACL,
        _ => null(),
    };
    let wide_path = wide(path);
    let apply = unsafe {
        SetNamedSecurityInfoW(
            wide_path.as_ptr(),
            abi::SE_FILE_OBJECT as _,
            information,
            null_mut(),
            null_mut(),
            merged,
            label_pointer,
        )
    };
    let freed_new = unsafe { LocalFree(merged as _) };
    let new_code = last_error();
    if apply != abi::ERROR_SUCCESS {
        return Err(AclError::win32("SetNamedSecurityInfoW", apply, Some(format!("{caller}({path})"))));
    }
    if had_descriptor && !freed_descriptor.is_null() {
        return Err(AclError::win32("LocalFree", descriptor_code, Some(format!("{caller}({path}) descriptor"))));
    }
    if !freed_new.is_null() {
        return Err(AclError::win32("LocalFree", new_code, Some(format!("{caller}({path}) new ACL"))));
    }
    Ok(())
}

fn release_descriptor(mut security: Security, caller: &str, path: &str) -> AclResult<()> {
    let had = !security.descriptor.is_null();
    if had && !security.free_descriptor().is_null() {
        return fail_last("LocalFree", Some(format!("{caller}({path}) descriptor")));
    }
    Ok(())
}

/// Grant `GRANT_MASK` to the capability SID, deny the world SID the ambient
/// `FILE_DELETE_CHILD`, and apply the Low label, in one merge (`grantWrite`).
/// An exact standing ACE, deny and label skip the re-propagation.
pub fn grant_write(path: &str, sid: &Sid, low_label: &Sid, world: &Sid) -> AclResult<()> {
    with_path_lock(path, || {
        let security = read_current_security(path)?;
        if !security.dacl.is_null()
            && !security.label.is_null()
            && acl_bytes::has_exact_grant(acl_slice(security.dacl), sid.bytes())
            && acl_bytes::has_exact_deny(acl_slice(security.dacl), world.bytes())
            && acl_bytes::has_exact_label(acl_slice(security.label), low_label.bytes())
        {
            return release_descriptor(security, "grantWrite", path);
        }
        let label = match build_low_label_acl(low_label) {
            Ok(label) => label,
            Err(error) => {
                let mut security = security;
                security.free_descriptor();
                return Err(error);
            }
        };
        let entries = [
            explicit_access(world, abi::DENY_ACCESS, abi::FILE_DELETE_CHILD, abi::CONTAINER_INHERIT_ACE),
            explicit_access(sid, abi::GRANT_ACCESS, abi::GRANT_MASK, abi::SUB_CONTAINERS_AND_OBJECTS_INHERIT),
        ];
        merge_and_apply(path, &entries, security, LabelEdit::Apply(label), "grantWrite")
    })
}

/// Remove every ACE for the capability SID; clear the shared Low label only
/// when no other capability grant remains (`revokeWrite`). Returns whether a
/// removal was attempted.
pub fn revoke_write(path: &str, sid: &Sid) -> AclResult<bool> {
    with_path_lock(path, || {
        let security = read_current_security(path)?;
        if security.dacl.is_null() {
            release_descriptor(security, "revokeWrite", path)?;
            return Ok(false);
        }
        let edit = if acl_bytes::has_foreign_grant(acl_slice(security.dacl), sid.bytes()) {
            LabelEdit::Keep
        } else {
            LabelEdit::Clear
        };
        let entries = [explicit_access(sid, abi::REVOKE_ACCESS, 0, abi::SUB_CONTAINERS_AND_OBJECTS_INHERIT)];
        merge_and_apply(path, &entries, security, edit, "revokeWrite")?;
        Ok(true)
    })
}

// ---------------------------------------------------------------- process

/// Ignore CTRL+C in this process (`SetConsoleCtrlHandler(NULL, TRUE)`).
pub fn ignore_console_ctrl() -> AclResult<()> {
    if unsafe { SetConsoleCtrlHandler(null(), 1) } == 0 {
        return Err(AclError::message(format!("SetConsoleCtrlHandler failed (Win32 {})", last_error())));
    }
    Ok(())
}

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
pub fn close_descriptor(fd: i32) -> Result<(), String> {
    // libuv's fs__close: descriptors 0-2 are left open; `_close` reports
    // failure only as EBADF, which Node raises as this message.
    if fd > 2 && quiet_crt(|| unsafe { _close(fd) }) == -1 {
        return Err("EBADF: bad file descriptor, close".into());
    }
    Ok(())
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

fn create_kill_on_close_job() -> AclResult<HANDLE> {
    let job = unsafe { CreateJobObjectW(null(), null()) };
    if job.is_null() {
        return fail_last("CreateJobObjectW", None);
    }
    let mut information: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = unsafe { std::mem::zeroed() };
    information.BasicLimitInformation.LimitFlags = abi::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE as _;
    if unsafe {
        SetInformationJobObject(
            job,
            abi::JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS as _,
            &information as *const _ as *const c_void,
            std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
        )
    } == 0
    {
        let code = last_error();
        close_best_effort(job);
        return Err(AclError::win32("SetInformationJobObject", code, None));
    }
    Ok(job)
}

/// A restricted child in a kill-on-close Job (`SpawnedJobProcess`).
pub struct JobChild {
    pub pid: u32,
    pub process: Handle,
    pub job: Handle,
}

fn os_handle(fd: i32, label: &str) -> AclResult<HANDLE> {
    let handle = quiet_crt(|| unsafe { _get_osfhandle(fd) });
    if handle == 0 || handle == -1 || handle == -2 {
        return Err(AclError::message(format!(
            "uv_get_osfhandle returned an invalid handle for target {label} fd {fd}"
        )));
    }
    Ok(handle as HANDLE)
}

/// The CRT descriptor table passed through STARTUPINFO's reserved fields
/// (`inheritedControlStdio`): fds 0-2 plus the fd-7 control pipe.
fn control_descriptor_block(stdio: [HANDLE; 3], control: HANDLE) -> AclResult<Vec<u8>> {
    const FOPEN: u8 = 0x01;
    const FPIPE: u8 = 0x08;
    const FDEV: u8 = 0x40;
    let count = 8usize;
    let handle_offset = 4 + count;
    let mut bytes = vec![0u8; handle_offset + count * 8];
    bytes[..4].copy_from_slice(&(count as u32).to_le_bytes());
    for index in 0..count {
        bytes[handle_offset + index * 8..handle_offset + index * 8 + 8].copy_from_slice(&u64::MAX.to_le_bytes());
    }
    for (fd, handle) in [(0usize, stdio[0]), (1, stdio[1]), (2, stdio[2]), (7, control)] {
        let kind = unsafe { GetFileType(handle) };
        if fd == 7 && kind != abi::FILE_TYPE_PIPE {
            return Err(AclError::message("subprocess control descriptor is not a Windows pipe"));
        }
        bytes[4 + fd] = FOPEN
            | if kind == abi::FILE_TYPE_PIPE {
                FPIPE
            } else if kind == abi::FILE_TYPE_CHAR {
                FDEV
            } else {
                0
            };
        bytes[handle_offset + fd * 8..handle_offset + fd * 8 + 8].copy_from_slice(&(handle as u64).to_le_bytes());
    }
    Ok(bytes)
}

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
