//! The Settings shell: navigation only (`packages/client/ui-settings-general`
//! `SettingsRoot.tsx`, `shell-store.ts` and the `settings.section` ledger
//! projection in its `index.ts`). Toolkit-free.
//!
//! Features register sections (`id`, `order`, `label`); the shell lists them
//! by `order` (stable: equal orders keep registration order), selects the
//! requested id or else the first row, and owns open state. Section content
//! comes later with each feature (step 4); this slice renders a placeholder.

/// One nav row (`SettingsSectionRow`).
#[derive(Debug, Clone, PartialEq)]
pub struct SectionRow {
    pub id: String,
    pub order: i32,
    pub label: String,
}

/// The `settings.section` ledger in registration order.
#[derive(Debug, Clone, Default)]
pub struct SectionLedger {
    entries: Vec<SectionRow>,
}

impl SectionLedger {
    /// Register a section. `order` defaults to 0, `label` to empty.
    pub fn register(&mut self, id: &str, order: Option<i32>, label: Option<&str>) {
        self.entries.retain(|entry| entry.id != id);
        self.entries.push(SectionRow { id: id.into(), order: order.unwrap_or(0), label: label.unwrap_or_default().into() });
    }

    pub fn unregister(&mut self, id: &str) {
        self.entries.retain(|entry| entry.id != id);
    }

    /// The nav rows: sorted by `order`, registration order on ties.
    pub fn rows(&self) -> Vec<SectionRow> {
        let mut rows = self.entries.clone();
        rows.sort_by_key(|row| row.order);
        rows
    }
}

/// The desktop's product sections with their registered orders and English
/// labels (ui-settings-account -10 while signed in, ui-settings-general 0,
/// ui-settings-models 10, ui-plugin-manager 15, ui-agent-preset 20,
/// remote-connection 25).
pub fn product_ledger(signed_in: bool) -> SectionLedger {
    let mut ledger = SectionLedger::default();
    ledger.register("general", Some(0), Some("General"));
    ledger.register("models", Some(10), Some("Models"));
    ledger.register("plugins", Some(15), Some("Plugins"));
    ledger.register("agent-presets", Some(20), Some("Agent presets"));
    ledger.register("remote-connection", Some(25), Some("Remote connection"));
    if signed_in {
        ledger.register("account", Some(-10), Some("Account"));
    }
    ledger
}

/// Open state and the requested section (`createSettingsShellStore`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct SettingsShell {
    pub open: bool,
    pub active_id: Option<String>,
}

impl SettingsShell {
    pub fn open(&mut self) {
        self.open = true;
    }
    /// Closing also forgets the section: the next open lands on the first row.
    pub fn close(&mut self) {
        self.open = false;
        self.active_id = None;
    }
    pub fn select(&mut self, id: &str) {
        self.active_id = Some(id.into());
    }
    pub fn open_section(&mut self, id: &str) {
        self.active_id = Some(id.into());
        self.open = true;
    }
    /// The `settings.open` command: open, or close when Settings is the top modal.
    pub fn toggle(&mut self) {
        if self.open { self.close() } else { self.open() }
    }

    /// The rendered section: the requested id while it is registered, else
    /// the first row (entries can unregister under the requested id).
    pub fn active<'a>(&self, rows: &'a [SectionRow]) -> Option<&'a SectionRow> {
        rows.iter().find(|row| Some(&row.id) == self.active_id.as_ref()).or_else(|| rows.first())
    }
}

/// Nav glyph by section id; unknown ids fall back to the settings gear.
pub fn nav_icon(id: &str) -> &'static str {
    match id {
        "account" => "user",
        "models" => "data",
        "agent-presets" => "agent-preset",
        "plugins" => "personalization",
        "archived-sessions" => "archive",
        "remote-connection" => "remote-connection",
        _ => "settings",
    }
}

#[cfg(test)]
mod tests {
    //! Recorded: ui-settings-general/tests/shell.client.spec.ts and
    //! settings-root.client.spec.tsx.
    use super::*;

    const PRODUCT_SECTIONS: [&str; 5] = ["general", "models", "plugins", "agent-presets", "remote-connection"];

    fn ids(rows: &[SectionRow]) -> Vec<&str> {
        rows.iter().map(|row| row.id.as_str()).collect()
    }

    #[test]
    fn the_ledger_projects_product_sections_in_order_with_defaults() {
        let mut ledger = product_ledger(false);
        assert_eq!(ids(&ledger.rows()), PRODUCT_SECTIONS);
        ledger.register("z", Some(1_000), Some("Z"));
        ledger.register("a", None, None);
        let rows = ledger.rows();
        assert_eq!(rows.last().unwrap(), &SectionRow { id: "z".into(), order: 1_000, label: "Z".into() });
        assert_eq!(rows.iter().find(|row| row.id == "a").unwrap(), &SectionRow { id: "a".into(), order: 0, label: "".into() });
        let orders: Vec<i32> = rows.iter().map(|row| row.order).collect();
        let mut sorted = orders.clone();
        sorted.sort();
        assert_eq!(orders, sorted);
        // Order 0 sorts among the product rows, after the earlier registration.
        assert_eq!(&ids(&rows)[..2], ["general", "a"]);
    }

    #[test]
    fn account_leads_only_while_signed_in() {
        let mut expected = vec!["account"];
        expected.extend(PRODUCT_SECTIONS);
        assert_eq!(ids(&product_ledger(true).rows()), expected);
        let mut ledger = product_ledger(true);
        ledger.unregister("account");
        assert_eq!(ids(&ledger.rows()), PRODUCT_SECTIONS);
    }

    #[test]
    fn the_first_row_is_active_and_nav_switches_sections() {
        let rows = product_ledger(false).rows();
        let mut shell = SettingsShell::default();
        shell.open();
        assert_eq!(shell.active(&rows).unwrap().id, "general");
        shell.select("plugins");
        assert_eq!(shell.active(&rows).unwrap().id, "plugins");
        // The active entry unregisters: back to the first row.
        let mut ledger = product_ledger(false);
        ledger.unregister("plugins");
        assert_eq!(shell.active(&ledger.rows()).unwrap().id, "general");
        // An empty ledger renders no section.
        assert!(shell.active(&[]).is_none());
    }

    #[test]
    fn closing_forgets_the_section_and_open_section_opens_on_it() {
        let rows = product_ledger(false).rows();
        let mut shell = SettingsShell::default();
        shell.open_section("models");
        assert!(shell.open);
        assert_eq!(shell.active(&rows).unwrap().id, "models");
        shell.close();
        assert_eq!(shell, SettingsShell::default());
        shell.toggle();
        assert!(shell.open);
        shell.toggle();
        assert!(!shell.open);
    }

    #[test]
    fn known_ids_get_distinct_glyphs_and_others_the_gear() {
        let ids = ["account", "models", "agent-presets", "plugins", "archived-sessions", "remote-connection"];
        let glyphs: std::collections::HashSet<_> = ids.iter().map(|id| nav_icon(id)).collect();
        assert_eq!(glyphs.len(), ids.len());
        assert!(!glyphs.contains("settings"));
        assert_eq!(nav_icon("custom"), "settings");
    }
}
