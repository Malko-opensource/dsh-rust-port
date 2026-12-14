<script module>
const DEFAULT_PDF_VIEW = { page: 1 };
const FIT_WIDTH = { kind: 'fit-width' };
</script>
<script>
import {openPdf} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/pdf/runtime.js";
import {PdfWorkerFailure} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/pdf/errors.ts";
import PdfPage from "./PdfPage.svelte";
import Button from "../primitives/Button.svelte";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/pdf/PdfBody.module.css";
import {untrack} from "svelte";
let props = $props();
let { tab } = $derived(props.useTabInfo());
let view = $derived(props.useStore(state => state.byTab[tab.id] ?? DEFAULT_PDF_VIEW));
let data = $derived(props.content.kind === 'bytes' ? props.content.data : undefined);
let load = $state.raw(undefined);
function setLoad(next){load=typeof next==="function"?next(load):next;}
let attempt = $state.raw(untrack(() => 0));
function setAttempt(next){attempt=typeof next==="function"?next(attempt):next;}
let pageWidth = $state.raw(undefined);
function setPageWidth(next){pageWidth=typeof next==="function"?next(pageWidth):next;}
let renderZoom = $state.raw(untrack(() => 1));
function setRenderZoom(next){renderZoom=typeof next==="function"?next(renderZoom):next;}
let { retainTab, actions, t, ZoomViewport, zoomSurfaceClass } = $derived(props);
let preference = $derived(view.zoom ?? FIT_WIDTH);
let labels = $derived({
        controls: t('zoomControls'), menu: t('zoomMenu'), out: t('zoomOut'), into: t('zoomIn'),
        fitWidth: t('zoomFitWidth'), value: percent => t('zoomValue', { percent }),
    });
let pageVisible = $derived.by(() => { void (actions); void (tab.id); return untrack(() => ((actions, tab) => (page) => {
        actions.page(tab.id, page);
    })(actions, tab)); });
let setPreference = $derived.by(() => { void (actions); void (tab.id); return untrack(() => ((actions, tab) => (value) => {
        actions.zoom(tab.id, value);
    })(actions, tab)); });
let effectInput16_0 = $derived(retainTab);
let effectInput17_1 = $derived(tab.id);
let effectInput18_2 = $derived(tab.signal);
$effect(() => { void effectInput16_0; void effectInput17_1; void effectInput18_2; return untrack(() => (((retainTab, tab) => () => { retainTab(tab.id, tab.signal); })(retainTab, tab))()); });
let effectInput20_0 = $derived(data);
let effectInput21_1 = $derived(tab.signal);
let effectInput22_2 = $derived(attempt);
$effect(() => { void effectInput20_0; void effectInput21_1; void effectInput22_2; return untrack(() => (((data, tab, setLoad) => () => {
        if (data === undefined || tab.signal.aborted)
            return;
        const lifetime = new AbortController();
        const signal = AbortSignal.any([lifetime.signal, tab.signal]);
        setLoad(undefined);
        const session = openPdf(data, signal, (error) => {
            if (!signal.aborted)
                setLoad({ kind: 'failed', data, error });
        });
        void session.document.then((document) => { if (!signal.aborted)
            setLoad({ kind: 'loaded', data, document }); }, (error) => { if (!signal.aborted)
            setLoad({ kind: 'failed', data, error }); });
        return () => {
            lifetime.abort();
            void session.dispose();
        };
    })(data, tab, setLoad))()); });
function failureText(error, t) {
    if (error instanceof PdfWorkerFailure)
        return t('workerFailed');
    if (error instanceof Error && error.name === 'PasswordException')
        return t('password');
    return t('failed', { message: error instanceof Error ? error.message : String(error) });
}
</script>

{#if data === undefined}<p class={css.status} role={"alert"}>{t('unsupported')}</p>{:else}{#if load?.data !== data}{@render props.loading()}{:else}{#if load.kind === 'failed'}<div class={css.status} role={"alert"}><span>{failureText(load.error, t)}</span><Button size={"sm"} onClick={() => { setAttempt(value => value + 1); }}>{t('retry')}</Button></div>{:else}<ZoomViewport preference={preference} intrinsicWidth={pageWidth} horizontalInset={24} labels={labels} signal={tab.signal} scrollportRef={props.scrollportRef} onPreference={setPreference} onRenderZoom={setRenderZoom}><section class={css.body} data-pdf-preview={true}>{#each Array.from({ length: load.document.numPages }) as _, index (index)}<PdfPage document={load.document} page={index + 1} requested={index === 0 || view.page === index + 1} onVisible={pageVisible} signal={tab.signal} onWidth={index === 0 ? setPageWidth : undefined} zoom={renderZoom} zoomSurfaceClass={zoomSurfaceClass} t={t}></PdfPage>{/each}</section></ZoomViewport>{/if}{/if}{/if}
