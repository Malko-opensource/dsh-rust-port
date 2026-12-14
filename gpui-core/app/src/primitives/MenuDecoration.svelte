<script>
import css from "../ported/packages/client/ui-primitives/src/client/Menu.module.css";
let {entry}=$props();
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
{#if entry.type === 'separator'}<div class={css.separator} role={"separator"}></div>{:else}<div class={css.label} role={"presentation"}>{@render renderValue(entry.text)}</div>{/if}
