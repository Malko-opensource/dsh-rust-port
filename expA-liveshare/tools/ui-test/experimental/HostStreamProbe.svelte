<!-- Test probe of review-page/host-stream.svelte.js: shows the read and hands its retry to the test. -->
<script>
  import { createHostStream } from '../../../app/src/experimental/client-ui-forge/review-page/host-stream.svelte.js';
  let { open, streamKey, subscribeReset, expose } = $props();
  const read = createHostStream(() => open, () => streamKey, () => subscribeReset);
  $effect.pre(() => { expose(read); });
</script>
<pre>{JSON.stringify({ frame: read.frame ?? null, stopped: read.stopped })}</pre>
