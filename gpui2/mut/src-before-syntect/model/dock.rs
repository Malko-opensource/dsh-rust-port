//! The main dock's tab strip (`packages/client/ui-dockkit` engine
//! `operations.ts` `openTab` / `closeTab` / `focusTab`, one docked pane).
//! Toolkit-free.
//!
//! This slice docks one pane whose tabs are Sessions; the conversation view
//! that fills a tab is step 3 (the view shows a placeholder). Splits, floats,
//! drag and the inverse-op history are later steps.

/// What a tab shows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TabContent {
    Session(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Tab {
    pub id: String,
    pub content: TabContent,
}

/// One docked pane.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DockPane {
    pub tabs: Vec<Tab>,
    pub active: Option<String>,
}

/// The tab that takes over when `removed` closes: its previous neighbour,
/// else the next one (`neighbourTabId`).
fn neighbour(tabs: &[Tab], removed: usize) -> Option<String> {
    let remaining: Vec<&Tab> = tabs.iter().enumerate().filter(|(i, _)| *i != removed).map(|(_, t)| t).collect();
    if remaining.is_empty() {
        return None;
    }
    Some(remaining[removed.saturating_sub(1).min(remaining.len() - 1)].id.clone())
}

impl DockPane {
    /// `openTab`: insert at `index` (clamped) and focus it. A live id is
    /// refused, as the engine refuses to reopen one.
    pub fn open_tab(&mut self, tab: Tab, index: usize) -> Result<(), String> {
        if self.tabs.iter().any(|t| t.id == tab.id) {
            return Err(format!("layout: tab {} already exists", tab.id));
        }
        let at = index.min(self.tabs.len());
        self.active = Some(tab.id.clone());
        self.tabs.insert(at, tab);
        Ok(())
    }

    /// `closeTab`: the active tab hands focus to its previous neighbour; an
    /// inactive one leaves focus where it is.
    pub fn close_tab(&mut self, id: &str) -> bool {
        let Some(index) = self.tabs.iter().position(|t| t.id == id) else { return false };
        if self.active.as_deref() == Some(id) {
            self.active = neighbour(&self.tabs, index);
        }
        self.tabs.remove(index);
        true
    }

    pub fn focus_tab(&mut self, id: &str) -> bool {
        if self.tabs.iter().any(|t| t.id == id) {
            self.active = Some(id.into());
            true
        } else {
            false
        }
    }

    pub fn active_tab(&self) -> Option<&Tab> {
        self.tabs.iter().find(|t| Some(&t.id) == self.active.as_ref())
    }

    /// The shell's Session navigation: focus the Session's tab, or open one
    /// after the active tab.
    pub fn show_session(&mut self, session_id: &str) {
        let id = format!("session:{session_id}");
        if self.focus_tab(&id) {
            return;
        }
        let at = self.active.as_ref().and_then(|a| self.tabs.iter().position(|t| &t.id == a)).map_or(self.tabs.len(), |i| i + 1);
        self.open_tab(Tab { id, content: TabContent::Session(session_id.into()) }, at).expect("checked above");
    }

    /// The Session the active tab shows.
    pub fn active_session(&self) -> Option<&str> {
        match &self.active_tab()?.content {
            TabContent::Session(id) => Some(id),
        }
    }

    /// Close every tab of a removed Session.
    pub fn forget_session(&mut self, session_id: &str) {
        self.close_tab(&format!("session:{session_id}"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tab(id: &str) -> Tab {
        Tab { id: id.into(), content: TabContent::Session(id.into()) }
    }
    fn ids(pane: &DockPane) -> Vec<&str> {
        pane.tabs.iter().map(|t| t.id.as_str()).collect()
    }

    // Recorded: ui-dockkit/tests/apply.client.spec.ts.
    #[test]
    fn closing_the_active_tab_focuses_its_previous_neighbour() {
        let mut pane = DockPane::default();
        pane.open_tab(tab("guide"), 0).unwrap();
        pane.open_tab(tab("first"), 1).unwrap();
        pane.open_tab(tab("second"), 2).unwrap();
        assert_eq!(ids(&pane), ["guide", "first", "second"]);
        assert!(pane.close_tab("second"));
        assert_eq!(ids(&pane), ["guide", "first"]);
        assert_eq!(pane.active.as_deref(), Some("first"));
    }

    // Ours: the middle tab, where previous and next differ.
    #[test]
    fn closing_a_middle_active_tab_prefers_the_previous_one() {
        let mut pane = DockPane::default();
        for (index, id) in ["a", "b", "c"].iter().enumerate() {
            pane.open_tab(tab(id), index).unwrap();
        }
        pane.focus_tab("b");
        pane.close_tab("b");
        assert_eq!(pane.active.as_deref(), Some("a"));
    }

    #[test]
    fn closing_an_inactive_tab_keeps_focus_and_the_last_leaves_none() {
        let mut pane = DockPane::default();
        pane.open_tab(tab("guide"), 0).unwrap();
        pane.open_tab(tab("file"), 1).unwrap();
        pane.close_tab("guide");
        assert_eq!(ids(&pane), ["file"]);
        assert_eq!(pane.active.as_deref(), Some("file"));
        pane.close_tab("file");
        assert!(pane.tabs.is_empty() && pane.active.is_none());
    }

    #[test]
    fn a_live_tab_id_is_refused() {
        let mut pane = DockPane::default();
        pane.open_tab(tab("guide"), 0).unwrap();
        assert!(pane.open_tab(tab("guide"), 0).unwrap_err().contains("already exists"));
    }

    // Ours: the shell's Session navigation over those operations.
    #[test]
    fn showing_a_session_focuses_or_opens_after_the_active_tab() {
        let mut pane = DockPane::default();
        pane.show_session("a");
        pane.show_session("b");
        pane.focus_tab("session:a");
        pane.show_session("c");
        assert_eq!(ids(&pane), ["session:a", "session:c", "session:b"]);
        pane.show_session("b");
        assert_eq!(pane.active_session(), Some("b"));
        assert_eq!(pane.tabs.len(), 3);
        // Closing the first (active) tab falls to the next one.
        pane.focus_tab("session:a");
        pane.close_tab("session:a");
        assert_eq!(pane.active_session(), Some("c"));
    }
}
