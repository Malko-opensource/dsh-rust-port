<script>
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/Input.module.css";
import { controlAction, controlRef, nativeControlProps } from "./control-dom.js";
let { icon, className, ref, attach, element = $bindable(), ...rest } = $props();
</script>
{#snippet controlContent(node)}{#if typeof node === "function"}{@render node()}{:else if Array.isArray(node)}{#each node as part}{@render controlContent(part)}{/each}{:else if typeof node === "string" || typeof node === "number" || typeof node === "bigint"}{node}{/if}{/snippet}
<span class={clsx(css.wrap, className)}>{#if icon != null}<span class={css.icon}>{@render controlContent(icon)}</span>{/if}<input {@attach controlRef(ref)} bind:this={element} {@attach controlAction(attach)} class={css.input} {...nativeControlProps(rest)} /></span>
