<script lang="ts">
import { setContext } from 'svelte';
import { createHoverCardGroup, hoverCardGroup } from './hover-card-group.js';
import Content from './Content.svelte';
/**
 * Share first-display dwell across a list and its active portal, including the card's existing pointer grace.
 * children: list contents (snippet), including opted-in HoverCards. as: physical container tag, 'div' or 'span'.
 */
let { children, className, as = 'div' } = $props();
let container = $state(null);
const group = createHoverCardGroup(() => container);
setContext(hoverCardGroup, group);
</script>
<svelte:element this={as} bind:this={container} class={className} onpointerovercapture={group.pointerOver} onpointeroutcapture={group.pointerOut}><Content node={children} /></svelte:element>
