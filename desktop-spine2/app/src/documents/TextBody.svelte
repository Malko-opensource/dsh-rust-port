<script>
import {linesOf} from "./lines.js";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/TextPreview.module.css";
import {nativeControlProps} from "../primitives/control-dom.js";
let { content, useTabInfo } = $props();
let { tab } = $derived(useTabInfo());
let params = $derived(tab.navigation.params);
let target = $derived(params !== undefined && 'line' in params ? params.line : undefined);

</script>

{#if content.kind !== 'text'}{:else}<div class={css.textDocument} data-textpreview-plain={true}>{#each content.pages as page (page.offset)}<pre class={css.page} data-textpreview-page={page.offset}>{#each linesOf(page) as text, index (page.offset + index)}{@const number = page.offset + index}<div class={css.line} data-textpreview-line={number} {...nativeControlProps(number === target ? { 'data-textpreview-target': number } : {} ?? {})}>{text}{'\n'}</div>{/each}</pre>{/each}</div>{/if}
