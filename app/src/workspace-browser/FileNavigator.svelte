<script>
import {selectSessionDirectory} from "../client-modules/packages/api/session-controller/src/client/sessions/directories.js";
import {fileAddressFor} from "../ported/packages/util/workspace-path/src/index.ts";
import {defaultSearchPreferences} from "../ported/packages/client/ui-sidebar-files/src/client/search-rules.ts";
import {DEFAULT_NAVIGATOR_WIDTH} from "../client-modules/packages/client/ui-sidebar-files/src/client/store.js";
import {locateFile} from "../client-modules/packages/client/ui-sidebar-files/src/client/store.js";
import {navigatorGeometry} from "../client-modules/packages/client/ui-sidebar-files/src/client/store.js";
import {relativeFileOf} from "../client-modules/packages/client/ui-sidebar-files/src/client/store.js";
import {parentOf} from "../client-modules/packages/client/ui-sidebar-files/src/client/workspace-tree.js";
import {searchDirectories} from "../client-modules/packages/client/ui-sidebar-files/src/client/workspace-tree.js";
import {treeRootOf} from "../client-modules/packages/client/ui-sidebar-files/src/client/workspace-tree.js";
import {workspaceDirectories} from "../client-modules/packages/client/ui-sidebar-files/src/client/workspace-tree.js";
import {workspaceEntries} from "../client-modules/packages/client/ui-sidebar-files/src/client/workspace-tree.js";
import {RESIZE_STEP} from "./navigation.js";
import {moveAlongRows} from "./navigation.js";
import {navigatorMode} from "./navigation.js";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {controlRef} from "../primitives/control-dom.js";
import {nativeControlProps} from "../primitives/control-dom.js";
import {primaryClick} from "../primitives/control-dom.js";
import clsx from "clsx";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FilesBody.module.css";
import FactoryOutlet from "../FactoryOutlet.svelte";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconSearchOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconEyeOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconEyeOffOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconCloseOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import StateDot from "../primitives/StateDot.svelte";
import SearchFailure from "./SearchFailure.svelte";
import SearchNotes from "./SearchNotes.svelte";
import SearchSettings from "./SearchSettings.svelte";
let { useTabInfo, page, onOpen, sessionId, useSessions, useStore, actions, useRowWidth, useCanOpen, useSearchPreferences, attach, placeBeside, hold, toggle, scrolled, bodyDrawn, currentDrawn, navigatorDrawn, setQuery, toggleSearch, retrySearch, setSearchPreferences, searchDrawn, t, renderFactorySlot, useContextMenu, }=$props();
const composeAnchor=(events,own)=>({...own,...events(own)});
let { tab, panel } = $derived(useTabInfo());
let { getTriggerProps } = $derived(useContextMenu());
let paneId = $derived(panel.id);
let cwd = $derived(useSessions(sessions => selectSessionDirectory(sessions, sessionId)));
let paneState = $derived(useStore(store => store.byPane[paneId]));
let rowWidth = $derived(useRowWidth(paneId));
let canOpen = $derived(useCanOpen(check => check));
let open = $derived(page || paneState?.open === true);
let mode = $derived(navigatorMode(rowWidth));
let tree = $derived(paneState?.tree?.root === cwd ? paneState?.tree : undefined);
let preferences = $derived(useSearchPreferences(cwd ?? '') ?? defaultSearchPreferences());
let { showHidden } = $derived(preferences);
let query = $derived(paneState?.query ?? '');
let searchBarOpen = $derived(!page || paneState?.searchBarOpen === true);
let search = $derived(paneState?.search);
let pending = $derived(search?.pending === true);
let result = $derived(search?.result);
let found = $derived(result?.kind === 'found' ? result : undefined);
let dragging = $state.raw(untrack(() => false));
function setDragging(next){dragging=typeof next==="function"?next(dragging):next;}
let draft = $state.raw(untrack(() => undefined));
function setDraft(next){draft=typeof next==="function"?next(draft):next;}
let settings = $derived(draft !== undefined);
const drag = popupRef(untrack(() => undefined));
const input = popupRef(untrack(() => null));
const trigger = popupRef(untrack(() => null));
let navigatorRef = $derived.by(() => { void (navigatorDrawn); void (paneId); void (page); return untrack(() => ((navigatorDrawn, paneId, page) => (element) => { navigatorDrawn(paneId, element, !page); })(navigatorDrawn, paneId, page)); });
let resultsShown = $derived(search !== undefined);
let bodyRef = $derived.by(() => { void (bodyDrawn); void (paneId); void (tab.contentId); void (resultsShown); return untrack(() => ((bodyDrawn, paneId, tab) => (body) => { bodyDrawn(paneId, tab.contentId, body); })(bodyDrawn, paneId, tab)); });
let inputRef = $derived.by(() => { void (searchDrawn); void (paneId); return untrack(() => ((input, searchDrawn, paneId) => (element) => {
        input.current = element;
        searchDrawn(paneId, element);
    })(input, searchDrawn, paneId)); });
