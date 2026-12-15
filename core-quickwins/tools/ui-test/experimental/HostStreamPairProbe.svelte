<!-- Test probe of review-page/host-stream.svelte.js: two reads in one component sharing their reset, as the review page's
     lists and detail do. Shows both reads and hands the first to the test. -->
<script>
  import { createHostStream } from '../../../app/src/experimental/client-ui-forge/review-page/host-stream.svelte.js';
  let { open, streamKey, subscribeReset, expose } = $props();
  const lists = createHostStream(() => open, () => streamKey, () => subscribeReset);
  const detail = createHostStream(() => open, () => streamKey + ' detail', () => subscribeReset);
  $effect.pre(() => { expose(lists.current); });
</script>
<pre>{JSON.stringify({ frame: lists.current.frame ?? null, stopped: lists.current.stopped })}</pre><pre>{JSON.stringify({ frame: detail.current.frame ?? null, stopped: detail.current.stopped })}</pre>
