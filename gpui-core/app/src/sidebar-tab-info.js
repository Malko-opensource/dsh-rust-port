import { findTabPane } from "./client-modules/packages/client/ui-dockkit/src/client/index.js";
export const tabInfoFactory = (standard, context) => {
    const { sessionId } = standard;
    const { tabId, title, fullscreen, active, signal, actions, useStore, useTabNavigation, shortcuts } = context;
    return function useTabInfo() {
        const layout = useStore(state => state.bySession[sessionId]?.layout);
        const navigation = useTabNavigation(tabId);
        return (() => {
            const tab = layout?.tabs[tabId];
            if (layout === undefined || tab === undefined || navigation === undefined) {
                throw new Error(`sidebarRight: tab "${tabId}" is not committed in session "${sessionId}"`);
            }
            const pane = findTabPane(layout, tabId);
            return {
                sidebar: { expanded: layout.expanded, fullscreen },
                panel: { id: pane.id, isFloating: pane.host === 'float' },
                tab: {
                    ...tab,
                    visible: active && (pane.host === 'float' || (layout.expanded && (title || pane.activeTabId === tabId))),
                    navigation,
                    signal,
                    actions,
                    refreshShortcut: shortcuts.find(row => row.id === 'page.refresh'),
                },
            };
        })();
    };
};
