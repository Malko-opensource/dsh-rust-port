<script>
import clsx from 'clsx';
import { getContext } from 'svelte';
import css from "../ported/packages/client/ui-primitives/src/client/TextShimmer.module.css";
import Content from './Content.svelte';
import { decorativeCopy } from './text-shimmer-context.js';
let { children, className } = $props();
const decorative = getContext(decorativeCopy);
let generated = $derived(decorative === true && typeof children === 'string');
</script>
<span class={clsx(css.text, className)} data-shimmer-text={generated ? children : undefined}>{#if !generated}<Content node={children} />{/if}</span>
