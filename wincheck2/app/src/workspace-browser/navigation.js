import {PUSH_FROM} from "../client-modules/packages/client/ui-sidebar-files/src/client/store.js";
import {FILL_BELOW} from "../ported/packages/client/ui-sidebar-files/src/client/navigator-layout.ts";
export const RESIZE_STEP = 20;
export function navigatorMode(rowWidth) {
    if (rowWidth === undefined)
        return 'overlay';
    return rowWidth >= PUSH_FROM ? 'push' : rowWidth >= FILL_BELOW ? 'overlay' : 'fill';
}
export function emptyHint(result) {
    const { hiddenLeftOut: hidden, excluded, ignored } = result;
    if (hidden && excluded)
        return ignored ? 'search.emptyHint.all' : 'search.emptyHint.both';
    if (hidden)
        return ignored ? 'search.emptyHint.hiddenIgnored' : 'search.emptyHint.hidden';
    if (excluded)
        return ignored ? 'search.emptyHint.excludedIgnored' : 'search.emptyHint.excluded';
    return ignored ? 'search.emptyHint.ignored' : undefined;
}
export function moveAlongRows(event) {
    if (event.defaultPrevented || event.isComposing)
        return;
    if ((event.key !== 'ArrowDown' && event.key !== 'ArrowUp') || event.altKey || event.ctrlKey || event.metaKey || event.shiftKey)
        return;
    const stops = [...event.currentTarget.querySelectorAll('[data-files-search], [data-files-body] [data-files-path] > div > button')];
    const at = stops.findIndex(stop => stop === event.target);
    const next = at === -1 ? undefined : stops[at + (event.key === 'ArrowDown' ? 1 : -1)];
    if (next === undefined)
        return;
    event.preventDefault();
    next.focus();
}
