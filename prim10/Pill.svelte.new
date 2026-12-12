<script>
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Pill.module.css";
import { nativeControlProps, primaryClick } from "./control-dom.js";
let { active = false, className, children, onClick, ...rest } = $props();
</script>
{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}
{#if !onClick}<span class={clsx(css.pill, active && css.active, className)}>{@render controlContent(children)}</span>{:else}<button type="button" class={clsx(css.pill, css.interactive, active && css.active, className)} onclick={primaryClick(onClick)} {...nativeControlProps(rest)}>{@render controlContent(children)}</button>{/if}
