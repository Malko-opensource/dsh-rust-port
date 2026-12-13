//! ACL, token and process constants (packages/sandbox/sandbox-windows-acl/src/win32-abi.ts
//! and packages/subprocess/win32-process/src/abi.ts). Plain numbers, so the
//! portable layers and their tests share them with the Windows layer.
#![allow(dead_code)]

pub const PROCESS_QUERY_INFORMATION: u32 = 0x0400;
pub const TOKEN_ASSIGN_PRIMARY: u32 = 0x0001;
pub const TOKEN_DUPLICATE: u32 = 0x0002;
pub const TOKEN_QUERY: u32 = 0x0008;
pub const TOKEN_ADJUST_DEFAULT: u32 = 0x0080;
pub const SE_GROUP_LOGON_ID: u32 = 0xC000_0000;
pub const STANDARD_RIGHTS_WRITE: u32 = 0x0002_0000;
pub const FILE_GENERIC_WRITE: u32 = 0x0012_0116;
pub const DELETE: u32 = 0x0001_0000;
pub const FILE_DELETE_CHILD: u32 = 0x0040;
/// Capability-SID access mask granting write, delete, and child deletion;
/// WRITE_DAC and WRITE_OWNER stay excluded.
pub const GRANT_MASK: u32 = (FILE_GENERIC_WRITE | DELETE | FILE_DELETE_CHILD) & !STANDARD_RIGHTS_WRITE;
pub const FILE_ALL_ACCESS: u32 = 0x001F_01FF;
pub const DISABLE_MAX_PRIVILEGE: u32 = 0x1;
pub const LUA_TOKEN: u32 = 0x4;
pub const WRITE_RESTRICTED: u32 = 0x8;
pub const WIN_WORLD_SID: i32 = 1;
pub const TOKEN_GROUPS_CLASS: i32 = 2;
pub const TOKEN_DEFAULT_DACL_CLASS: i32 = 6;
pub const DACL_SECURITY_INFORMATION: u32 = 0x0000_0004;
pub const LABEL_SECURITY_INFORMATION: u32 = 0x0000_0010;
pub const SYSTEM_MANDATORY_LABEL_ACE_TYPE: u8 = 0x11;
pub const SYSTEM_MANDATORY_LABEL_NO_WRITE_UP: u32 = 0x0000_0001;
pub const TOKEN_INTEGRITY_LEVEL_CLASS: i32 = 25;
pub const SE_GROUP_INTEGRITY: u32 = 0x0000_0020;
pub const WIN_LOW_LABEL_SID: i32 = 66;
pub const ACL_HEADER_SIZE: u32 = 8;
pub const MANDATORY_ACE_OVERHEAD: u32 = 8;
pub const ACL_REVISION: u32 = 2;
pub const SE_FILE_OBJECT: i32 = 1;
pub const TRUSTEE_IS_UNKNOWN: i32 = 0;
pub const TRUSTEE_IS_SID: i32 = 0;
pub const NO_MULTIPLE_TRUSTEE: i32 = 0;
pub const GRANT_ACCESS: i32 = 1;
pub const DENY_ACCESS: i32 = 3;
pub const REVOKE_ACCESS: i32 = 4;
pub const SUB_CONTAINERS_AND_OBJECTS_INHERIT: u8 = 0x3;
pub const CONTAINER_INHERIT_ACE: u8 = 0x2;
pub const MAX_PATH: u32 = 260;
pub const ERROR_SUCCESS: u32 = 0;
pub const GENERIC_READ: u32 = 0x8000_0000;
pub const GENERIC_WRITE: u32 = 0x4000_0000;
pub const FILE_SHARE_READ: u32 = 0x1;
pub const FILE_SHARE_WRITE: u32 = 0x2;
pub const OPEN_ALWAYS: u32 = 4;
pub const LOCKFILE_EXCLUSIVE_LOCK: u32 = 0x2;
pub const ACCESS_ALLOWED_ACE_TYPE: u8 = 0;
pub const ACCESS_DENIED_ACE_TYPE: u8 = 1;
pub const SID_MAX_SUB_AUTHORITIES: u8 = 15;
pub const SECURITY_MAX_SID_SIZE: u32 = 68;

// win32-process
pub const STARTF_USESTDHANDLES: u32 = 0x0000_0100;
pub const STARTF_USESHOWWINDOW: u32 = 0x0000_0001;
pub const SW_HIDE: u16 = 0;
pub const INFINITE: u32 = 0xFFFF_FFFF;
pub const WAIT_FAILED: u32 = 0xFFFF_FFFF;
pub const CREATE_SUSPENDED: u32 = 0x4;
pub const ERROR_INSUFFICIENT_BUFFER: u32 = 122;
pub const ERROR_BROKEN_PIPE: u32 = 109;
pub const ERROR_NO_DATA: u32 = 232;
pub const JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE: u32 = 0x0000_2000;
pub const JOB_OBJECT_EXTENDED_LIMIT_INFORMATION_CLASS: i32 = 9;
pub const FILE_TYPE_CHAR: u32 = 2;
pub const FILE_TYPE_PIPE: u32 = 3;
