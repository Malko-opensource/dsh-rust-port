<!-- Test probe of a rune module ported from a React hook: `create(() => input)` builds it once, as a component's
     initialization does, and returns {current}, the result as the last flush shows it. `show` projects the current result
     and the first one, which the probe keeps as a caller may keep a result, and `expose` hands the current one to the
     test's steps; `own` hands over the result itself, whose `current` a step may read again, and `queue` a function that
     sets a new input without flushing. -->
<script>
  import { untrack } from 'svelte';
  let { create, input, show, expose, own, queue } = $props();
  // An input queued by a step, which the next flush renders, as a state update in a React batch is; until the next
  // input prop replaces it.
  let queued = $state.raw();
  // The factory is called once, at initialization, as the component that owns a ported hook calls it.
  // svelte-ignore state_referenced_locally
  const result = create(() => queued !== undefined && queued.over === input ? queued.value : input);
  const kept = untrack(() => result.current);
  // svelte-ignore state_referenced_locally
  own(result);
  // svelte-ignore state_referenced_locally
  queue((next) => { queued = { value: next, over: input }; });
  $effect.pre(() => { expose(result.current); });
</script>
<pre>{JSON.stringify(show(result.current))}</pre><pre>{JSON.stringify(show(kept))}</pre>
