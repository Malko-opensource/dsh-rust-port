<!-- The model-menu-pane spec's conversation.input.model.pane occupant; autoFocus as React commits it (focus, no attribute). -->
<script>
  import {probe} from './probes.js';
  let {locked} = $props();
  const autoFocus = node => { if (probe.autoFocus) node.focus(); };
</script>
<button type="button" role="switch" aria-checked="false" disabled={locked} {@attach autoFocus} onclick={() => { probe.change(); }}>Fixture setting</button><p>Fixture explanation</p>
