<script module>
export { linesOf, loadedPages, lastLineLoaded, scrollToLine } from "./lines.js";
</script>
<script>
import ForwardSlot from "../ForwardSlot.svelte";
import PreviewFrame from "./PreviewFrame.svelte";
import LoadingIndicator from "./LoadingIndicator.svelte";
import FileTypeIcon from "../primitives/FileTypeIcon.svelte";
import {IconRefreshOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import Menu from "../primitives/Menu.svelte";
import Tooltip from "../primitives/Tooltip.svelte";
import {IconNowrapFillRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconWrapFillRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconPauseOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconPlayOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {classifyFileType} from "../ported/packages/client/ui-primitives/src/client/file-classification.js";
import {pathPartsOf} from "../ported/packages/util/workspace-path/src/index.ts";
import {hostFileOf} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/rpc.js";
import {failureLine} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/failure-line.js";
import {emptyFailureRecourse} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/failure-line.js";
import {matchingDocumentPreviews} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/document/registry.ts";
import {binaryDocumentPath} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/document/registry.ts";
import {unviewableBinaryPath} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/document/unviewable.ts";
import {PLAIN_BODY_ID} from "./text-plugin.js";
import {loadedPages} from "./lines.js";
import {lastLineLoaded} from "./lines.js";
import {scrollToLine} from "./lines.js";
import {markLine} from "./lines.js";
import {clearLineMark} from "./lines.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
import clsx from "clsx";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {controlRef} from "../primitives/control-dom.js";
import {primaryClick} from "../primitives/control-dom.js";
let { useTabInfo, useResource, useStore, actions, loadPage, reloadPages, loadAll, reloadAll, prepareRenderer, useDocumentPreviews, renderSlot, renderFactorySlot, t, addResource, setResources, useContextMenu, sessionId, } = $props();
let { tab, panel } = $derived(useTabInfo());
let { getTriggerProps } = $derived(useContextMenu());
let { navigation, signal } = $derived(tab);
let meta = $derived(useResource(tab.contentId));
let canRead = $derived(meta.status !== 'none');
let file = $derived.by(() => { void (tab.contentId); return untrack(() => (((tab) => () => hostFileOf(tab.contentId))(tab))()); });
let state = $derived(useStore(s => s.byTab[tab.id]));
let definitions = $derived(useDocumentPreviews(value => value));
let unviewable = $derived.by(() => { void (file.path); return untrack(() => (((file) => () => unviewableBinaryPath(file.path))(file))()); });
let candidates = $derived.by(() => { void (definitions); void (file.path); void (unviewable); return untrack(() => (((definitions, file, unviewable) => () => {
        const matched = matchingDocumentPreviews(definitions, file.path);
        if (matched.length > 0 && binaryDocumentPath(definitions, file.path))
            return matched;
        if (matched.length === 0 && unviewable)
            return matched;
        const fallback = definitions.find(definition => definition.id === PLAIN_BODY_ID);
        return fallback === undefined ? matched : [...matched, fallback];
    })(definitions, file, unviewable))()); });
let selected = $derived(candidates.find(candidate => candidate.id === state?.rendererId) ?? candidates[0]);
let mode = $derived(selected?.loading);
let contentRendererId = $derived(mode === 'renderer' ? selected?.id : undefined);
let current = $derived((state?.mode ?? 'text-pages') === mode && state?.contentRendererId === contentRendererId ? state : undefined);
let add = $derived.by(() => { void (addResource); void (tab.id); void (signal); return untrack(() => ((addResource, tab, signal) => (address) => {
        addResource(tab.id, address, signal);
    })(addResource, tab, signal)); });
let set = $derived.by(() => { void (setResources); void (tab.id); void (tab.contentId); void (signal); return untrack(() => ((setResources, tab, signal) => (addresses) => {
        setResources(tab.id, [tab.contentId, ...addresses], signal);
    })(setResources, tab, signal)); });
let effectInput16_0 = $derived(set);
let effectInput17_1 = $derived(selected?.id);
$effect(() => { void effectInput16_0; void effectInput17_1; return untrack(() => (((set) => () => {
        set([]);
    })(set))()); });
const bodyRef = popupRef(untrack(() => null));
const scrollportRef = popupRef(untrack(() => null));
const storedScrollTopRef = {get current(){return state?.scrollTop ?? 0;}};
let menuOpen = $state.raw(untrack(() => false));
function setMenuOpen(next){menuOpen=typeof next==="function"?next(menuOpen):next;}
let absolutePath = $derived(meta.value?.absolutePath ?? current?.complete?.absolutePath);
let displayPath = $derived(absolutePath ?? file.path);
let fileOwner = $derived(absolutePath === undefined ? undefined : { absolutePath });
let line = $derived(navigation.params !== undefined && 'line' in navigation.params ? navigation.params.line : undefined);
let pages = $derived(current?.pages);
let loaded = $derived.by(() => { void (pages); return untrack(() => (((pages) => () => loadedPages(pages ?? {}))(pages))()); });
let loadedThrough = $derived(lastLineLoaded(loaded));
let hasContent = $derived(mode === 'renderer' ? current?.version !== undefined : loaded.length > 0 || current?.complete !== undefined);
let bindBody = $derived.by(() => {  return untrack(() => ((bodyRef, scrollportRef) => (body) => {
        const previous = bodyRef.current;
        bodyRef.current = body;
        if (scrollportRef.current === null || scrollportRef.current === previous)
            scrollportRef.current = body;
    })(bodyRef, scrollportRef)); });
let bindScrollport = $derived.by(() => {  return untrack(() => ((bodyRef, scrollportRef, storedScrollTopRef) => (scrollport) => {
        const next = scrollport ?? bodyRef.current;
        scrollportRef.current = next;
        if (next !== null)
            next.scrollTop = storedScrollTopRef.current;
    })(bodyRef, scrollportRef, storedScrollTopRef)); });
let started = $derived(current !== undefined);
let effectInput35_0 = $derived(started);
let effectInput36_1 = $derived(tab.id);
let effectInput37_2 = $derived(file);
let effectInput38_3 = $derived(signal);
let effectInput39_4 = $derived(loadPage);
let effectInput40_5 = $derived(loadAll);
let effectInput41_6 = $derived(prepareRenderer);
let effectInput42_7 = $derived(canRead);
let effectInput43_8 = $derived(mode);
let effectInput44_9 = $derived(selected);
let effectInput45_10 = $derived(meta.value?.version);
$effect(() => { void effectInput35_0; void effectInput36_1; void effectInput37_2; void effectInput38_3; void effectInput39_4; void effectInput40_5; void effectInput41_6; void effectInput42_7; void effectInput43_8; void effectInput44_9; void effectInput45_10; return untrack(() => (((started, canRead, mode, selected, loadPage, tab, file, signal, meta, loadAll, prepareRenderer) => () => {
        if (started || !canRead || mode === undefined || selected === undefined)
            return;
        if (mode === 'text-pages')
            loadPage(tab.id, file, 1, signal, meta.value?.version);
        else if (mode === 'bytes-complete')
            loadAll(tab.id, file, signal, meta.value?.version);
        else
            prepareRenderer(tab.id, signal, selected.id, meta.value?.version);
    })(started, canRead, mode, selected, loadPage, tab, file, signal, meta, loadAll, prepareRenderer))()); });
let effectInput47_0 = $derived(hasContent);
let effectInput48_1 = $derived(selected?.id);
let effectInput49_2 = $derived(pages);
let effectInput50_3 = $derived(current?.revision);
$effect(() => { void effectInput47_0; void effectInput48_1; void effectInput49_2; void effectInput50_3; return untrack(() => (((scrollportRef, hasContent, state, mode, line, current, navigation, canRead, loadPage, tab, file, loadedThrough, signal, meta) => () => {
        const body = scrollportRef.current;
        if (!hasContent || body === null || state === undefined)
            return;
        if (mode === 'text-pages' && line !== undefined && current?.revision !== navigation.revision)
            return;
        body.scrollTop = Math.max(body.scrollTop, state.scrollTop);
        if (mode === 'text-pages' && body.scrollTop + 1 < state.scrollTop && current !== undefined
            && !current.eof && !current.loading && current.failure === undefined && canRead) {
            loadPage(tab.id, file, loadedThrough + 1, signal, meta.value?.version);
        }
    })(scrollportRef, hasContent, state, mode, line, current, navigation, canRead, loadPage, tab, file, loadedThrough, signal, meta))()); });
let effectInput52_0 = $derived(navigation.revision);
let effectInput53_1 = $derived(line);
let effectInput54_2 = $derived(loadedThrough);
let effectInput55_3 = $derived(current?.eof);
let effectInput56_4 = $derived(current?.loading);
let effectInput57_5 = $derived(current?.failure);
let effectInput58_6 = $derived(started);
let effectInput59_7 = $derived(selected?.id);
let effectInput60_8 = $derived(mode);
let effectInput61_9 = $derived(file);
let effectInput62_10 = $derived(canRead);
let effectInput63_11 = $derived(meta.value?.version);
$effect(() => { void effectInput52_0; void effectInput53_1; void effectInput54_2; void effectInput55_3; void effectInput56_4; void effectInput57_5; void effectInput58_6; void effectInput59_7; void effectInput60_8; void effectInput61_9; void effectInput62_10; void effectInput63_11; return untrack(() => (((scrollportRef, current, navigation, line, mode, selected, actions, tab, loadedThrough, canRead, loadPage, file, signal, meta) => () => {
        const body = scrollportRef.current;
        if (current === undefined || body === null || current.revision === navigation.revision)
            return;
        if (line === undefined || mode !== 'text-pages' || selected?.sourceLines !== true) {
            actions.navigated(tab.id, navigation.revision);
            return;
        }
        if (line > loadedThrough && !current.eof) {
            if (!current.loading && current.failure === undefined && canRead) {
                loadPage(tab.id, file, loadedThrough + 1, signal, meta.value?.version);
            }
            return;
        }
        const row = scrollToLine(body, line);
        if (row === undefined && line <= loadedThrough)
            return;
        if (row !== undefined)
            markLine(body, row, line);
        actions.navigated(tab.id, navigation.revision);
        actions.scrolled(tab.id, body.scrollTop);
    })(scrollportRef, current, navigation, line, mode, selected, actions, tab, loadedThrough, canRead, loadPage, file, signal, meta))()); });
let rendererReload = $derived.by(() => { void (canRead); void (prepareRenderer); void (tab.id); void (signal); void (selected?.id); void (meta.value?.version); return untrack(() => ((canRead, selected, prepareRenderer, tab, signal, meta) => () => {
        if (canRead && selected !== undefined)
            prepareRenderer(tab.id, signal, selected.id, meta.value?.version, true);
    })(canRead, selected, prepareRenderer, tab, signal, meta)); });
let observedVersion = $derived(meta.value?.version);
let changed = $derived((current?.version !== undefined && observedVersion !== undefined
        && observedVersion !== current.version && observedVersion !== current.observedVersion)
        || state?.resourcesDirty === true);
let reload = $derived.by(() => { void (canRead); void (mode); void (reloadPages); void (reloadAll); void (rendererReload); void (tab.id); void (file); void (signal); void (observedVersion); return untrack(() => ((canRead, mode, reloadPages, tab, file, signal, observedVersion, reloadAll, rendererReload) => () => {
        if (!canRead)
            return;
        if (mode === 'text-pages')
            reloadPages(tab.id, file, signal, observedVersion);
        else if (mode === 'bytes-complete')
            reloadAll(tab.id, file, signal, observedVersion);
        else
            rendererReload();
    })(canRead, mode, reloadPages, tab, file, signal, observedVersion, reloadAll, rendererReload)); });
let effectInput69_0 = $derived(tab.actions);
let effectInput70_1 = $derived(reload);
$effect(() => { void effectInput69_0; void effectInput70_1; return untrack(() => (((tab, reload) => () => tab.actions.bindCommands({ refresh: reload }))(tab, reload))()); });
let effectInput72_0 = $derived(state?.autoRefresh);
let effectInput73_1 = $derived(changed);
let effectInput74_2 = $derived(current?.loading);
let effectInput75_3 = $derived(meta.status);
let effectInput76_4 = $derived(reload);
$effect(() => { void effectInput72_0; void effectInput73_1; void effectInput74_2; void effectInput75_3; void effectInput76_4; return untrack(() => (((state, changed, current, meta, reload) => () => {
        if (state?.autoRefresh && changed && current !== undefined && !current.loading && meta.status === 'live')
            reload();
    })(state, changed, current, meta, reload))()); });
let content = $derived.by(() => { void (mode); void (loaded); void (current?.complete); void (current?.eof); void (current?.loadRevision); void (rendererReload); void (actions); void (tab.id); return untrack(() => (((mode, current, rendererReload, actions, tab, loaded) => () => {
        if (mode === 'renderer') {
            if (current === undefined)
                return undefined;
            const revision = current.loadRevision;
            return { kind: 'renderer', revision, reload: rendererReload,
                failed: () => { actions.rendererFailed(tab.id, revision); },
                loaded: (version) => { actions.rendered(tab.id, revision, version); } };
        }
        if (mode === 'bytes-complete') {
            return current?.complete === undefined ? undefined : {
                kind: 'bytes', data: current.complete.data,
            };
        }
        if (current === undefined || loaded.length === 0)
            return undefined;
        return { kind: 'text', pages: loaded, text: loaded.filter(page => page.lines > 0).map(page => page.text).join('\n'), eof: current.eof };
    })(mode, current, rendererReload, actions, tab, loaded))()); });
let frame = $derived({
        path: displayPath,
        pathTrigger: getTriggerProps({ kind: 'file', value: { sessionId, path: displayPath, paneId: panel.id, ...(line === undefined ? {} : { line }) } }),
        useTabInfo,
        renderFactorySlot,
    });
let next = $derived(loadedThrough + 1);
let { name } = $derived(pathPartsOf(displayPath));
let loadNext = $derived(() => {
        if (!canRead || current?.loading || current?.eof)
            return;
        loadPage(tab.id, file, next, signal, meta.value?.version);
    });
let view = $derived(selected === undefined && unviewable ? "unsupported" : state === undefined || selected === undefined ? "loading" : "text");
</script>

<PreviewFrame {...frame} data-textpreview-state={view} data-textpreview-url={view==="loading"?undefined:tab.contentId} data-document-preview={view==="text"?selected.id:undefined}>
{#snippet handoff()}{#if fileOwner!==undefined}<ForwardSlot request={renderSlot("sidebar.right.tab.document.actions",fileOwner)}/>{/if}{/snippet}
{#snippet banner()}{#if view==="text"}{#if meta.failure !== undefined && hasContent}<p class={css.changed} data-textpreview-meta-failed={meta.failure.code}><span>{failureLine(t, meta.failure)}</span><button type={"button"} class={css.action} data-textpreview-reload-now={true} onclick={primaryClick(reload)}>{t('reloadNow')}</button></p>{:else}{#if changed}<p class={css.changed} data-textpreview-changed={true}><span>{t('changed')}</span><button type={"button"} class={css.action} data-textpreview-reload-now={true} onclick={primaryClick(reload)}>{t('reloadNow')}</button></p>{/if}{/if}{/if}{/snippet}
{#snippet tools()}{#if view==="text"}{#if candidates.length > 1}<Menu open={menuOpen} items={candidates.map(candidate => ({ id: candidate.id, label: candidate.title() }))} selectedId={selected.id} onSelect={(id) => { actions.selected(tab.id, id); setMenuOpen(false); }} onClose={() => { setMenuOpen(false); }} align={"end"} portal={true} dense={true}>{#snippet anchor()}<button type={"button"} class={clsx(css.tool, css.viewerTool)} aria-label={t('openWith')} title={selected.title()} data-document-viewer-menu={true} onclick={primaryClick(() => { setMenuOpen(value => !value); })}>{selected.title()}</button>{/snippet}</Menu>{/if}{#if selected.wrap === true}<Tooltip label={t(state.wrap ? 'wrap.disable' : 'wrap.enable')} side={"bottom"} delayMs={500}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-pressed={state.wrap} aria-label={t('wrap.aria')} data-textpreview-tool={"wrap"} use:attach {...anchorEvents({"onclick": primaryClick(() => {
                    actions.toggledWrap(tab.id);
                    const body = scrollportRef.current;
                    if (body !== null)
                        clearLineMark(body);
                })})}>{#if state.wrap}<IconNowrapFillRegular></IconNowrapFillRegular>{:else}<IconWrapFillRegular></IconWrapFillRegular>{/if}</button>{/snippet}</Tooltip>{/if}{#if content !== undefined}<ForwardSlot request={renderSlot('sidebar.right.tab.document.action', { content }, { entryKey: selected.id, hookContext: useTabInfo })}/>{/if}<span hidden={true}><Tooltip label={t(state.autoRefresh ? 'autoRefresh.disable' : 'autoRefresh.enable')} side={"bottom"} delayMs={500}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-label={t('autoRefresh')} aria-pressed={state.autoRefresh} data-textpreview-tool={"auto-refresh"} use:attach {...anchorEvents({"onclick": primaryClick(() => { actions.toggledAutoRefresh(tab.id); })})}>{#if state.autoRefresh}<IconPauseOutlineRegular></IconPauseOutlineRegular>{:else}<IconPlayOutlineRegular></IconPlayOutlineRegular>{/if}</button>{/snippet}</Tooltip></span><Tooltip label={t('reload')} shortcutKeys={tab.refreshShortcut?.keys} side={"bottom"} delayMs={500}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.tool} aria-label={t('reload')} data-textpreview-tool={"reload"} aria-keyshortcuts={tab.refreshShortcut?.aria} use:attach {...anchorEvents({"onclick": primaryClick(reload)})}><IconRefreshOutlineRegular></IconRefreshOutlineRegular></button>{/snippet}</Tooltip>{/if}{/snippet}
{#if view==="unsupported"}{@const { name: unsupportedName } = pathPartsOf(displayPath)}<div class={css.body} data-textpreview-body={true}><div class={css.empty} data-textpreview-unsupported={true}><FileTypeIcon kind={classifyFileType(unsupportedName)} size={36} className={css.emptyIcon}></FileTypeIcon><p class={css.emptyLine}>{t('unsupportedFile')}</p>{#if fileOwner !== undefined}<ForwardSlot request={renderSlot('sidebar.right.tab.document.unpreviewable', fileOwner)}/>{/if}</div></div>{:else if view==="loading"}<div class={css.status}>{#if meta.status === 'none'}<p class={css.statusLine}>{t('resourceUnavailable')}</p>{:else}<LoadingIndicator label={t('loading')}></LoadingIndicator>{/if}</div>{:else}<div {@attach controlRef(bindBody)} class={clsx(css.body, state.wrap && css.wrap)} data-textpreview-body={true} data-textpreview-wrap={state.wrap ? '' : undefined} onscrollcapture={(event) => {
            const body = scrollportRef.current;
            if (body === null)
                return;
            if (event.target !== body)
                return;
            const clamped = body.scrollTop >= body.scrollHeight - body.clientHeight - 1
                && body.scrollTop < state.scrollTop;
            if (!clamped)
                actions.scrolled(tab.id, body.scrollTop);
            if (mode === 'text-pages' && current?.failure === undefined && body.clientHeight > 0
                && body.scrollTop + body.clientHeight >= body.scrollHeight - 1)
                loadNext();
        }}>{#if mode !== 'renderer' && !hasContent && current?.failure === undefined}<LoadingIndicator label={t('loading')}></LoadingIndicator>{/if}{#if content !== undefined}<ForwardSlot request={renderSlot('sidebar.right.tab.document', {
            resourceAddress: tab.contentId, content, wrap: state.wrap, scrollportRef: bindScrollport,
            addResource: add, setResources: set,
        }, {entryKey: selected.id, hookContext: useTabInfo})}>{#snippet fallback()}<p class={css.statusLine}>{t('rendererUnavailable', { name: selected.title() })}</p>{/snippet}</ForwardSlot>{/if}{#if current?.failure !== undefined}{#if hasContent}<p class={css.statusLine} data-textpreview-failed={current.failure.code}><span>{failureLine(t, current.failure)}</span><button type={"button"} class={css.action} data-textpreview-retry={true} onclick={primaryClick(loadNext)}>{t('retry')}</button></p>{:else}<div class={css.empty} data-textpreview-failed={current.failure.code}><FileTypeIcon kind={classifyFileType(name)} size={36} className={css.emptyIcon}></FileTypeIcon><p class={css.emptyLine}>{failureLine(t, current.failure)}</p>{#if emptyFailureRecourse(current.failure) === 'open' && fileOwner !== undefined}<ForwardSlot request={renderSlot('sidebar.right.tab.document.unpreviewable', fileOwner)}/>{/if}{#if emptyFailureRecourse(current.failure) === 'retry'}<button type={"button"} class={css.retry} data-textpreview-retry={true} onclick={primaryClick(reload)}><IconRefreshOutlineRegular size={14}></IconRefreshOutlineRegular>{t('retry')}</button>{/if}</div>{/if}{/if}{#if mode === 'text-pages' && current !== undefined && loaded.length > 0 && !current.eof && current.failure === undefined}<button type={"button"} class={css.more} disabled={current.loading} data-textpreview-more={true} onclick={primaryClick(loadNext)}>{#if current.loading}<LoadingIndicator inline={true} label={t('loading')}></LoadingIndicator>{:else}{t('loadMore')}{/if}</button>{/if}</div>{/if}
</PreviewFrame>