let currentRef = $derived.by(() => { void (currentDrawn); void (paneId); return untrack(() => ((currentDrawn, paneId) => (row) => { currentDrawn(paneId, row); })(currentDrawn, paneId)); });
let effectInput31_0 = $derived(attach);
let effectInput32_1 = $derived(paneId);
let effectInput33_2 = $derived(tab.id);
let effectInput34_3 = $derived(tab.signal);
$effect(() => { void effectInput31_0; void effectInput32_1; void effectInput33_2; void effectInput34_3; return untrack(() => (((attach, paneId, tab) => () => attach(paneId, tab.id, tab.signal))(attach, paneId, tab))()); });
let effectInput36_0 = $derived(page);
let effectInput37_1 = $derived(cwd);
let effectInput38_2 = $derived(placeBeside);
let effectInput39_3 = $derived(tab.id);
$effect(() => { void effectInput36_0; void effectInput37_1; void effectInput38_2; void effectInput39_3; return untrack(() => (((page, cwd, placeBeside, tab) => () => page || cwd === undefined ? undefined : placeBeside(tab.id))(page, cwd, placeBeside, tab))()); });
let effectInput41_0 = $derived(cwd);
let effectInput42_1 = $derived(open);
let effectInput43_2 = $derived(paneId);
let effectInput44_3 = $derived(hold);
$effect(() => { void effectInput41_0; void effectInput42_1; void effectInput43_2; void effectInput44_3; return untrack(() => (((cwd, open, hold, paneId) => () => cwd === undefined || !open ? undefined : hold(paneId, cwd))(cwd, open, hold, paneId))()); });
let relativePath = $derived(tree === undefined ? undefined : relativeFileOf(tab.contentId, sessionId, tree.root));
let location = $derived.by(() => { void (tree); void (relativePath); return untrack(() => (((tree, relativePath) => () => tree === undefined || relativePath === undefined ? undefined : locateFile(tree, relativePath))(tree, relativePath))()); });
let root = $derived(tree?.root);
let levels = $derived(tree?.levels);
let expanded = $derived(tree?.expanded);
let entries = $derived.by(() => { void (levels); void (showHidden); return untrack(() => (((levels, showHidden) => () => levels === undefined ? undefined : workspaceEntries(levels, showHidden))(levels, showHidden))()); });
let directories = $derived.by(() => { void (root); void (levels); void (expanded); void (t); void (showHidden); return untrack(() => (((root, levels, expanded, t, showHidden) => () => root === undefined || levels === undefined || expanded === undefined
        ? undefined
        : workspaceDirectories({ root, levels, expanded }, t, showHidden))(root, levels, expanded, t, showHidden))()); });
let resultTree = $derived(found !== undefined && found.count > 0 ? found.tree : undefined);
let resultCurrent = $derived.by(() => { void (resultTree); void (relativePath); return untrack(() => (((resultTree, relativePath) => () => resultTree === undefined || relativePath === undefined ? undefined : locateFile(resultTree, relativePath).current)(resultTree, relativePath))()); });
let resultEntries = $derived.by(() => { void (resultTree); void (showHidden); return untrack(() => (((resultTree, showHidden) => () => resultTree === undefined ? undefined : workspaceEntries(resultTree.levels, showHidden))(resultTree, showHidden))()); });
let resultDirectories = $derived.by(() => { void (resultTree); return untrack(() => (((resultTree) => () => resultTree === undefined ? undefined : searchDirectories(resultTree))(resultTree))()); });
let view = $derived.by(() => { void (tree); void (paneId); void (sessionId); void (toggle); void (canOpen); void (onOpen); void (getTriggerProps); return untrack(() => (((tree, toggle, paneId, onOpen, sessionId, canOpen, getTriggerProps) => () => {
        if (tree === undefined)
            return undefined;
        return {
            root: treeRootOf(tree.root),
            expanded: tree.expanded,
            onToggle: (entry) => { toggle(paneId, parentOf(tree, entry.path), entry.path, tree.expanded); },
            onOpen: (entry) => { onOpen(fileAddressFor(sessionId, tree.root, entry.path)); },
            canOpen: (entry) => canOpen(fileAddressFor(sessionId, tree.root, entry.path)),
            rowTriggerProps: (entry, kind) => getTriggerProps(kind === 'directory'
                ? { kind, value: { sessionId, path: entry.path } }
                : { kind, value: { sessionId, path: entry.path, paneId } }),
        };
    })(tree, toggle, paneId, onOpen, sessionId, canOpen, getTriggerProps))()); });
