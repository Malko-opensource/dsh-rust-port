<script module>
function officialEntry(id) {
    if (id === 'plugins')
        return 'plugin';
    return id === 'schedules' ? 'cron' : undefined;
}
function localBuildVersion() {
    const version = "0.2.3-alpha.3";
    if (version === undefined)
        return undefined;
    const commit = "841f76d";
    return version
        + (commit === undefined ? '' : `-${commit}`)
        + (undefined === 'true' ? '-dirty' : '');
}
const COLLAPSE_SETTLE_MS = 150;
</script>
<script>
import clsx from "clsx";
import {focusWithoutRing} from "../ported/packages/client/ui-primitives/src/client/focus.ts";
import {untrack} from "svelte";
import {attachModal,isBehindModal} from "../primitives/modal-layer.ts";
import {popupRef,popupDomRef} from "../primitives/popup-dom.svelte.js";
import {controlRef,nativeControlProps} from "../primitives/control-dom.js";
import {isDarwinDesktop} from "../ported/packages/client/ui-primitives/src/client/darwin-desktop.ts";
import {writeClipboard} from "../ported/packages/client/ui-primitives/src/client/clipboard.ts";
import {FIXED_PANEL_ID} from "../ported/packages/client/ui-sidebar/src/client/panel-pins.ts";
import {createScrollHandoff} from "../client-modules/packages/client/ui-sidebar/src/client/scroll-handoff.js";
import {provideSidebarPortal} from "../sidebar-portal.js";
import css from "../ported/packages/client/ui-sidebar/src/client/SidebarRoot.module.css";
import Tooltip from "../primitives/Tooltip.svelte";
import ForwardSlot from "../ForwardSlot.svelte";
import FishLogo from "./FishLogo.svelte";
import {IconPanelLeftOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconNewChatOutlineMedium} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import {IconNewChatOutlineRegular} from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import ShortcutKeys from "../primitives/ShortcutKeys.svelte";
import PanelRow from "./PanelRow.svelte";
import PanelMoreMenu from "./PanelMoreMenu.svelte";
import Toast from "../primitives/Toast.svelte";
import {primaryClick} from "../primitives/control-dom.js";
let { collapsed, width, drawer, animating, startSession, toggleSidebar, selectPanel, setPinned, trackEntryClick, useRemoteAccess, usePanels, useEntryPins, useEntryActions, useShortcuts, usePanelInfo, t, renderSlot, renderFactorySlot, }=$props();
let panels = $derived(usePanels(snapshot => snapshot));
let unpinned = $derived(useEntryPins(ids => ids));
let activePanelId = $derived(usePanelInfo(info => info.activePanelId));
let hasEntryActions = $derived(useEntryActions(registered => registered));
let shortcut = $derived(useShortcuts(rows => rows.find(row => row.id === 'sidebar.left.toggle')));
let newShortcut = $derived(useShortcuts(rows => rows.find(row => row.id === 'session.new')));
let canStartSession = $derived(useRemoteAccess('session/create'));
let toggleLabel = $derived(collapsed ? t('toggle.open') : t('toggle.collapse'));
let settled = $state.raw(collapsed);
function setSettled(next) { settled = typeof next==="function" ? next(settled) : next; }
let hookInput0 = $derived(collapsed);
let hookInput1 = $derived(drawer);
$effect(() => { void hookInput0; void hookInput1; return untrack(() => {
        if (drawer || !collapsed) {
            setSettled(collapsed);
            return;
        }
        const timer = window.setTimeout(() => { setSettled(true); }, COLLAPSE_SETTLE_MS);
        return () => { window.clearTimeout(timer); };
    }); });
let windowsTitlebar = $derived(document.documentElement.hasAttribute('data-windows-titlebar'));
let wide = $derived(drawer || (windowsTitlebar ? !collapsed : !collapsed || !settled));
const scrollHandoff=createScrollHandoff();
let sectionHookContext = $derived.by(() => ({ useSectionScroller: scrollHandoff.useSectionScroller }));
const openNewSession = () => {
        trackEntryClick({ menu_name: 'new_session', position: windowsTitlebar && collapsed ? 'titlebar' : 'sidebar' });
        startSession();
    };
let captionTooltipSide = $derived(windowsTitlebar ? 'bottom' : 'right');
const lastWideWidth=popupRef(width);
$effect.pre(()=>{if (drawer || !collapsed)
        lastWideWidth.current = width;});
const animateRail=popupRef(!collapsed);
$effect.pre(()=>{if (drawer || !collapsed)
        animateRail.current = !collapsed;});
