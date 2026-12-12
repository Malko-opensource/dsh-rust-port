<script module>
function menuButtons(container) {
    return Array.from(container?.querySelectorAll('button:not(:disabled)') ?? []);
}
</script>
<script>
import {nativeControlProps,primaryClick} from "./control-dom.js";
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Menu.module.css";
import {untrack} from "svelte";
import {popupDomRef,popupRef,observeExternalAnchor} from "./popup-dom.svelte.js";
import {useMenuSubmenu,usePointerGrace,menuHoverAllowed} from "../menu-hooks.svelte.js";
import {menuIconColumns} from "../menu-columns.js";
import {isBehindModal} from "./modal-layer.ts";
import {touchModality} from "../ported/packages/client/ui-primitives/src/client/input-modality.ts";
import {observeComposition} from "../ported/packages/client/ui-primitives/src/client/keyboard-composition.ts";
import {focusWithoutRing} from "../ported/packages/client/ui-primitives/src/client/focus.ts";
import MenuDecoration from "./MenuDecoration.svelte";
import MenuRow from "./MenuRow.svelte";
import MenuSurface from "./MenuSurface.svelte";
import SearchField from "./SearchField.svelte";
import SubmenuPanel from "./SubmenuPanel.svelte";
let { open, anchor, items = [], children, submenuBackLabel, selectedId, selectedIds, onSelect, onClose, align = 'start', side = 'bottom', portal = false, closeOnPointerLeave = false, dense = false, compact = false, autoFocus = false, selection = 'check', anchorRef, anchorPoint, minWidthFromAnchor = false, footer, search, maxVisibleRows, className, listClassName, contextual = false, exiting, returnFocus, isExternalTrigger } = $props();
const rootRef = popupDomRef();
const listRef = popupDomRef();
const searchRowsRef = popupDomRef();
const viewportRef = popupDomRef();
const searchFieldRef = popupDomRef();
const searchRef = popupDomRef();
let hasSearch = $derived(search !== undefined);
let hasSearchClear = $derived(search?.clearLabel !== undefined);
let skipAutoFocusOnTouch = $derived(search?.skipAutoFocusOnTouch === true);
const openedByTouch = popupRef(false);
const menuId = $props.id();
let pointX = $derived(anchorPoint?.x);
let pointY = $derived(anchorPoint?.y);
let point = $derived.by(() => {
        if (pointX === undefined || pointY === undefined)
            return undefined;
        const visualOrigin = open && typeof window.CSS !== 'undefined'
            && window.CSS.supports('-webkit-backdrop-filter', 'none');
        const viewport = visualOrigin ? window.visualViewport : undefined;
        return { x: pointX + (viewport?.offsetLeft ?? 0), y: pointY + (viewport?.offsetTop ?? 0) };
    });
let hookInput0 = $derived(open);
let hookInput1 = $derived(contextual);
let hookInput2 = $derived(returnFocus);
let hookInput3 = $derived(menuId);
$effect(() => { void hookInput0; void hookInput1; void hookInput2; void hookInput3; return untrack(() => {
        const trigger = returnFocus?.();
        if (!open || !contextual || trigger == null)
            return;
        const previous = trigger.getAttribute('aria-controls');
        trigger.setAttribute('aria-controls', [previous, menuId].filter(Boolean).join(' '));
        return () => {
            if (previous === null)
                trigger.removeAttribute('aria-controls');
            else
                trigger.setAttribute('aria-controls', previous);
        };
    }); });
const walkIndex = popupRef(null);
const triggerRef = popupRef(null);
const selectingWithTab = popupRef(false);
const refocusAnchor = (navigation = false) => {
        const remembered = triggerRef.current;
        const trigger = returnFocus?.() ?? (remembered?.isConnected ? remembered : anchorRef?.current) ?? null;
        const target = trigger !== null && document.contains(trigger) && !trigger.disabled
            ? trigger : rootRef.current?.querySelector('button:not(:disabled)');
        if (target == null)
            return;
        if (navigation)
            target.focus();
        else
            focusWithoutRing(target);
    };
const refocusAfterSelection = () => {
        const navigation = selectingWithTab.current;
        queueMicrotask(() => {
            if (openRef.current && exitingRef.current === undefined)
                return;
            const active = document.activeElement;
            if (active === null || active === document.body || listRef.current?.contains(active) === true
                || submenu.contains(active))
                refocusAnchor(navigation);
        });
    };
