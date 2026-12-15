<script module>
let resolvedFields, pendingFields;
function loadFields(){ return pendingFields ??= import('./FrontmatterFields.svelte').then(module => resolvedFields=module.default, () => resolvedFields=null); }
</script>
<script>
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/markdown/MarkdownBody.module.css";
let { source } = $props();

const initialFields = resolvedFields;
const fields = initialFields === undefined ? loadFields() : undefined;
</script>

{#snippet verbatim()}<pre class={css.frontmatterSource}>{source}</pre>{/snippet}
<div class={css.frontmatter} data-document-frontmatter>{#if initialFields}{@const Fields=initialFields}<Fields {source} fallback={verbatim}/>{:else if fields}{#await fields}{@render verbatim()}{:then Fields}{#if Fields}<Fields {source} fallback={verbatim}/>{:else}{@render verbatim()}{/if}{/await}{:else}{@render verbatim()}{/if}</div>
