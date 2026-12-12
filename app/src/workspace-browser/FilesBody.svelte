<script>
import {FilesBodyStatusMarkup} from "../projected-ui/packages/client/ui-sidebar-files/src/client/FilesBody/mounted.js";
import {selectSessionDirectory} from "../client-modules/packages/api/session-controller/src/client/sessions/directories.js";
import {untrack} from "svelte";
import {primaryClick} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FilesBody.module.css";
import ForwardSlot from "../ForwardSlot.svelte";
import FactoryOutlet from "../FactoryOutlet.svelte";
import PathLabel from "../documents/PathLabel.svelte";
import {IconPauseOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconPlayOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconRefreshOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconSearchOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
let props=$props();
let { useTabInfo, sessionId, useSessions, useStore, actions, refresh, focus, placeBeside, setAutoRefresh, renderSlot, renderFactorySlot, t, useContextMenu, } = $derived(props);
let { tab, panel } = $derived(useTabInfo());
let { getTriggerProps } = $derived(useContextMenu());
let onOpen = $derived.by(() => { void (tab.actions); void (panel.id); void (panel.isFloating); return untrack(() => ((panel, tab) => (address) => {
        if (panel.isFloating)
            tab.actions.openResource(address);
        else
            tab.actions.openResource(address, { paneId: panel.id });
    })(panel, tab)); });
let effectInput4_0 = $derived(tab.actions);
let effectInput5_1 = $derived(panel.id);
let effectInput6_2 = $derived(refresh);
$effect(() => { void effectInput4_0; void effectInput5_1; void effectInput6_2; return untrack(() => (((tab, refresh, panel) => () => tab.actions.bindCommands({ refresh: () => { refresh(panel.id); } }))(tab, refresh, panel))()); });
let cwd = $derived(useSessions(sessions => selectSessionDirectory(sessions, sessionId)));
let autoRefresh = $derived(useStore((store) => {
        const tree = store.byPane[panel.id]?.tree;
        return tree?.root === cwd ? tree?.autoRefresh : undefined;
    }));
let searchBarOpen = $derived(useStore(store => store.byPane[panel.id]?.searchBarOpen) === true);
let effectInput11_0 = $derived(cwd);
let effectInput12_1 = $derived(placeBeside);
let effectInput13_2 = $derived(tab.id);
$effect(() => { void effectInput11_0; void effectInput12_1; void effectInput13_2; return untrack(() => (((cwd, placeBeside, tab) => () => cwd === undefined ? undefined : placeBeside(tab.id))(cwd, placeBeside, tab))()); });
let automatic = $derived(autoRefresh ?? true);
</script>
{#snippet navigator()}<FactoryOutlet request={renderFactorySlot('sidebar.files.navigator', { useTabInfo, page: true, onOpen })}/>{/snippet}
{#if cwd === undefined}<FilesBodyStatusMarkup value0={t('noWorkspace')}/>{:else}<div class={css.page} data-files-page={true}><div class={css.header}><PathLabel path={cwd} className={css.path} data-files-path={true} {...getTriggerProps({ kind: 'directory', value: { sessionId, path: cwd } })}></PathLabel><span hidden={true}><button type={"button"} class={css.tool} aria-label={t('autoRefresh')} aria-pressed={automatic} disabled={autoRefresh === undefined} data-files-auto-refresh={true} title={t(automatic ? 'autoRefresh.disable' : 'autoRefresh.enable')} onclick={primaryClick(() => { setAutoRefresh(panel.id, !automatic); })}>{#if automatic}<IconPauseOutlineRegular></IconPauseOutlineRegular>{:else}<IconPlayOutlineRegular></IconPlayOutlineRegular>{/if}</button></span><Tooltip label={t('reload')} shortcutKeys={tab.refreshShortcut?.keys} side={"bottom"} delayMs={500}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-label={t('reload')} aria-keyshortcuts={tab.refreshShortcut?.aria} data-files-reload={true} use:attach {...anchorEvents({"onclick": primaryClick(() => { refresh(panel.id); })})}><IconRefreshOutlineRegular></IconRefreshOutlineRegular></button>{/snippet}</Tooltip><Tooltip label={t('search.placeholder')} side={"bottom"} delayMs={500}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-label={t('search.placeholder')} aria-expanded={searchBarOpen} data-files-search-toggle={true} use:attach {...anchorEvents({"onclick": primaryClick((event) => {
            if (searchBarOpen) {
                event.currentTarget.focus();
                actions.searchBarShown(panel.id, false);
            }
            else
                focus(panel.id);
        })})}><IconSearchOutlineRegular></IconSearchOutlineRegular></button>{/snippet}</Tooltip><div class={css.externalActions}><ForwardSlot request={renderSlot('sidebar.right.tab.files.actions', { absolutePath: cwd })}/></div></div><div class={css.content} data-files-content={true}>{@render navigator()}</div></div>{/if}
