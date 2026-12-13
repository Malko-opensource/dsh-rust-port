// Generated from the pinned Desktop command management dialog owner.
use ported_runtime::desktop_locale::DesktopMessages;
pub(super) fn copy(messages: &DesktopMessages, key: &str) -> String {
    match key {
        "cancel" => messages.cancel,
        "cliCommandBackupKept" => messages.cliCommandBackupKept,
        "cliCommandBroken" => messages.cliCommandBroken,
        "cliCommandChanged" => messages.cliCommandChanged,
        "cliCommandClose" => messages.cliCommandClose,
        "cliCommandContinue" => messages.cliCommandContinue,
        "cliCommandFailed" => messages.cliCommandFailed,
        "cliCommandInstall" => messages.cliCommandInstall,
        "cliCommandInstallApp" => messages.cliCommandInstallApp,
        "cliCommandInstalled" => messages.cliCommandInstalled,
        "cliCommandLocation" => messages.cliCommandLocation,
        "cliCommandNewTerminal" => messages.cliCommandNewTerminal,
        "cliCommandNotInstalled" => messages.cliCommandNotInstalled,
        "cliCommandOtherKept" => messages.cliCommandOtherKept,
        "cliCommandOwnershipError" => messages.cliCommandOwnershipError,
        "cliCommandPreserve" => messages.cliCommandPreserve,
        "cliCommandPreviousRestored" => messages.cliCommandPreviousRestored,
        "cliCommandRemove" => messages.cliCommandRemove,
        "cliCommandRemoved" => messages.cliCommandRemoved,
        "cliCommandRepair" => messages.cliCommandRepair,
        "cliCommandSelected" => messages.cliCommandSelected,
        "cliCommandSelectionUnknown" => messages.cliCommandSelectionUnknown,
        "cliCommandShadowed" => messages.cliCommandShadowed,
        "cliCommandSwitch" => messages.cliCommandSwitch,
        "cliCommandTarget" => messages.cliCommandTarget,
        "cliCommandTitle" => messages.cliCommandTitle,
        "cliCommandUpdating" => messages.cliCommandUpdating,
        _ => return key.to_owned(),
    }
    .to_owned()
}
