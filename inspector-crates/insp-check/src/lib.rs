#[path = "."] // nested #[path]s below are relative to this file's folder
pub mod experimental {
    #[path = "../../../../dsh-rust-port/runtime/src/experimental/inspector/mod.rs"]
    pub mod inspector;
    #[path = "."] // nested #[path]s below are relative to this file's folder
    pub mod hook_protocol {
        #[path = "../../../../dsh-rust-port/runtime/src/experimental/hook_protocol/js_regexp.rs"]
        pub mod js_regexp;
        #[path = "../../../../dsh-rust-port/runtime/src/experimental/hook_protocol/js_regexp_tables.rs"]
        mod js_regexp_tables;
    }
}
