import { createGuidePins, FIXED_GUIDE_KIND, guideEntryId } from './client-modules/packages/client/ui-sidebar-right/src/client/tabs/guide/guide-pins.js';
import { GUIDE_ID } from './client-modules/packages/client/ui-sidebar-right/src/client/tabs/guide/definition.js';
import { tabInfoFactory } from './sidebar-tab-info.js';
import GuideBody from './GuideBody.svelte';
import GuideTitle from './GuideTitle.svelte';
const guideTabInfoFactory = (_standard, useTabInfo) => useTabInfo;
export const tabSeats = { 'sidebar.right.pane.tab': { kind: 'keyed', scope: 'session', inject: { hooks: { tabInfo: tabInfoFactory } } }, 'sidebar.right.pane.tab.title': { kind: 'keyed', scope: 'session', inject: { hooks: { tabInfo: tabInfoFactory } } } };
const NS = 'sidebarRight';
export function registerGuide(ctx, tabs) {
    const guidePins = createGuidePins();
    const guideInjected = {
        hooks: {
            shortcuts: ctx.shortcuts.catalog,
            guideEntries: { subscribe: listener => tabs.subscribe(listener), getSnapshot: () => tabs.guide() },
            entryPins: guidePins.unpinned,
            entryActions: {
                getSnapshot: () => ctx.slots.entriesOfSlot('sidebar.right.tab.guide.actions').length > 0,
                subscribe: listener => ctx.slots.subscribe('sidebar.right.tab.guide.actions', listener),
            },
        },
        setPinned: guidePins.setPinned,
    };
    const dropBody = ctx.slots.inject('sidebar.right.pane.tab', () => ctx.slots.register({
        name: 'sidebar.right.pane.tab',
        key: GUIDE_ID,
        locale: NS,
        children: {
            'sidebar.right.tab.guide.actions': { kind: 'list', scope: 'root' },
            'sidebar.right.tab.guide.entry': {
                kind: 'keyed', scope: 'session', inject: { hooks: { tabInfo: guideTabInfoFactory } },
            },
            'sidebar.right.tab.guide': {
                kind: 'chain', scope: 'session', inject: { hooks: { tabInfo: guideTabInfoFactory } },
            },
        },
        inject: () => guideInjected,
    }, GuideBody));
    try {
        const dropTitle = ctx.slots.inject('sidebar.right.pane.tab.title', () => ctx.slots.register({ name: 'sidebar.right.pane.tab.title', key: GUIDE_ID }, GuideTitle));
        return () => { dropTitle(); dropBody(); };
    }
    catch (error) {
        dropBody();
        throw error;
    }
}
export function guideChain(renderSlotChain, useTabInfo) { return renderSlotChain('sidebar.right.tab.guide', {}, { hookContext: useTabInfo }); }
export function guideCardSlot(renderSlot, entry, description, useTabInfo) {
    return renderSlot('sidebar.right.tab.guide.entry', {
        entryId: entry.id, kind: entry.kind, title: entry.title(),
        ...description === undefined ? {} : { description },
    }, { entryKey: entry.providerId, hookContext: useTabInfo });
}
export function guideActionsSlot(renderSlot, entries, onOpen, onPinnedChange, onDismiss) { return renderSlot('sidebar.right.tab.guide.actions', { entries, onOpen, onPinnedChange, onDismiss }); }
export function moreProps(t, entries, unpinned, open, setPinned) {
    return { label: t('tab.guide.more'), entries: entries.filter(entry => entry.kind !== FIXED_GUIDE_KIND)
            .map(entry => ({ id: guideEntryId(entry), label: entry.title(), pinned: !unpinned.includes(guideEntryId(entry)) })), onOpen: (id) => {
            const entry = entries.find(candidate => guideEntryId(candidate) === id);
            if (entry !== undefined)
                open(entry.kind);
        }, onPinnedChange: setPinned };
}
