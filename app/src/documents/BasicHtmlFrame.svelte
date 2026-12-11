<script>
import {createBasicHtmlDocument} from "../client-modules/packages/client/ui-sidebar-documentpreview/src/client/html/basic-document.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/html/HtmlBody.module.css";
import {untrack} from "svelte";
let { data, frameName, t } = $props();
let html = $derived.by(() => { void (data); return untrack(() => (((data) => () => {
        try {
            return createBasicHtmlDocument(data);
        }
        catch {
            return undefined;
        }
    })(data))()); });

</script>

{#if html === undefined}<p class={css.status} role={"alert"}>{t('failed')}</p>{:else}<iframe name={frameName} class={css.frame} srcdoc={html} sandbox="" title={t('frame')} data-html-preview={true}></iframe>{/if}
