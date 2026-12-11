<!-- Parity probe: the Svelte Tooltip takes an anchor snippet (attach, anchorEvents) where React clones one child element. -->
<script>
import Tooltip from '../../app/src/primitives/Tooltip.svelte';
let { anchorText = 'anchor', ...props } = $props();
</script>
<Tooltip {...props}>{#snippet children(attach, events)}<button type="button" use:attach {...events({})}>{anchorText}</button>{/snippet}</Tooltip>
