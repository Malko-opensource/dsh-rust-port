import { FIXED_GUIDE_KIND, guideEntryId } from './client-modules/packages/client/ui-sidebar-right/src/client/tabs/guide/guide-pins.js';
const MAX_DESCRIBED_ENTRIES = 4;
export function visibleGuideEntries(entries, unpinned) { return entries.filter(entry => entry.kind === FIXED_GUIDE_KIND || !unpinned.includes(guideEntryId(entry))); }
export function describeGuideEntries(visibleEntries) { return visibleEntries.length <= MAX_DESCRIBED_ENTRIES; }
export function openGuideEntry(tab, kind) {
    tab.actions.openTab(kind, { replaceTab: true });
    tab.actions.close();
}
