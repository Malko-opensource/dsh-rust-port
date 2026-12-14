//! ECMAScript operations used by generated filesystem-error predicates.
//! Object owners implement the live operations, including proxy traps, inherited
//! properties, foreign-realm Error identity and thrown getters. The equality
//! operation performs a single property read followed by strict string equality.
use std::{convert::Infallible, io};
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind { Null, Undefined, Object, Other }
pub trait ErrnoValue {
    type Thrown;
    fn kind(&self) -> Kind;
    fn instance_of_error(&mut self) -> Result<bool, Self::Thrown>;
    fn has_code(&mut self) -> Result<bool, Self::Thrown>;
    fn code_equals(&mut self, ascii: &str) -> Result<bool, Self::Thrown>;
}

struct FileError(&'static str);
impl FileError {
    // Only predicates comparing ENOENT are published for io::Error. The Windows
    // classification is shared by file reads and the operation history collector.
    fn new(error: &io::Error) -> Self {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::*;
            let code = match error.raw_os_error().map(|n| n as u32) {
                Some(ERROR_FILE_NOT_FOUND | ERROR_PATH_NOT_FOUND | ERROR_BAD_NETPATH |
                    ERROR_BAD_PATHNAME | ERROR_DIRECTORY | ERROR_ENVVAR_NOT_FOUND |
                    ERROR_INVALID_DRIVE | ERROR_INVALID_NAME | ERROR_MOD_NOT_FOUND) => "ENOENT",
                _ => "",
            };
            Self(code)
        }
        #[cfg(not(windows))]
        { Self(if error.kind() == io::ErrorKind::NotFound { "ENOENT" } else { "" }) }
    }
}
impl ErrnoValue for FileError {
    type Thrown = Infallible;
    fn kind(&self) -> Kind { Kind::Object }
    fn instance_of_error(&mut self) -> Result<bool, Infallible> { Ok(true) }
    fn has_code(&mut self) -> Result<bool, Infallible> { Ok(true) }
    fn code_equals(&mut self, ascii: &str) -> Result<bool, Infallible> { Ok(self.0 == ascii) }
}

pub mod port_profile_boot_95f45af53c4d;
pub mod port_command_installation_057ea818eb86;
pub mod port_crash_report_4b3bd234e55a;
pub mod port_file_actions_886d114d92b2;
pub mod port_keybindings_975c5a1fe48c;
pub mod port_locale_cache_bc13ee04d427;
pub mod port_operation_history_17f8f5a6f24b;
pub mod port_operation_journal_e72cab1c8b85;
pub mod port_project_manager_4d09a9530ac8;
pub mod port_settings_file_5c7566290ad1;
pub mod port_discard_6d8d74a70aef;
pub mod port_web_document_13d2f429eba8;
pub mod port_file_store_0e045de161b7;
pub mod port_request_image_c3afdbb9d5db;
pub mod port_store_98ead2638c19;
pub mod port_compatibility_preflight_4b08c2cf469a;
pub mod port_collect_0b257686ec44;
pub mod port_index_ed505c0d4273;
pub mod port_profile_compatibility_7c390150607a;
pub mod port_profile_sanitize_728bb417cdde;
pub mod port_profile_8e680696709e;
pub mod port_index_ed43f9a3d8c4;
pub mod port_index_75fcb6eb62a7;
pub mod port_watch_config_7cf0d2be9696;
pub mod port_build_approval_11f22aa82271;
pub mod port_index_59c8742e1990;
pub mod port_operations_9cffff01d846;
pub mod port_patch_8a90bbdf442f;
pub mod port_index_a68b2cd06c68;
pub mod port_index_3be6c00860e9;
pub mod port_files_4b104e93cafb;
pub mod port_index_1dfe886c2b7f;
pub mod port_capture_be415b27c572;
pub mod port_git_e7074c76645e;
pub mod port_outputs_d459abcbd5d8;
pub mod port_shared_native_51ae62325e25;
pub mod port_windows_host_31590c9442e9;
pub mod port_native_build_9e273a8d05c8;
pub mod port_discover_476bbe1b7a9e;
pub mod port_daemon_2313b350865c;
pub mod port_endpoint_86fcee84e351;
pub mod port_fork_registry_6c089e878690;
pub mod port_owner_host_claim_4c1b33316ae3;
pub mod port_runtime_ac58d002cd57;
pub mod port_fs_watch_f39a6d4a6800;
pub mod port_fsio_54b454e37a77;
pub mod port_index_ebc448dfdb16;
pub mod port_resolver_82b1bc605dac;
pub mod port_upload_index_b73d4f8b1fec;
pub mod port_schema_2e0d759ada2f;
pub mod port_generation_bec2463c9538;
pub mod port_index_6659ca48354c;
pub mod port_lease_45f1e6ae5877;
pub mod port_win32_f7e43fe7897f;
pub mod port_lease_92163129f675;
pub mod port_persistence_63f85152a0c4;
pub mod port_sqlite_cb06efa847cb;
pub mod port_win32_77803cfccbf0;
pub mod port_index_2be577f46e6c;
pub mod port_per_record_unit_c6444bbdaa45;
pub mod port_single_unit_95f16bbf987e;
pub mod port_schema_c45e0b99136d;
pub mod port_linux_scope_e37c064a0e15;
pub mod port_runner_protocol_d7d59f23900d;
pub mod port_spawn_runner_fdc014c80a06;
pub mod port_index_36e280f3c02e;
pub mod port_index_386eddf65a43;