let resultView = $derived.by(() => { void (view); void (resultTree); void (toggleSearch); void (paneId); return untrack(() => (((view, resultTree, toggleSearch, paneId) => () => view === undefined || resultTree === undefined ? undefined : {
        ...view,
        expanded: resultTree.expanded,
        onToggle: (entry) => { toggleSearch(paneId, entry.path); },
    })(view, resultTree, toggleSearch, paneId))()); });
let closeSettings = $derived.by(() => { void (cwd); void (preferences.rules); void (setSearchPreferences); return untrack(() => ((setDraft, trigger, cwd, preferences, setSearchPreferences) => (rules, refocus) => {
        setDraft(undefined);
        if (refocus)
            trigger.current?.focus();
        if (cwd !== undefined && rules !== preferences.rules)
            setSearchPreferences(cwd, { rules });
    })(setDraft, trigger, cwd, preferences, setSearchPreferences)); });
let geometry = $derived(navigatorGeometry(rowWidth, paneState?.width ?? DEFAULT_NAVIGATOR_WIDTH));
let shown = $derived(page ? undefined : mode);
let clamp = $derived((next) => Math.min(Math.max(next, geometry.minimum), geometry.maximum));
let clear = $derived(() => {
        setQuery(paneId, cwd, '');
        input.current?.focus();
    });
