<script module>
function inertProps(inert) {
    return inert ? { inert: 'inert' } : {};
}
</script>
<script>
import {untrack} from "svelte";
import {popupRef,popupDomRef} from "../primitives/popup-dom.svelte.js";
import { CENTER_MIN, clampWidth, computeColumns, RIGHTBAR_DEFAULT_RATIO, RIGHTBAR_MAX_RATIO, RIGHTBAR_MIN, SIDEBAR_AUTO_COLLAPSE, SIDEBAR_COLLAPSED, SIDEBAR_DEFAULT, SIDEBAR_DRAWER_BREAKPOINT } from "../ported/packages/client/ui-layout/src/client/columns.ts";
import {nativeControlProps} from "../primitives/control-dom.js";
import css from "../ported/packages/client/ui-layout/src/client/AppFrame.module.css";
import ForwardSlot from "../ForwardSlot.svelte";
import MainPanel from "./MainPanel.svelte";
import DocumentTitle from "./DocumentTitle.svelte";
import CenterColumn from "./CenterColumn.svelte";
import RightbarColumn from "./RightbarColumn.svelte";
import DragHandle from "./DragHandle.svelte";
import {primaryClick} from "../primitives/control-dom.js";
let { useStore, useSessions, usePanelInfo, useFoldedLandscape, actions, renderSlot, t, }=$props();
let layoutInfo = $derived(useStore(state => state.layoutInfo));
const frameRef=popupDomRef();
let viewport = $derived(layoutInfo.viewportWidth);
let foldedLandscape = $derived(useFoldedLandscape(matches => matches));
let hookInput0 = $derived(actions);
$effect(() => { void hookInput0; void frameRef.current; return untrack(() => {
        const el = frameRef.current;
        if (el === null)
            return;
        let raf = null;
        let disposed = false;
        const measure = () => {
            const width = el.getBoundingClientRect().width;
            if (width > 0)
                actions.setViewportWidth(width);
        };
        measure();
        const observer = new ResizeObserver(() => {
            if (disposed)
                return;
            raf ??= requestAnimationFrame(() => {
                raf = null;
                measure();
            });
        });
        observer.observe(el);
        return () => {
            disposed = true;
            observer.disconnect();
            if (raf !== null)
                cancelAnimationFrame(raf);
        };
    }); });
let narrow = $derived(viewport < SIDEBAR_AUTO_COLLAPSE);
let windowsTitlebar = $derived(document.documentElement.hasAttribute('data-windows-titlebar'));
let drawer = $derived(viewport < SIDEBAR_DRAWER_BREAKPOINT && !windowsTitlebar);
let centeredSidebar = $derived(foldedLandscape && viewport >= SIDEBAR_DRAWER_BREAKPOINT);
let sidebarCollapsed = $derived(narrow ? !layoutInfo.narrowExpanded : layoutInfo.sidebar === 0);
let drawerOpen = $derived(drawer && !sidebarCollapsed);
let previousTransition;
let sidebarTransition=$derived.by(()=>{let sidebarTransition=previousTransition??({ drawer, collapsed: sidebarCollapsed, instant: true });
const setSidebarTransition=next=>{sidebarTransition=next;};
if (sidebarTransition.drawer !== drawer || sidebarTransition.collapsed !== sidebarCollapsed) {
        setSidebarTransition({ drawer, collapsed: sidebarCollapsed, instant: drawer && sidebarCollapsed && sidebarTransition.collapsed });
    }
return previousTransition=sidebarTransition;});
$effect.pre(()=>{void sidebarTransition;});
let sidebarPreference = $derived(sidebarCollapsed
        ? 0
        : layoutInfo.sidebar === 0 ? SIDEBAR_DEFAULT : layoutInfo.sidebar);
let rightbarPreference = $derived(layoutInfo.rightbar ?? viewport * RIGHTBAR_DEFAULT_RATIO);
let darwin = $derived(document.documentElement.dataset.platform === 'darwin');
let collapsedWidth = $derived(drawer || darwin || windowsTitlebar ? 0 : SIDEBAR_COLLAPSED);
let normal = $derived(computeColumns(viewport, !layoutInfo.rightbarShown && narrow ? 0 : sidebarPreference, rightbarPreference, collapsedWidth, centeredSidebar));
let cols = $derived(computeColumns(viewport, drawer ? 0 : sidebarPreference, layoutInfo.rightbarTrack ? rightbarPreference : 0, collapsedWidth, centeredSidebar));
const colsRef = {get current(){return cols;}};
const rightbarWidth = {get current(){return normal.rightbar;}};
const sidebarBase = popupRef(0);
const rightbarBase = popupRef(0);
let dragging = $state.raw(false);
function setDragging(next) { dragging = typeof next==="function" ? next(dragging) : next; }
let animating = $state.raw(0);
function setAnimating(next) { animating = typeof next==="function" ? next(animating) : next; }
let trackToggle = $derived(`${sidebarCollapsed}:${layoutInfo.rightbarTrack}:${centeredSidebar}`);
const previousToggle = popupRef(trackToggle);
const previousViewport = popupRef(viewport);
let animateTracks = $derived(previousViewport.current === viewport && (animating > 0 || previousToggle.current !== trackToggle));
let hookInput1 = $derived(trackToggle);
let hookInput2 = $derived(viewport);
$effect(() => { void hookInput1; void hookInput2; return untrack(() => {
        const viewportChanged = previousViewport.current !== viewport;
        previousViewport.current = viewport;
        if (viewportChanged) {
            previousToggle.current = trackToggle;
            setAnimating(0);
            return;
        }
        if (previousToggle.current === trackToggle)
            return;
        previousToggle.current = trackToggle;
        setAnimating(token => token + 1);
    }); });
