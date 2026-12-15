<script>
import {PdfWorkerFailure} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/pdf/errors.ts";
import {renderPdfPage} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/pdf/document.js";
import {pdfTextRenderer} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/pdf/text.js";
import Button from "../primitives/Button.svelte";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/pdf/PdfBody.module.css";
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import {nativeControlProps} from "../primitives/control-dom.js";
let { document, page, requested: initiallyRequested, onVisible, signal, onWidth, zoom, zoomSurfaceClass, t } = $props();
const host = popupRef(untrack(() => null));
const canvas = popupRef(untrack(() => null));
const text = popupRef(untrack(() => null));
let width = $state.raw(undefined);
function setWidth(next){width=typeof next==="function"?next(width):next;}
let requested = $state.raw(untrack(() => initiallyRequested));
function setRequested(next){requested=typeof next==="function"?next(requested):next;}
let visible = $state.raw(untrack(() => initiallyRequested));
function setVisible(next){visible=typeof next==="function"?next(visible):next;}
const renderedZoom = popupRef(untrack(() => undefined));
const pendingRender = popupRef(untrack(() => Promise.resolve()));
const textTask = popupRef(untrack(() => undefined));
let state = $state.raw(untrack(() => 'loading'));
function setState(next){state=typeof next==="function"?next(state):next;}
let failure = $state.raw(undefined);
function setFailure(next){failure=typeof next==="function"?next(failure):next;}
let attempt = $state.raw(untrack(() => 0));
function setAttempt(next){attempt=typeof next==="function"?next(attempt):next;}
let effectInput18_0 = $derived(page);
let effectInput19_1 = $derived(onVisible);
let effectInput20_2 = $derived(state);
$effect(() => { void effectInput18_0; void effectInput19_1; void effectInput20_2; return untrack(() => (((state, canvas, host, setRequested, setVisible, onVisible, page) => () => {
        const node = state === 'ready' ? canvas.current : host.current;
        if (typeof IntersectionObserver === 'undefined') {
            setRequested(true);
            setVisible(true);
            return;
        }
        let disposed = false;
        const observer = new IntersectionObserver((entries) => {
            if (disposed)
                return;
            const intersects = entries.some(entry => entry.isIntersecting);
            setVisible(intersects);
            if (!intersects)
                return;
            setRequested(true);
            onVisible(page);
        }, { rootMargin: '100% 0px' });
        observer.observe(node);
        return () => {
            disposed = true;
            observer.disconnect();
        };
    })(state, canvas, host, setRequested, setVisible, onVisible, page))()); });
$effect(() => {  return untrack(() => (((textTask) => () => () => { textTask.current?.cancel(); })(textTask))()); });
let effectInput23_0 = $derived(document);
let effectInput24_1 = $derived(page);
let effectInput25_2 = $derived(requested);
let effectInput26_3 = $derived(visible);
let effectInput27_4 = $derived(zoom);
let effectInput28_5 = $derived(signal);
let effectInput29_6 = $derived(attempt);
let effectInput30_7 = $derived(onWidth);
$effect(() => { void effectInput23_0; void effectInput24_1; void effectInput25_2; void effectInput26_3; void effectInput27_4; void effectInput28_5; void effectInput29_6; void effectInput30_7; return untrack(() => (((requested, setFailure, renderedZoom, visible, zoom, canvas, signal, pendingRender, document, page, textTask, text, setWidth, onWidth, setState) => () => {
        if (!requested)
            return;
        setFailure(undefined);
        if (renderedZoom.current !== undefined && (!visible || renderedZoom.current === zoom))
            return;
        const node = canvas.current;
        const lifetime = new AbortController();
        const renderSignal = AbortSignal.any([lifetime.signal, signal]);
        let newText;
        pendingRender.current = pendingRender.current.then(async () => {
            renderSignal.throwIfAborted();
            const buffer = node.ownerDocument.createElement('canvas');
            try {
                const size = await renderPdfPage(document, page, buffer, renderSignal, window.devicePixelRatio * zoom, textTask.current === undefined ? (pdfPage, viewport) => {
                    newText = pdfTextRenderer(text.current)(pdfPage, viewport);
                    return newText;
                } : undefined);
                renderSignal.throwIfAborted();
                const context = node.getContext('2d');
                if (context === null)
                    throw new Error('PDF canvas has no 2D context');
                node.width = buffer.width;
                node.height = buffer.height;
                node.style.setProperty('--pdf-page-width', `${size.width}px`);
                node.style.setProperty('--pdf-page-height', `${size.height}px`);
                context.drawImage(buffer, 0, 0);
                textTask.current ??= newText;
                newText = undefined;
                renderedZoom.current = zoom;
                setWidth(size.width);
                onWidth?.(size.width);
                setState('ready');
            }
            finally {
                buffer.width = buffer.height = 0;
                newText?.cancel();
            }
        }).catch((error) => { if (!renderSignal.aborted)
            setFailure({ error }); });
        return () => { lifetime.abort(); newText?.cancel(); };
    })(requested, setFailure, renderedZoom, visible, zoom, canvas, signal, pendingRender, document, page, textTask, text, setWidth, onWidth, setState))()); });
function failureText(error, t) {
    if (error instanceof PdfWorkerFailure)
        return t('workerFailed');
    if (error instanceof Error && error.name === 'PasswordException')
        return t('password');
    return t('failed', { message: error instanceof Error ? error.message : String(error) });
}
</script>

<div bind:this={host.current} class={css.page} data-pdf-page={page}>{#if failure === undefined && state !== 'ready'}{#if requested}<div class={css.placeholder} role={"status"} aria-label={t('rendering')}></div>{:else}<div class={css.placeholder}></div>{/if}{/if}{#if failure !== undefined}<div class={css.status} role={"alert"}><span>{failureText(failure.error, t)}</span><Button size={"sm"} onClick={() => { setAttempt(value => value + 1); }}>{t('retry')}</Button></div>{/if}<div class={`${css.surface} ${zoomSurfaceClass}`} data-document-zoom-surface={true} style={nativeControlProps({style:{ '--document-zoom-width': `${width ?? 0}px` }}).style} hidden={state !== 'ready'}><canvas bind:this={canvas.current} class={css.canvas} role={"img"} aria-label={t('pageImage', { page })}></canvas><div bind:this={text.current} class={css.text} data-pdf-text={true}></div></div></div>
