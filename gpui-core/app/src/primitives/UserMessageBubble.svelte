<script module lang="ts">
type ControlContent = import('svelte').Snippet | string | number | bigint | boolean | null | undefined | readonly ControlContent[];
export type UserMessageBubbleProps = Omit<import('svelte/elements').HTMLAttributes<HTMLDivElement>, 'children'> & { className?: string; children?: ControlContent };
</script>
<script lang="ts">
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/UserMessageBubble.module.css";
import { nativeControlProps } from "./control-dom.js";
let { className, children, ...props } = $props();
</script>
{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}
<div {...nativeControlProps(props)} class={clsx(css.bubble, className)}>{@render controlContent(children)}</div>