let hookInput3 = $derived(animating);
$effect(() => { void hookInput3; return untrack(() => {
        if (animating === 0)
            return;
        const frame = frameRef.current;
        if (frame === null)
            return;
        const settle = () => { setAnimating(0); };
        const onTransitionEnd = (event) => {
            if (event.target === frame && event.propertyName === 'grid-template-columns')
                settle();
        };
        frame.addEventListener('transitionend', onTransitionEnd);
        const timer = setTimeout(settle, 600);
        return () => {
            frame.removeEventListener('transitionend', onTransitionEnd);
            clearTimeout(timer);
        };
    }); });
const onDragEnd = () => { setDragging(false); };
const onSidebarStart = () => { sidebarBase.current = colsRef.current.sidebar; setDragging(true); };
const onSidebarDrag = (dx) => {
        actions.setSidebar(sidebarBase.current + dx);
    };
const onRightbarStart = () => { rightbarBase.current = rightbarWidth.current; setDragging(true); };
const onRightbarDrag = (dx) => {
        actions.setRightbar(rightbarBase.current - dx);
    };
let productTitle=$derived(undefined ?? t('brand.localBuild'));
let rightbarMax = $derived(cols.rightbar === 0 ? 0 : clampWidth(rightbarPreference, RIGHTBAR_MIN, viewport * RIGHTBAR_MAX_RATIO));
let sidebarWidth = $derived(drawer
        ? Math.min(layoutInfo.sidebar || SIDEBAR_DEFAULT, Math.max(0, viewport - 48))
        : cols.sidebar);
let sidebarAnimating = $derived(animateTracks && !dragging);
let sidebar = $derived.by(() => renderSlot('sidebar', {
        collapsed: sidebarCollapsed,
        width: sidebarWidth,
        drawer,
        animating: sidebarAnimating,
    }));
let overlays = $derived.by(() => renderSlot('shell.overlay', {}));
let leading = $derived.by(() => renderSlot('shell.leading', {}));
let leadingMounted = $derived(drawer || darwin && sidebarCollapsed);

</script>
{#snippet main()}<MainPanel usePanelInfo={usePanelInfo} renderSlot={renderSlot}></MainPanel>{/snippet}
<div bind:this={frameRef.current} class={css.frame} style={nativeControlProps({style:{
            ...(windowsTitlebar
                ? { '--dsh-windows-sidebar-width': `${cols.sidebar}px` } : {}),
            gridTemplateColumns: `${cols.sidebar}px minmax(${cols.rightbar === 0 ? 0 : CENTER_MIN}px, 1fr) minmax(0px, ${rightbarMax}px)`,
        }}).style} data-sidebar-collapsed={sidebarCollapsed || undefined} data-sidebar-drawer={drawer || undefined} data-sidebar-instant={drawer && sidebarCollapsed && sidebarTransition.instant || undefined} data-rightbar-collapsed={cols.rightbar === 0 || undefined} data-rightbar-fullscreen={layoutInfo.rightbarFullscreen || undefined} data-rightbar-instant={layoutInfo.rightbarInstant || undefined} data-dragging={dragging || undefined} data-animating={animateTracks || undefined}><DocumentTitle productTitle={productTitle} useSessions={useSessions} usePanelInfo={usePanelInfo}></DocumentTitle>{#if drawer}<div class={css.drawerMask} data-sidebar-mask={true} aria-hidden={"true"} onclick={primaryClick(drawerOpen ? () => { actions.toggleSidebar(); } : undefined)}></div>{/if}<div class={css.sidebarCol} style={nativeControlProps({style:drawer ? { width: sidebarWidth } : undefined}).style} {...nativeControlProps(inertProps(drawer && sidebarCollapsed) ?? {})}><ForwardSlot request={sidebar}/></div><CenterColumn inert={drawerOpen}>{@render main()}</CenterColumn><RightbarColumn inert={drawerOpen}><ForwardSlot request={renderSlot('rightbar', { width: normal.rightbar, viewportWidth: viewport, canShow: normal.rightbar > 0 })} /></RightbarColumn><div class={css.bottomRow} data-shell-bottom={true} {...nativeControlProps(inertProps(drawerOpen) ?? {})}><ForwardSlot request={renderSlot('shell.bottom', {})} /></div><div class={css.overlayLayer} data-shell-overlay={true}><ForwardSlot request={overlays}/></div>{#if leadingMounted}<div class={css.leadingSeat} data-shell-leading={true} {...nativeControlProps(inertProps(drawerOpen) ?? {})}><ForwardSlot request={leading}/></div>{/if}{#if !drawer && !centeredSidebar && !sidebarCollapsed}<DragHandle side={"sidebar"} left={cols.sidebar} onStart={onSidebarStart} onDrag={onSidebarDrag} onEnd={onDragEnd}></DragHandle>{/if}{#if layoutInfo.rightbarShown && !layoutInfo.rightbarFullscreen && normal.rightbar > 0}<DragHandle side={"rightbar"} left={viewport - normal.rightbar} onStart={onRightbarStart} onDrag={onRightbarDrag} onEnd={onDragEnd}></DragHandle>{/if}</div>