const column=popupDomRef();
const sidebarFocus=popupRef(null);
$effect(()=>{const node=column.current; if(node && drawer && !collapsed) return attachModal(node,()=>toggleSidebar());});
let hookInput2 = $derived(drawer);
let hookInput3 = $derived(collapsed);
$effect(() => { void hookInput2; void hookInput3; return untrack(() => {
        if (!collapsed)
            return;
        const controlled = sidebarFocus.current?.getAttribute('aria-controls')?.split(/\s+/) ?? [];
        const ownsMenuFocus = controlled.some(id => document.getElementById(id)?.contains(document.activeElement));
        if (sidebarFocus.current !== document.activeElement && !ownsMenuFocus)
            return;
        const opener = drawer
            ? column.current?.ownerDocument.querySelector('[data-sidebar-opener]')
            : column.current?.querySelector('[data-sidebar-toggle]');
        if (opener != null && !isBehindModal(opener))
            focusWithoutRing(opener, { preventScroll: true });
    }); });
let pointerInside = $state.raw(false);
function setPointerInside(next) { pointerInside = typeof next==="function" ? next(pointerInside) : next; }
const trackPointer = (event) => {
        const rect = event.currentTarget.getBoundingClientRect();
        setPointerInside(event.clientX >= rect.left && event.clientX < rect.right
            && event.clientY >= rect.top && event.clientY < rect.bottom);
    };
let buildVersion = $derived(localBuildVersion());
let copiedToast = $state.raw(null);
function setCopiedToast(next) { copiedToast = typeof next==="function" ? next(copiedToast) : next; }
const copyVersion = (version) => () => {
        void writeClipboard(version).then((ok) => {
            if (ok)
                setCopiedToast(seq => (seq ?? 0) + 1);
        });
    };
