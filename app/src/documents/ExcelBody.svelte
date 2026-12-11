<script>
import {untrack} from "svelte";
import {popupRef} from "../primitives/popup-dom.svelte.js";
import Workbook from "./Workbook.svelte";
import {parseExcel} from "./excel/parse.js";
import Button from "../primitives/Button.svelte";
import Tooltip from "../primitives/Tooltip.svelte";
import IconWarningTriangleOutlineRegular from "../ported/packages/client/ui-primitives/src/client/icons/components/IconWarningTriangleOutlineRegular.svelte";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/excel/ExcelBody.module.css";
import fortuneCss from "./Workbook.css?raw";
const scopedStyles = `@scope ([data-excel-preview]) { ${fortuneCss} }`;
let { content, format, limits, t, loading } = $props();
let data = $derived(content.kind === 'bytes' ? content.data : undefined);
let state = $state.raw();
function setState(next) { state = typeof next === 'function' ? next(state) : next; }
let attempt = $state.raw(0);
function setAttempt(next) { attempt = typeof next === 'function' ? next(attempt) : next; }
const workbookRef = popupRef(null);
$effect(() => ((data, format, limits, attempt) => untrack(() => {
        if (data === undefined)
            return;
        const controller = new AbortController();
        setState(undefined);
        void parseExcel(data, format, limits, controller.signal).then((value) => { if (!controller.signal.aborted)
            setState({ data, format, value }); }, (error) => { if (!controller.signal.aborted)
            setState({ data, format, error: error instanceof Error ? error.message : 'invalid' }); });
        return () => { controller.abort(); };
    }))(data, format, limits, attempt));
$effect(() => ((state) => untrack(() => {
        const element = workbookRef.current;
        if (element === null || typeof ResizeObserver === 'undefined')
            return;
        const observer = new ResizeObserver(() => { window.dispatchEvent(new Event('resize')); });
        observer.observe(element);
        return () => { observer.disconnect(); };
    }))(state));
</script>

{#if data === undefined}<p class={css.status} role={"alert"}>{t('invalid')}</p>{:else}
{#if state?.data !== data || state.format !== format}{@render loading()}{:else}
{#if 'error' in state}<div class={css.status} role={"alert"}><span>{t(state.error === 'tooLarge' || state.error === 'timeout' || state.error === 'encoding' ? state.error : 'invalid')}</span><Button size={"sm"} onClick={() => { setAttempt(value => value + 1); }}>{t('retry')}</Button></div>{:else}
{@const hasFormulas = state.value.sheets.some(sheet => sheet.celldata?.some(cell => cell.v?.f !== undefined))}
<section class={css.body} data-excel-preview={true} aria-label={t('title')}><svelte:element this={"style"}>{scopedStyles}</svelte:element>{#if state.value.unsupportedFeatures.length > 0}<div class={css.notice} role={"note"} data-excel-unsupported-notice={true}><IconWarningTriangleOutlineRegular size={16}></IconWarningTriangleOutlineRegular><span>{t('unsupportedNotice', { features: state.value.unsupportedFeatures.map(feature => t(feature)).join(t('featureSeparator')) })}</span></div>{/if}<div bind:this={workbookRef.current} class={`${css.workbook} ${hasFormulas ? css.withFormulaWarning : ''}`}>{#if hasFormulas}<Tooltip portal={true} openOnClick={true} label={t('formulaWarning')} side={"bottom"} delayMs={500}>{#snippet children(attach,anchorEvents)}<button type={"button"} class={css.formulaWarning} aria-label={t('formulaWarning')} data-excel-formula-warning={true} use:attach {...anchorEvents({})}><IconWarningTriangleOutlineRegular size={14}></IconWarningTriangleOutlineRegular></button>{/snippet}</Tooltip>{/if}{#key `${attempt}:${t('language')}`}<Workbook data={state.value.sheets} lang={t('language')} allowEdit={false} showToolbar={false} showFormulaBar={true} showSheetTabs={true} forceCalculation={false} cellContextMenu={['copy']} headerContextMenu={[]} sheetTabContextMenu={[]} filterContextMenu={[]}></Workbook>{/key}</div></section>
{/if}{/if}{/if}
