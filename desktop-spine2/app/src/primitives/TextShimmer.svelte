<script module lang="ts">
/** Text and activity supplied by the owning row. */
export interface TextShimmerProps {
  /** Text, or a snippet whose text sits in nested TextShimmer instances. No effects or element ids. */
  children: unknown
  /** Whether to animate; nested instances share the containing row's activity. */
  active?: boolean | undefined
  className?: string | undefined
  /** Layout class applied equally to the base and decorative content. */
  contentClassName?: string | undefined
}
</script>
<script lang="ts">
import clsx from 'clsx';
import { getContext } from 'svelte';
import css from "../ported/packages/client/ui-primitives/src/client/TextShimmer.module.css";
import Content from './Content.svelte';
import ShimmerScope from './ShimmerScope.svelte';
import ShimmerText from './ShimmerText.svelte';
import { decorativeCopy } from './text-shimmer-context.js';
let { children, active = false, className, contentClassName } = $props();
// A nested instance renders only its text; the outer instance owns both copies.
const decorative = getContext(decorativeCopy);
</script>
{#snippet content()}{#if typeof children === 'string'}<ShimmerText {children} />{:else}<Content node={children} />{/if}{/snippet}
{#if decorative !== undefined}<ShimmerText {className} {children} />{:else}<span class={clsx(css.root, className)} data-shimmer={active || undefined}><ShimmerScope value={false}><span class={clsx(css.content, contentClassName)}>{@render content()}</span></ShimmerScope>{#if active}<span class={css.decoration} aria-hidden="true" inert><span class={css.sweep}><ShimmerScope value={true}><span class={clsx(css.content, css.highlight, contentClassName)}>{@render content()}</span></ShimmerScope></span></span>{/if}</span>{/if}
