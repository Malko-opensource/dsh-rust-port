<script module lang="ts">
export type ButtonVariant = 'primary' | 'ghost' | 'outline' | 'toolbar'
</script>
<script lang="ts">
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Button.module.css";
import { controlAction, controlRef, nativeControlProps } from "./control-dom.js";
let { variant = 'ghost', size = 'md', icon, className, children, ref, attach, element = $bindable(), ...rest } = $props();
</script>
{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}
<button {@attach controlRef(ref)} bind:this={element} {@attach controlAction(attach)} type="button" class={clsx(css.button, css[variant], css[size], className)} {...nativeControlProps(rest)}>{#if icon != null}<span class={css.icon}>{@render controlContent(icon)}</span>{/if}{@render controlContent(children)}</button>
