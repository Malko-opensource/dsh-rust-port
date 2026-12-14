<script>
import { setContext } from 'svelte';
import { decorativeCopy } from './text-shimmer-context.js';
let { value, children } = $props();
// The provider value is fixed per copy (false for the base copy, true for the decorative copy).
// svelte-ignore state_referenced_locally
setContext(decorativeCopy, value);
</script>
{@render children()}
