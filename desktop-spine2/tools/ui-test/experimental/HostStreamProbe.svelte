<!-- Test probe of review-page/host-stream.svelte.js: shows the read and the first result, and hands its retry to the test. -->
<script>
  import { createHostStream } from '../../../app/src/experimental/client-ui-forge/review-page/host-stream.svelte.js';
  let { open, streamKey, subscribeReset, expose } = $props();
  const read = createHostStream(() => open, () => streamKey, () => subscribeReset);
  // The first result, kept as a caller may keep one: it keeps its values, as React's does.
  const kept = read.current;
  $effect.pre(() => { expose(read.current); });
</script>
<pre>{JSON.stringify({ frame: read.current.frame ?? null, stopped: read.current.stopped })}</pre><pre>{JSON.stringify({ frame: kept.frame ?? null, stopped: kept.stopped })}</pre>
