export function defaultSeed(tabs) {
    const [only, ...others] = tabs.guide();
    const single = only !== undefined && others.length === 0;
    const kind = single ? only.kind : GUIDE_KIND;
    const definition = tabs.get(kind);
    if (definition === undefined)
        throw new Error(`sidebarRight: default tab kind "${kind}" is not registered`);
    return { kind, title: definition.title(pageAddress(kind)) };
}
export const GUIDE_KIND = 'guide';
export function pageAddress(kind) {
    return `sidebar://${kind}`;
}
export function contentPrefix(kind) {
    return `${pageAddress(kind)}/content/`;
}
export function isContentTab(tab) {
    return tab.contentId.startsWith(contentPrefix(tab.kind));
}
