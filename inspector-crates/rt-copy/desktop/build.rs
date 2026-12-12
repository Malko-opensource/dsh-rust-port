fn main() {
    const FALLBACK_VERSION: &str = include_str!("client-build-version.txt");
    println!("cargo:rerun-if-changed=client-build-version.txt");
    println!("cargo:rerun-if-env-changed=DSH_CLIENT_VERSION");
    let client_version = match std::env::var("DSH_CLIENT_VERSION") {
        Ok(version) => version,
        Err(std::env::VarError::NotPresent) => FALLBACK_VERSION.trim_end_matches(['\r', '\n']).to_owned(),
        Err(error) => panic!("Cannot read DSH_CLIENT_VERSION: {error}"),
    };
    assert!(!client_version.contains(['\r', '\n', '\0']), "Invalid DSH_CLIENT_VERSION");
    println!("cargo:rustc-env=DSH_CLIENT_VERSION={client_version}");
    let rustc = std::env::var_os("RUSTC").expect("cargo compiler");
    let version = std::process::Command::new(rustc).arg("--version").output().expect("compiler version");
    assert!(version.status.success(), "compiler version unavailable");
    println!("cargo:rustc-env=DSH_RUST_VERSION={}", String::from_utf8_lossy(&version.stdout).trim());
    let manifest = tauri_build::AppManifest::new().commands(&[
        "shell_notice_status",
        "shell_notice_respond",
        "shell_tray_language",
        "shell_set_language_preference",
        "shell_startup_language",
        "shortcuts_platform",
        "shortcuts_close_window",
        "shortcuts_get",
        "shortcuts_edit",
        "shortcuts_recording",
        "browser_acquire",
        "browser_release",
        "browser_attach",
        "browser_bounds",
        "browser_navigate",
        "shell_module_bootstrap",
        "shell_boot_failed",
        "shell_boot_ready",
        "experimental_inspector_bootstrap",
        "welcome_action",
        "shell_onboarding_api_key",
        "shell_onboarding_active",
        "host_stream_open",
        "host_stream_next",
        "host_stream_close",
        "file_drag_prepare",
        "native_document_begin",
        "native_document_call",
        "native_document_watch_next",
        "native_document_end",
        "file_drag_cancel",
        "file_drag_start",
        "file_drag_release",
        "shell_update_channel",
        "shell_update_channel_set",
        "shell_file_save",
        "shell_clipboard_image_read",
        "shell_windows_appearance",
        "shell_update_status",
        "mandatory_update_status",
        "mandatory_update_action",
        "shell_update_open",
        "shell_native_theme",
        "read_plugin_meta",
        "shell_device_info",
        "pick_directory",
        "workspace_display_title",
        "list_workspaces",
        "follow_workspaces",
        "unfollow_workspaces",
        "list_workspace_sessions",
        "open_session_history",
        "session_history_page",
        "session_turn_outline",
        "close_session_history",
        "read_session_image",
        "set_session_pin",
        "unarchive_workspace_session",
        "begin_workspace_lookup",
        "close_workspace_lookup",
        "initialize_default_workspace",
        "create_workspace",
        "rename_workspace",
        "delete_workspace",
        "order_workspace",
        "order_workspace_session",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("desktop configuration must compile");
}
