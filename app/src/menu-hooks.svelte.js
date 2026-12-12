import {untrack} from "svelte";
import {submenuNeedsPage} from "./ported/packages/client/ui-primitives/src/client/menu-submenu-position.ts";
import {menuPopupSelector} from "./primitives/modal-layer.ts";
import {popupRef,popupDomRef} from "./primitives/popup-dom.svelte.js";
export const POINTER_GRACE_MS = 200;
export function menuHoverAllowed(event) {
    return event.pointerType !== 'touch' && window.matchMedia('(any-hover: hover)').matches;
}
export function usePointerGrace(close){
const timerRef = popupRef(null);
const closeRef = {get current(){return close;}};
const cancel = () => {
        if (timerRef.current === null)
            return;
        clearTimeout(timerRef.current);
        timerRef.current = null;
    };
const arm = () => {
        cancel();
        timerRef.current = setTimeout(() => {
            timerRef.current = null;
            closeRef.current();
        }, POINTER_GRACE_MS);
    };
let hookInput0 = $derived(cancel);
$effect(() => { void hookInput0; return untrack(() => cancel); });
return { arm, cancel };
}
export function useMenuSubmenu(options,menuId){
let { open, items, footer, listRef, searchRowsRef, refocusAnchor } = $derived(options());
let expanded = $state.raw(null);
function setExpanded(next) { expanded = typeof next==="function" ? next(expanded) : next; }
const panelRef = popupDomRef();
const pendingFocus = popupRef(null);
let entry = $derived([...items, ...(footer ?? [])].find((item) => !('type' in item) && item.id === expanded?.id && item.disabled !== true
        && item.submenu !== undefined && item.submenu.length > 0));
let trigger = $derived(expanded?.trigger ?? null);
const anchorId = (menuId + 'x1').replace(/[^\w-]/g, '');
let parentAnchor = $derived(`--dsh-submenu-parent-${anchorId}`);
let needsPage = $state.raw(null);
function setNeedsPage(next) { needsPage = typeof next==="function" ? next(needsPage) : next; }
const contains = (node) => panelRef.current?.contains(node) === true;
let invalidated = $derived(expanded !== null && entry === undefined);
let active = $derived.by(() => { void open; void items; void footer; void expanded; void needsPage; return document.activeElement; });
let restoreInvalidatedFocus = $derived(open && invalidated && (contains(active) || trigger === active));
let backWasFocused = $derived(contains(active) && active?.hasAttribute('data-menu-back') === true);
let measured = $derived(needsPage !== null);
let page = $derived(entry !== undefined && expanded?.activated === true && needsPage === true);
let hidden = $derived(!measured || (needsPage && !page));
let visible = $derived(open && entry !== undefined);
let hookInput0 = $derived(visible);
let hookInput1 = $derived(entry);
let hookInput2 = $derived(trigger);
let hookInput3 = $derived(listRef);
$effect(() => { void hookInput0; void hookInput1; void hookInput2; void hookInput3; void panelRef.current; void listRef.current; return untrack(() => {
        const panel = panelRef.current;
        const parent = listRef.current;
        if (!visible || panel === null || parent === null || trigger === null) {
            setNeedsPage(null);
            return;
        }
        const measureRow = () => {
            panel.style.setProperty('--dsh-submenu-row-offset', `${trigger.getBoundingClientRect().top - parent.getBoundingClientRect().top}px`);
        };
        const measure = () => {
            const layout = panel.getAttribute('data-submenu-layout');
            panel.removeAttribute('data-submenu-layout');
            const width = panel.offsetWidth;
            panel.style.setProperty('--dsh-submenu-height', `${panel.offsetHeight}px`);
            if (layout !== null)
                panel.setAttribute('data-submenu-layout', layout);
            measureRow();
            const viewport = document.documentElement.clientWidth || window.innerWidth;
            setNeedsPage(submenuNeedsPage(parent.getBoundingClientRect(), width, viewport));
        };
        measure();
        window.addEventListener('resize', measure);
        parent.addEventListener('scroll', measureRow, true);
        const observer = new ResizeObserver(measure);
        for (const element of [parent, trigger, panel])
            observer.observe(element);
        return () => {
            window.removeEventListener('resize', measure);
            parent.removeEventListener('scroll', measureRow, true);
            observer.disconnect();
        };
    }); });
const focusFirstChild = () => {
        const panel = panelRef.current;
        const first = panel?.querySelector('button[role="menuitem"]:not(:disabled):not([data-menu-back])')
            ?? panel?.querySelector('button:not(:disabled)');
        first?.focus();
    };
const returnToParent = () => {
        cancelClose();
        pendingFocus.current = trigger;
        setExpanded(null);
    };
const collapse = () => {
        cancelClose();
        if (contains(document.activeElement))
            returnToParent();
        else
            setExpanded(null);
    };
const { arm: armClose, cancel: cancelClose } = usePointerGrace(() => (() => { if (!page)
        collapse(); })());
const openChild = (id, target, enter = false) => {
        cancelClose();
        if (trigger !== target && contains(document.activeElement)) {
            pendingFocus.current = target;
            target.focus();
            pendingFocus.current = null;
        }
        pendingFocus.current = enter ? 'child' : null;
        setExpanded(current => current?.id === id
            ? enter && !current.activated ? { ...current, activated: true } : current
            : { id, trigger: target, activated: enter });
        if (enter)
            focusFirstChild();
    };
let hookInput4 = $derived(open);
let hookInput5 = $derived(entry);
let hookInput6 = $derived(needsPage);
let hookInput7 = $derived(page);
let hookInput8 = $derived(hidden);
let hookInput9 = $derived(invalidated);
let hookInput10 = $derived(restoreInvalidatedFocus);
let hookInput11 = $derived(backWasFocused);
let hookInput12 = $derived(cancelClose);
$effect(() => { void hookInput4; void hookInput5; void hookInput6; void hookInput7; void hookInput8; void hookInput9; void hookInput10; void hookInput11; void hookInput12; return untrack(() => {
        if (!open || invalidated) {
            cancelClose();
            pendingFocus.current = null;
            setExpanded(null);
            if (restoreInvalidatedFocus && (document.activeElement === document.body || document.activeElement === trigger)) {
                const target = trigger?.isConnected === true && !trigger.disabled ? trigger
                    : listRef.current?.querySelector('button:not(:disabled)');
                pendingFocus.current = target ?? null;
                if (target != null)
                    target.focus();
                else
                    refocusAnchor();
                pendingFocus.current = null;
            }
            return;
        }
        if (entry === undefined && pendingFocus.current instanceof HTMLButtonElement) {
            pendingFocus.current.focus();
            pendingFocus.current = null;
        }
        if (entry === undefined || hidden)
            return;
        if (pendingFocus.current === 'child' || (page && listRef.current?.contains(document.activeElement))
            || (!page && backWasFocused)) {
            focusFirstChild();
            pendingFocus.current = null;
        }
    }); });
const collapseFrom = (event) => {
        const row = (event.target instanceof Element ? event.target : event.target?.parentElement)?.closest('button[role="menuitem"]');
        if (row == null || row.getAttribute('aria-haspopup') === 'menu')
            return;
        const rootRows = searchRowsRef.current ?? listRef.current;
        if (rootRows !== null && row.closest(menuPopupSelector) === rootRows)
            collapse();
    };
$effect.pre(() => { void restoreInvalidatedFocus; void backWasFocused; });
return {get entry(){return entry;},
get panelRef(){return panelRef;},
get parentAnchor(){return parentAnchor;},
get measured(){return measured;},
get page(){return page;},
get hidden(){return hidden;},
get contains(){return contains;},
activeList: (focused) => page || contains(focused) ? panelRef.current : searchRowsRef.current ?? listRef.current,
returnToParent: () => {
            if (entry === undefined || hidden)
                return false;
            returnToParent();
            return true;
        },
get openChild(){return openChild;},
focusParent: (id, target) => {
            if (pendingFocus.current !== target)
                openChild(id, target);
        },
leave: () => { if (!page)
            armClose(); },
get cancelClose(){return cancelClose;},
get collapseFrom(){return collapseFrom;}};
}
