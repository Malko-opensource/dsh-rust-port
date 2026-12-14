export const DEFAULT_VIEW_ID = 'chat';
export const TRAJECTORY_VIEW_ID = 'trajectory';
export function resolveActiveView(tabs, selectedId) {
    const selected = selectedId === null ? undefined : tabs.find(view => view.id === selectedId);
    return selected ?? tabs.find(view => view.id === DEFAULT_VIEW_ID);
}