const exitingRef = {get current(){return exiting;}};
const openRef = {get current(){return open;}};
const submenu = useMenuSubmenu(() => ({ open: open && exiting === undefined, items, footer, listRef, searchRowsRef, refocusAnchor }), menuId);
const submenuEvents = {get current(){return submenu;}};
const close = {get current(){return onClose;}};
let anchorName = $derived(`--dsh-menu-trigger-${menuId.replace(/[^\w-]/g, '')}`);
let externalAnchor = $state.raw(null);
function setExternalAnchor(next) { externalAnchor = typeof next==="function" ? next(externalAnchor) : next; }
let positioned = $derived(!portal || anchorRef === undefined || externalAnchor !== null);
observeExternalAnchor(() => [open, portal, anchorRef, anchorName, externalAnchor, returnFocus], () => {
        if (!open || !portal || anchorRef === undefined) {
            setExternalAnchor(null);
            return;
        }
        const element = anchorRef.current;
        setExternalAnchor(element);
        if (element === null)
            return;
        const previous = element.style.getPropertyValue('anchor-name');
        const priority = element.style.getPropertyPriority('anchor-name');
        element.style.setProperty('anchor-name', anchorName);
        return () => { element.style.setProperty('anchor-name', previous, priority); };
    });
let hookInput4 = $derived(open);
let hookInput5 = $derived(portal);
let hookInput6 = $derived(exiting);
let hookInput7 = $derived(anchorRef);
let hookInput8 = $derived(externalAnchor);
let hookInput9 = $derived(returnFocus);
$effect(() => { void hookInput4; void hookInput5; void hookInput6; void hookInput7; void hookInput8; void hookInput9; return untrack(() => {
        if (!open || !portal || exiting !== undefined)
            return;
        const currentAnchor = () => returnFocus?.() ?? (anchorRef === undefined ? rootRef.current : anchorRef.current);
        const element = currentAnchor();
        if (element === null)
            return;
        let dismissed = false;
        const check = () => {
            const current = currentAnchor();
            if (dismissed || (current !== null && current.isConnected && current.closest('[inert], [hidden]') === null))
                return;
            dismissed = true;
            close.current();
        };
        const observer = new MutationObserver(check);
        observer.observe(element.ownerDocument.documentElement, {
            subtree: true, childList: true, attributes: true, attributeFilter: ['inert', 'hidden'],
        });
        check();
        return () => { observer.disconnect(); };
    }); });
const { arm: armClose, cancel: cancelClose } = usePointerGrace(() => (onClose)());
let hookInput10 = $derived(open);
$effect(() => { void hookInput10; void rootRef.current; return untrack(() => {
        if (!open)
            return;
        openedByTouch.current = touchModality();
        const active = document.activeElement;
        triggerRef.current = active instanceof HTMLElement && active !== document.body
            && (anchorRef !== undefined || anchorPoint !== undefined || rootRef.current?.contains(active) === true)
            ? active : null;
    }); });
let hookInput11 = $derived(open);
let hookInput12 = $derived(positioned);
let hookInput13 = $derived(exiting);
let hookInput14 = $derived(hasSearch);
let hookInput15 = $derived(skipAutoFocusOnTouch);
$effect(() => { void hookInput11; void hookInput12; void hookInput13; void hookInput14; void hookInput15; void searchRef.current; return untrack(() => {
        if (open && positioned && exiting === undefined && hasSearch
            && !(skipAutoFocusOnTouch && openedByTouch.current)
            && !isBehindModal(triggerRef.current ?? rootRef.current)) {
            searchRef.current?.focus({ preventScroll: true });
        }
    }); });
let hookInput16 = $derived(open);
let hookInput17 = $derived(autoFocus);
let hookInput18 = $derived(hasSearch);
let hookInput19 = $derived(items.length);
let hookInput20 = $derived(footer?.length);
let hookInput21 = $derived(positioned);
let hookInput22 = $derived(exiting);
$effect(() => { void hookInput16; void hookInput17; void hookInput18; void hookInput19; void hookInput20; void hookInput21; void hookInput22; void listRef.current; return untrack(() => {
        if (!open || !positioned || exiting !== undefined || !autoFocus || hasSearch
            || listRef.current?.contains(document.activeElement) || submenu.contains(document.activeElement))
            return;
        const first = menuButtons(listRef.current)[0];
        walkIndex.current = first === undefined ? null : 0;
        if (first !== undefined)
            focusWithoutRing(first);
    }); });