let darwinDesktop = $derived(isDarwinDesktop());
provideSidebarPortal(column,trackPointer,eventTarget=>((event) => { sidebarFocus.current = event.target; })({target:eventTarget}),() => { setPointerInside(false); });
</script>
{#snippet toggle()}<Tooltip label={toggleLabel} shortcutKeys={shortcut?.keys} delayMs={500} side={captionTooltipSide} portal={drawer}>{#snippet children(attach,anchorEvents)}<button data-sidebar-toggle={true} data-modal-autofocus={drawer || undefined} type={"button"} class={clsx(css.iconButton, css.toggle)} aria-label={toggleLabel} aria-keyshortcuts={shortcut?.aria} use:attach {...anchorEvents({"onclick": primaryClick(() => { toggleSidebar(); })})}>{#if !wide && !windowsTitlebar}<span class={css.railMark} aria-hidden={"true"}><ForwardSlot request={renderSlot('sidebar.brand.mark', { size: 24 })}>{#snippet fallback()}<FishLogo size={24}></FishLogo>{/snippet}</ForwardSlot></span>{/if}<IconPanelLeftOutlineRegular className={css.panelIcon} size={wide || windowsTitlebar ? 16 : 18}></IconPanelLeftOutlineRegular>{#if !wide}<ForwardSlot request={renderSlot('sidebar.toggle.badge', {})} />{/if}</button>{/snippet}</Tooltip>{/snippet}
<div bind:this={column.current} onfocusincapture={(event) => { sidebarFocus.current = event.target; }} role={drawer ? 'dialog' : undefined} data-shortcut-modal={drawer ? 'sidebar' : undefined} aria-modal={drawer && !collapsed ? true : undefined} aria-label={drawer ? t('navigation.label') : undefined} tabindex={drawer ? -1 : undefined} class={clsx(css.root, !wide && css.collapsed, !wide && animateRail.current && css.railIn, !drawer && collapsed && wide && css.fading, !pointerInside && css.quietBars)} style={nativeControlProps({style:wide ? { width: !drawer && collapsed ? lastWideWidth.current : width } : undefined}).style} data-sidebar-animating={animating || undefined} onpointerenter={trackPointer} onpointermove={trackPointer} onpointerleave={() => { setPointerInside(false); }}>{#if darwinDesktop}<div class={css.topStrip} data-window-drag={true}>{@render toggle()}</div>{/if}<div class={css.logoRow} data-window-drag={true}>{#if wide}{#snippet identity()}<span class={css.brandIdentity} aria-hidden={"true"}><span class={css.brandMark}><ForwardSlot request={renderSlot('sidebar.brand.mark', { size: 24 })}>{#snippet fallback()}{#if buildVersion === undefined}<FishLogo size={24}></FishLogo>{:else}<span class={css.copyVersion} data-copy-version={true} onclick={primaryClick(copyVersion(buildVersion))}><FishLogo size={24}></FishLogo></span>{/if}{/snippet}</ForwardSlot></span><span class={css.brandName}><ForwardSlot request={renderSlot('sidebar.brand.name', {})}>{#snippet fallback()}{#if buildVersion === undefined}<span class={css.fallbackBrandName}>{t('brand.localBuild')}</span>{:else}<span class={clsx(css.localBuildBrand, css.copyVersion)} data-copy-version={true} onclick={primaryClick(copyVersion(buildVersion))}><span class={css.localBuildTitle}>{t('brand.localBuild')}</span><span class={css.buildVersion}>{buildVersion}</span></span>{/if}{/snippet}</ForwardSlot></span></span>{/snippet}{#if darwinDesktop || !canStartSession}<span class={clsx(css.brand, css.wide)}>{@render identity()}</span>{:else}<button type={"button"} class={clsx(css.brand, css.wide)} aria-label={t('session.new.label')} aria-keyshortcuts={newShortcut?.aria} onclick={primaryClick((event) => {
                        if (event.target.closest('[data-copy-version]') !== null)
                            return;
                        openNewSession();
                    })}>{@render identity()}</button>{/if}{/if}{#if !darwinDesktop}{@render toggle()}{/if}</div>{#if canStartSession}<div class={css.newSessionRow}><ForwardSlot request={renderSlot('sidebar.session.action', { wide })}>{#snippet children()}<Tooltip label={t('session.new.label')} shortcutKeys={newShortcut?.keys} delayMs={500} side={captionTooltipSide} disabled={wide}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.newSession} aria-label={t('session.new.label')} aria-keyshortcuts={newShortcut?.aria} use:attach {...anchorEvents({"onclick": primaryClick(openNewSession)})}><span class={css.newSessionLabelMask}><span class={css.newSessionContent}>{#if wide}<IconNewChatOutlineMedium size={14}></IconNewChatOutlineMedium>{:else}<IconNewChatOutlineRegular size={windowsTitlebar ? 16 : 18}></IconNewChatOutlineRegular>{/if}{#if wide}<span class={clsx(css.newSessionLabel, css.wide)}>{t('session.new')}</span>{/if}</span></span>{#if wide && newShortcut !== undefined && newShortcut.keys.length > 0}<span class={css.newSessionShortcut} aria-hidden={"true"}><ShortcutKeys keys={newShortcut.keys}></ShortcutKeys></span>{/if}</button>{/snippet}</Tooltip>{/snippet}</ForwardSlot></div>{/if}<div class={css.scrollRegion}><div {@attach controlRef(scrollHandoff.bindViewportRef)} class={css.scrollArea} data-sidebar-scrollport={wide ? '' : undefined}>{#if panels.length > 0}<nav class={css.panelList} aria-label={t('panels.label')}>{#each panels.filter(({ id }) => id === FIXED_PANEL_ID || !hasEntryActions || !unpinned.includes(id)) as { id, label } (id)}<PanelRow id={id} label={label} wide={wide} unpinLabel={t('panels.unpin', { name: label })} unpinTooltip={t('panels.unpinTooltip')} canUnpin={hasEntryActions && id !== FIXED_PANEL_ID} setPinned={setPinned} usePanelInfo={usePanelInfo} selectPanel={selectPanel} trackEntryClick={trackEntryClick} renderFactorySlot={renderFactorySlot}></PanelRow>{/each}{#if hasEntryActions}<PanelMoreMenu wide={wide} label={t('panels.more')} entries={panels.filter(({ id }) => id !== FIXED_PANEL_ID)
                    .map(({ id, label }) => ({ id, label, pinned: !unpinned.includes(id), active: id === activePanelId }))} onOpen={(id) => {
                    const entry = officialEntry(id);
                    if (entry !== undefined)
                        trackEntryClick({ menu_name: entry, position: 'sidebar_more' });
                    const panel = panels.find(candidate => candidate.id === id);
                    if (panel !== undefined)
                        selectPanel(panel.id);
                }} onPinnedChange={setPinned} trackEntryClick={trackEntryClick} renderSlot={renderSlot}></PanelMoreMenu>{/if}</nav>{/if}<div class={css.regionArea}><ForwardSlot request={renderSlot('sidebar.workspaces', {
            wide,
            expandSidebar: () => { if (collapsed)
                toggleSidebar(); },
        }, {hookContext: sectionHookContext})} /></div></div><span class={css.scrollFade} aria-hidden={"true"}></span></div>{#if copiedToast !== null}{#key copiedToast}<Toast tone={"success"} text={t('version.copied')} onDone={() => { setCopiedToast(null); }}></Toast>{/key}{/if}<div class={css.footArea}><div class={css.footerActions}><ForwardSlot request={renderSlot('sidebar.footer.action', { wide })} /></div><div class={css.settingsArea}><ForwardSlot request={renderSlot('sidebar.settings', { wide })} /></div></div></div>
