// Generated from the pinned profile editor and composition reader.
pub(super) const UNAVAILABLE: &str = "Configuration entry is no longer available";
pub(super) const CHANGED_DURING_RELOAD: &str = "Configuration entry changed during reload";
pub(super) const INACTIVE: &str = "Configuration plugin is no longer active";
pub(super) const NOT_A_SEQUENCE: &str = "Profile patch must be a YAML sequence";
pub(super) fn overridden(id: &str) -> String { format!("Configuration for \"{}\" is overridden by a home patch or command-line overlay", id) }
pub(super) fn duplicate(id: &str) -> String { format!("Configuration entry \"{}\" already exists", id) }
pub(super) fn not_inserted(id: &str) -> String { format!("Configuration entry \"{}\" is not a row this profile adds", id) }
pub(super) const WRITE_MODE: u32 = 0o600;
pub(super) const MISSING_DOCUMENT: &str = "[]\u{a}";
pub(super) const RESTORE_WARNING: &str = "Prior profile patches did not reconcile after a rejected write";
pub(super) const LOCK_TARGET: &str = "package.json";
pub(super) const INCLUDE: &str = "include";
const LAYERS: [Layer; 4] = [Layer::Bundle, Layer::Profile, Layer::Home, Layer::Overlays];
