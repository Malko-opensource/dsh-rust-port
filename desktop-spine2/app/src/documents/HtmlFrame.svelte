<script>
import LoadingIndicator from "./LoadingIndicator.svelte";
import {createHtmlDocument} from "../ported/packages/client/ui-sidebar-documentpreview/src/client/html/bootstrap.ts";
import {packHtml} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/html/pack.js";
import {createReadHtmlRelative} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/html/read-relative.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/html/HtmlBody.module.css";
import {untrack} from "svelte";
let { data, resourceAddress, readRelated, addResource, setResources, signal, frameName, t } = $props();
let frame = $state.raw(undefined);
function setFrame(next){frame=typeof next==="function"?next(frame):next;}
let effectInput2_0 = $derived(data);
let effectInput3_1 = $derived(readRelated);
let effectInput4_2 = $derived(resourceAddress);
let effectInput5_3 = $derived(addResource);
let effectInput6_4 = $derived(setResources);
let effectInput7_5 = $derived(signal);
$effect(() => { void effectInput2_0; void effectInput3_1; void effectInput4_2; void effectInput5_3; void effectInput6_4; void effectInput7_5; return untrack(() => (((readRelated, resourceAddress, signal, addResource, data, setFrame, setResources) => () => {
        const controller = new AbortController();
        const resources = new Set();
        const readRelative = createReadHtmlRelative(readRelated, resourceAddress, signal, (address) => {
            resources.add(address);
            addResource(address);
        });
        let url;
        void (async () => {
            try {
                const bundle = await packHtml(data, readRelative, controller.signal);
                controller.signal.throwIfAborted();
                const html = createHtmlDocument(bundle);
                url = URL.createObjectURL(new Blob([html], { type: 'text/html' }));
                setFrame({ data, readRelated, url });
            }
            catch {
                if (!controller.signal.aborted)
                    setFrame({ data, readRelated, url: undefined });
            }
            finally {
                if (!controller.signal.aborted && !signal.aborted)
                    setResources([...resources]);
            }
        })();
        return () => {
            controller.abort();
            if (url !== undefined)
                URL.revokeObjectURL(url);
        };
    })(readRelated, resourceAddress, signal, addResource, data, setFrame, setResources))()); });

</script>

{#if frame?.data !== data || frame.readRelated !== readRelated}<LoadingIndicator label={t('loading')}></LoadingIndicator>{:else}{#if frame.url === undefined}<p class={css.status} role={"alert"}>{t('failed')}</p>{:else}{#key frame.url}<iframe name={frameName} class={css.frame} src={frame.url} sandbox="allow-scripts" title={t('frame')} data-html-preview={true}></iframe>{/key}{/if}{/if}
