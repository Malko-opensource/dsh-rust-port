<!-- Port of DiffFenceLayer (ui-chat fence/FenceLayers.tsx @841f76d): a `diff` or `patch` fence shows unified-diff rows
     in place of the inner code block, with the Chat locale's code-block labels. -->
<script>
  import FenceCodeBlock from '../primitives/FenceCodeBlock.svelte';
  import {markdownLabels} from '../client-modules/packages/client/ui-chat/src/client/markdown-labels.js';
  let {lang, code, streaming, t} = $props();
  const labels = $derived(markdownLabels(t).code);
</script>

<FenceCodeBlock {lang} {code} {streaming} {labels} diff />
