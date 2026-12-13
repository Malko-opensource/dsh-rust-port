<!-- Test probe of shared/rendered.svelte.js: a pre-effect registered before the helper reads the result in the flush that
     changes it, untracked first (the documented limit), then tracked, then untracked again; the test reads it between
     flushes. -->
<script>
  import { untrack } from 'svelte';
  import { rendered } from '../../../app/src/experimental/shared/rendered.svelte.js';
  let { log } = $props();
  let value = $state(1);
  // Assigned once, after the earlier reader is registered; the reader reads it in later flushes.
  // svelte-ignore non_reactive_update
  let result;
  // Registered before the helper's own pre-effect, so it runs first in a flush.
  $effect.pre(() => {
    const before = untrack(() => result?.current.value);
    log.push(['earlier reader', value, before, result?.current.value, untrack(() => result?.current.value)]);
  });
  result = rendered(() => ({ value }));
  export function set(next) { value = next; }
  export function read() { return result.current.value; }
</script>
<p>{result.current.value}</p>
