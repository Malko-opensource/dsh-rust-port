export class LayoutController {
    panels;
    hasMainPanel;
    panelInfo;
    navigation = new AbortController();
    constructor(panels, hasMainPanel, panelInfo) {
        this.panels = panels;
        this.hasMainPanel = hasMainPanel;
        this.panelInfo = panelInfo;
    }
    selectPanel(panelId) {
        if (panelId !== null && !this.hasMainPanel(panelId)) {
            throw new Error(`layout.selectPanel: main panel "${panelId}" is not registered`);
        }
        this.navigation.abort();
        this.panels.selectPanel(panelId);
    }
    beginNavigation() {
        this.navigation.abort();
        this.navigation = new AbortController();
        return this.navigation.signal;
    }
    dispose() {
        this.navigation.abort();
    }
    toggleSidebar() {
        this.panels.toggleSidebar();
    }
    openRightbar(track, fullscreen) {
        this.panels.openRightbar(track, fullscreen);
    }
    closeRightbar() {
        this.panels.closeRightbar();
    }
}