let hookInput23 = $derived(open);
let hookInput24 = $derived(onClose);
let hookInput25 = $derived(autoFocus);
let hookInput26 = $derived(hasSearch);
let hookInput27 = $derived(hasSearchClear);
let hookInput28 = $derived(contextual);
let hookInput29 = $derived(exiting);
let hookInput30 = $derived(anchorRef);
let hookInput31 = $derived(returnFocus);
let hookInput32 = $derived(isExternalTrigger);
$effect(() => { void hookInput23; void hookInput24; void hookInput25; void hookInput26; void hookInput27; void hookInput28; void hookInput29; void hookInput30; void hookInput31; void hookInput32; return untrack(() => {
        if (!open || exiting !== undefined) {
            walkIndex.current = null;
            return;
        }
        const composition = observeComposition(document);
        const onPointerDown = (e) => {
            if (!(e.target instanceof Node) || (contextual && e.button === 2))
                return;
            if (rootRef.current?.contains(e.target) === true || anchorRef?.current?.contains(e.target) === true)
                return;
            if (isExternalTrigger?.(e.target) === true)
                return;
            if (listRef.current?.contains(e.target) === true || submenuEvents.current.contains(e.target))
                return;
            onClose();
        };
        const onOtherTrigger = (e) => {
            const trigger = e.target instanceof Element ? e.target.closest('[aria-haspopup]') : null;
            if (trigger === null || rootRef.current?.contains(trigger) === true || anchorRef?.current?.contains(trigger) === true)
                return;
            if (isExternalTrigger?.(trigger) === true)
                return;
            if (listRef.current?.contains(trigger) === true || submenuEvents.current.contains(trigger))
                return;
            onClose();
        };
        const onKeyDown = (e) => {
            if (composition.guards(e) || isBehindModal(triggerRef.current ?? rootRef.current)
                || e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey)
                return;
            const focused = document.activeElement;
            const inSearch = focused !== null && focused === searchRef.current;
            const onClearSearch = !inSearch && searchFieldRef.current?.contains(focused) === true;
            const insideList = listRef.current?.contains(focused) === true || submenuEvents.current.contains(focused);
            const anchored = focused === returnFocus?.() || anchorRef?.current?.contains(focused) === true
                || rootRef.current?.contains(focused) === true || insideList || (hasSearch && focused === triggerRef.current);
            if (inSearch && e.key === 'Enter' && !e.shiftKey) {
                e.preventDefault();
                if (!e.repeat)
                    menuButtons(viewportRef.current).find(button => button.getAttribute('role') === 'menuitem' && button.getAttribute('aria-disabled') !== 'true')?.click();
                return;
            }
            if (e.key === 'Escape' && !e.shiftKey) {
                e.preventDefault();
                if (e.repeat)
                    return;
                if (submenuEvents.current.returnToParent())
                    return;
                onClose();
                if (anchored || autoFocus)
                    refocusAnchor();
            }
            if (e.key === 'ArrowLeft' && anchored && submenuEvents.current.returnToParent()) {
                e.preventDefault();
                return;
            }
            if (e.key === 'ArrowRight' && insideList && focused instanceof HTMLButtonElement
                && focused.getAttribute('aria-haspopup') === 'menu') {
                e.preventDefault();
                focused.click();
                return;
            }
            if (e.key === 'Tab') {
                const list = submenuEvents.current.activeList(focused);
                if (list === null || !anchored)
                    return;
                if ((!e.shiftKey && inSearch && hasSearchClear) || (e.shiftKey && onClearSearch))
                    return;
                if (e.shiftKey) {
                    e.preventDefault();
                    onClose();
                    refocusAnchor(true);
                    return;
                }
                if (insideList && !inSearch && !onClearSearch) {
                    if (focused instanceof Element && focused.getAttribute('role') === 'menuitem') {
                        e.preventDefault();
                        if (focused.getAttribute('aria-disabled') === 'true') {
                            onClose();
                            refocusAnchor(true);
                            return;
                        }
                        selectingWithTab.current = true;
                        try {
                            focused.click();
                        }
                        finally {
                            selectingWithTab.current = false;
                        }
                    }
                    return;
                }
                const row = menuButtons(list)[0];
                if (row === undefined) {
                    if (inSearch || onClearSearch) {
                        e.preventDefault();
                        searchRef.current?.focus();
                    }
                    return;
                }
                e.preventDefault();
                row.focus();
                walkIndex.current = 0;
                return;
            }
            if (!['ArrowDown', 'ArrowUp', 'Home', 'End'].includes(e.key))
                return;
            if (inSearch && (e.key === 'Home' || e.key === 'End'))
                return;
            const list = submenuEvents.current.activeList(focused);
            if (list === null || !anchored)
                return;
            const buttons = menuButtons(list);
            if (buttons.length === 0)
                return;
            const index = buttons.indexOf(focused);
            const from = index >= 0 ? index : inSearch || onClearSearch ? null : walkIndex.current;
            const next = e.key === 'Home' ? 0 : e.key === 'End' ? buttons.length - 1
                : from === null
                    ? (e.key === 'ArrowDown' ? 0 : buttons.length - 1)
                    : (from + (e.key === 'ArrowDown' ? 1 : -1) + buttons.length) % buttons.length;
            e.preventDefault();
            walkIndex.current = next;
            buttons[next]?.focus();
        };
        const onWindowBlur = () => {
            if (document.activeElement instanceof HTMLIFrameElement)
                onClose();
        };
        document.addEventListener('pointerdown', onPointerDown);
        document.addEventListener('click', onOtherTrigger, true);
        const onEscape = (event) => { if (event.key === 'Escape')
            onKeyDown(event); };
        const onOtherKey = (event) => { if (event.key !== 'Escape')
            onKeyDown(event); };
        document.addEventListener('keydown', onOtherKey);
        document.addEventListener('keydown', onEscape, true);
        window.addEventListener('blur', onWindowBlur);
        return () => {
            composition.dispose();
            document.removeEventListener('pointerdown', onPointerDown);
            document.removeEventListener('click', onOtherTrigger, true);
            document.removeEventListener('keydown', onOtherKey);
            document.removeEventListener('keydown', onEscape, true);
            window.removeEventListener('blur', onWindowBlur);
        };
    }); });