</script>
{#if cwd === undefined || !open}{:else}<!-- svelte-ignore a11y_no_noninteractive_element_interactions (Arrow and Escape events bubble from the tree controls.) -->
<aside {@attach controlRef(navigatorRef)} class={clsx(css.navigator, shown === undefined ? css.wholePage : css[shown], dragging && css.dragging)} style={nativeControlProps({style:page ? undefined : { '--files-navigator-width': `${geometry.width}px` }}).style} aria-label={t('guide.title')} data-files-navigator={paneId} data-files-navigator-mode={shown} data-files-state={"tree"} data-files-root={cwd} onkeydown={(event) => {
            moveAlongRows(event);
            if (event.key !== 'Escape' || event.defaultPrevented || event.isComposing || query === '')
                return;
            event.preventDefault();
            event.stopPropagation();
            if (!searchBarOpen)
                event.currentTarget.querySelector('[data-files-body]')?.focus();
            clear();
        }}>{#if shown !== undefined && shown !== 'fill'}<!-- svelte-ignore a11y_no_noninteractive_tabindex (The separator owns keyboard resizing.) -->
<div class={css.separator} role={"separator"} aria-orientation={"vertical"} aria-label={t('navigator.resize')} aria-valuemin={geometry.minimum} aria-valuemax={geometry.maximum} aria-valuenow={geometry.width} tabindex={0} data-files-navigator-resize={true} onkeydown={(event) => {
                const next = event.key === 'ArrowLeft' ? geometry.width + RESIZE_STEP
                    : event.key === 'ArrowRight' ? geometry.width - RESIZE_STEP
                        : event.key === 'Home' ? geometry.minimum
                            : event.key === 'End' ? geometry.maximum
                                : undefined;
                if (next === undefined)
                    return;
                event.preventDefault();
                actions.resized(paneId, clamp(next));
            }} onpointerdown={(event) => {
                if (event.button !== 0)
                    return;
                event.preventDefault();
                event.currentTarget.setPointerCapture(event.pointerId);
                drag.current = { x: event.clientX, width: geometry.width };
                setDragging(true);
            }} onpointermove={(event) => {
                const origin = drag.current;
                if (origin === undefined)
                    return;
                actions.resized(paneId, clamp(origin.width + origin.x - event.clientX));
            }} onpointerup={(event) => {
                event.currentTarget.releasePointerCapture(event.pointerId);
            }} onlostpointercapture={() => {
                drag.current = undefined;
                setDragging(false);
            }}></div>{/if}{#if searchBarOpen}<div class={css.searchBar}><div class={css.searchField}><Tooltip label={t('search.settings')} side={"bottom"} portal={true}>{#snippet children(attach,anchorEvents)}<button bind:this={trigger.current} type={"button"} class={clsx(css.tool, css.searchTool)} aria-label={t('search.settings')} aria-haspopup={"dialog"} aria-expanded={settings} data-files-search-settings-toggle={true} use:attach {...composeAnchor(anchorEvents,{"onmousedown": (event) => { if (settings)
            event.preventDefault(); }, "onclick": primaryClick(() => {
                if (draft === undefined)
                    setDraft(preferences.rules);
                else
                    closeSettings(draft, true);
            })})}><IconSearchOutlineRegular></IconSearchOutlineRegular></button>{/snippet}</Tooltip><input {@attach controlRef(inputRef)} class={css.searchInput} type={"search"} value={query} placeholder={t('search.placeholder')} aria-label={t('search.placeholder')} autocomplete={"off"} spellcheck={false} data-files-search={true} oninput={(event) => { setQuery(paneId, cwd, event.target.value); }}><Tooltip label={t('search.showHidden')} side={"bottom"} portal={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={clsx(css.tool, css.searchTool)} aria-pressed={preferences.showHidden} aria-label={t('search.showHidden')} data-files-show-hidden={true} use:attach {...anchorEvents({"onclick": primaryClick(() => { setSearchPreferences(cwd, { showHidden: !preferences.showHidden }); })})}>{#if preferences.showHidden}<IconEyeOutlineRegular></IconEyeOutlineRegular>{:else}<IconEyeOffOutlineRegular></IconEyeOffOutlineRegular>{/if}</button>{/snippet}</Tooltip>{#if query !== ''}<Tooltip label={t('search.clear')} side={"bottom"} portal={true}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={clsx(css.tool, css.searchTool)} aria-label={t('search.clear')} data-files-search-clear={true} use:attach {...anchorEvents({"onclick": primaryClick(clear)})}><IconCloseOutlineRegular></IconCloseOutlineRegular></button>{/snippet}</Tooltip>{/if}</div></div>{/if}<p class={clsx(css.searchStatus, search === undefined && css.searchStatusIdle)} aria-live={"polite"} data-files-search-status={true}>{#if found !== undefined}<span class={css.searchStatusLine}>{t('search.results', { count: String(found.count) })}</span>{/if}{#if pending}<StateDot state={"ongoing"} size={12} className={css.searchSpinner}></StateDot>{/if}</p><div {@attach controlRef(bodyRef)} class={css.body} tabindex="-1" data-files-body={true} data-files-view={resultsShown ? 'search' : 'tree'} aria-busy={pending} onscroll={(event) => { scrolled(paneId, event.currentTarget.scrollTop); }}>{#if view === undefined || entries === undefined || directories === undefined}<p class={css.note} data-files-row={"loading"}>{t('loading')}</p>{:else}{#if search !== undefined}{#if result?.kind === 'failed'}<SearchFailure failure={result.failure} onRetry={() => { retrySearch(paneId); }} t={t}></SearchFailure>{:else}{#if found !== undefined}{#if resultView !== undefined && resultEntries !== undefined && resultDirectories !== undefined}<FactoryOutlet request={renderFactorySlot('sidebar.files.tree', {
                                ...resultView, entries: resultEntries, directories: resultDirectories, highlight: found.query,
                                current: resultCurrent, currentRef,
                            })}/>{/if}<SearchNotes result={found} t={t}></SearchNotes>{/if}{/if}{:else}<FactoryOutlet request={renderFactorySlot('sidebar.files.tree', { ...view, entries, directories, current: location?.current, currentRef })}/>{/if}{/if}</div>{#if searchBarOpen && draft !== undefined}<SearchSettings rules={draft} trigger={trigger} onChange={setDraft} respectGitignore={preferences.respectGitignore} onRespectGitignore={(respectGitignore) => { setSearchPreferences(cwd, { respectGitignore }); }} onClose={(refocus) => { closeSettings(draft, refocus); }} t={t}></SearchSettings>{/if}</aside>{/if}
