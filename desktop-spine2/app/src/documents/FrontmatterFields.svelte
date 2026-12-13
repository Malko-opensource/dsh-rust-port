<script>
import {isMap,isNode,isScalar,parseDocument} from "yaml";
import css from "../ported/packages/client/ui-sidebar-documentpreview/src/client/markdown/frontmatter-fields.module.css";
import {untrack} from "svelte";
let { source, fallback } = $props();
let fields = $derived.by(() => { void (source); return untrack(() => (((source) => () => parseFields(source))(source))()); });
function parseFields(source) {
    const parsed = parseDocument(source);
    if (parsed.errors.length > 0)
        return undefined;
    if (parsed.contents === null)
        return [];
    if (!isMap(parsed.contents))
        return undefined;
    return parsed.contents.items.map(({ key, value }) => ({
        key: nodeText(source, key),
        value: nodeText(source, value),
        block: isNode(value) && !isScalar(value),
    }));
}
function nodeText(source, node) {
    if (isScalar(node) && typeof node.value === 'string')
        return node.value.trimEnd();
    if (!isNode(node))
        return '';
    const [start, end] = node.range ?? [0, 0];
    const indent = start - source.lastIndexOf('\n', start - 1) - 1;
    return source.slice(start, end).replace(new RegExp(`\\n {0,${indent}}`, 'gu'), '\n').trimEnd();
}
</script>

{#if fields === undefined}{@render fallback?.()}{:else}{#if fields.length === 0}{:else}<dl class={css.fields}>{#each fields as field, index (index)}<div class={css.field}><dt class={css.key}>{field.key}</dt><dd class={field.block ? css.block : css.value}>{field.value}</dd></div>{/each}</dl>{/if}{/if}