let hookInput33 = $derived(exiting);
$effect(() => { void hookInput33; return untrack(() => {
        if (exiting === 'dismiss' && listRef.current?.contains(document.activeElement))
            refocusAnchor();
    }); });
let hookInput34 = $derived(open);
let hookInput35 = $derived(cancelClose);
$effect(() => { void hookInput34; void hookInput35; return untrack(() => {
        if (!open)
            cancelClose();
    }); });
let itemColumns = $derived(menuIconColumns(items, contextual));
let footerColumns = $derived(menuIconColumns(footer ?? [], contextual));
let visible = $derived(exiting === undefined && !submenu.page);
let cardStyle = $derived({
        positionAnchor: portal ? anchorName : undefined,
        ...(maxVisibleRows === undefined ? {} : { '--dsh-menu-visible-rows': maxVisibleRows }),
    });
const updateSearch = (value) => {
        if (viewportRef.current !== null)
            viewportRef.current.scrollTop = 0;
        search?.onChange(value);
    };
function enterPortal(event) { (closeOnPointerLeave ? cancelClose : undefined)?.(event); }
function leavePortal(event) { const next=event.relatedTarget; if(next instanceof Node && (rootRef.current?.contains(next) || listRef.current?.contains(next) || submenu.contains(next))) return; (closeOnPointerLeave ? (event) => { if (open && menuHoverAllowed(event))
        armClose(); } : undefined)?.(event); }
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
{#snippet renderEntry(entry, columns)}{#if 'type' in entry}<MenuDecoration entry={entry}/>{:else}{@const hasSub = entry.submenu !== undefined && entry.submenu.length > 0}<MenuRow icon={entry.icon} reserveIcon={columns.has(entry)} disabled={entry.disabled} danger={entry.danger} shortcut={entry.shortcut} selected={entry.id === selectedId || selectedIds?.includes(entry.id) === true} selection={selection} aria-haspopup={hasSub ? 'menu' : undefined} aria-expanded={hasSub ? submenu.entry?.id === entry.id && !submenu.hidden : undefined} wrapperProps={hasSub ? {
                onPointerEnter: (event) => {
                    if (!menuHoverAllowed(event) || entry.disabled)
                        return;
                    const trigger = event.currentTarget.querySelector('button');
                    if (trigger !== null)
                        submenu.openChild(entry.id, trigger);
                },
                onPointerLeave: (event) => { if (menuHoverAllowed(event))
                    submenu.leave(); },
            } : undefined} onFocus={hasSub ? (event) => { submenu.focusParent(entry.id, event.currentTarget); } : undefined} onClick={(event) => {
                if (hasSub)
                    submenu.openChild(entry.id, event.currentTarget, true);
                else
                    onSelect?.(entry.id);
            }}>{@render renderValue(entry.label)}</MenuRow>{/if}{/snippet}
{#snippet rows()}<div bind:this={viewportRef.current} class={css.viewport} role={"presentation"}>{#each items as entry (entry.id)}{@render renderEntry(entry, itemColumns)}{/each}{@render renderValue(children)}</div>{#if footer !== undefined && footer.length > 0}<div class={css.footer} role={"presentation"}>{#each footer as entry (entry.id)}{@render renderEntry(entry, footerColumns)}{/each}</div>{/if}{/snippet}
{#snippet list()}{#if open && positioned}<MenuSurface compact={compact} id={contextual ? menuId : undefined} bind:element={listRef.current} className={clsx(css.list, listClassName, dense && css.denseList, compact && css.compactList, css.scrollable, submenu.page && css.parentPage, portal && css.portal, side === 'top' && !portal && css.sideTop, align === 'end' && !portal && css.alignEnd)} style={nativeControlProps({style:cardStyle}).style} visibility={(cardStyle)?.visibility} data-anchor-side={portal ? side : undefined} data-anchor-align={portal ? align : undefined} data-match-anchor-width={portal && minWidthFromAnchor ? '' : undefined} data-menu-popup={visible && hasSearch ? '' : undefined} role={visible && !hasSearch ? 'menu' : undefined} aria-hidden={visible ? undefined : true} data-context-menu={contextual ? '' : undefined} phase={contextual ? exiting ?? 'enter' : undefined} onclick={primaryClick((e) => {
            e.stopPropagation();
            const row = e.target instanceof Element ? e.target.closest('button[role="menuitem"]') : null;
            if (row !== null && row.getAttribute('aria-haspopup') !== 'menu')
                refocusAfterSelection();
        })} oncontextmenu={contextual ? (event) => {
            event.preventDefault();
            event.stopPropagation();
            onClose();
        } : undefined} onpointerover={(event) => { if (menuHoverAllowed(event))
        submenu.collapseFrom(event); }} onfocusin={submenu.collapseFrom} portal={portal} onpointerenter={portal ? enterPortal : undefined} onpointerleave={portal ? leavePortal : undefined}>{#if submenu.entry !== undefined}<span aria-hidden={"true"} class={css.submenuAnchor} style={nativeControlProps({style:{ anchorName: submenu.parentAnchor }}).style}></span>{/if}{#if search === undefined}{@render rows()}{:else}<SearchField inputRef={searchRef} rootRef={searchFieldRef} className={css.search} role={"searchbox"} aria-label={search.label} placeholder={search.label} value={search.value} onChange={updateSearch} clearLabel={search.clearLabel} onClear={() => {
                updateSearch('');
                searchRef.current?.focus({ preventScroll: true });
            }}></SearchField>{#if search.emptyMessage !== undefined && items.length === 0}<div role={"status"} class={css.searchStatus}>{search.emptyMessage}</div>{/if}<div bind:this={searchRowsRef.current} class={css.searchRows} role={visible && (items.length > 0 || children != null || !!footer?.length) ? 'menu' : undefined}>{@render rows()}</div>{/if}</MenuSurface>{/if}{/snippet}
<span bind:this={rootRef.current} class={clsx(css.root, className)} style={nativeControlProps({style:{ anchorName: anchorRef === undefined ? anchorName : undefined, ...(point === undefined ? {} : {
                position: 'fixed', left: point.x, top: point.y, width: 0, height: 0,
            }) }}).style} onpointerenter={closeOnPointerLeave ? cancelClose : undefined} onpointerleave={closeOnPointerLeave ? (event) => { if (open && menuHoverAllowed(event))
        armClose(); } : undefined}>{@render renderValue(anchor)}{#key portal}{@render list()}{/key}{#if open && exiting === undefined && submenu.entry !== undefined}{#key submenu.entry.id}<SubmenuPanel entry={submenu.entry} submenu={submenu} compact={compact} dense={dense} contextual={contextual} backLabel={submenuBackLabel ?? submenu.entry.label} onSelect={onSelect} onClose={onClose} afterSelection={refocusAfterSelection} {enterPortal} {leavePortal}></SubmenuPanel>{/key}{/if}</span>
