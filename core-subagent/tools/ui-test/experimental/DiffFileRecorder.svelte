<!-- The DiffFile port as ChangesView draws it in a swapped spec run, reporting each change of its props to the swapped
     original module's `DiffFile.type` (forge-swap.js), where a spec spies on the inner component of the original's
     memoized section: React renders that inner component when a prop changes identity, and this pre-effect reruns
     when a prop it reads changes, so a spy sees the props each draw had and how often they changed. -->
<script>
  import { untrack } from 'svelte';
  import { diffFileHook } from './forge-swap.js';
  const { Real, ...props } = $props();
  $effect.pre(() => {
    const shown = { ...props };
    untrack(() => { diffFileHook.current?.type(shown); });
  });
</script>
<Real {...props} />
