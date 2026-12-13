<!-- The model-menu-pane spec's conversation.input.model.options occupant (model-menu-pane.client.spec.tsx setup). -->
<script>
  import {probe} from './probes.js';
  let {locked, openPane, dismiss} = $props();
  // The spec reads the owner's dismiss from its renderSlot spy; the probe hands it over.
  probe.dismiss = () => dismiss();
</script>
<button type="button" role="menuitem" data-model-menu-pane="fixture" disabled={locked} onclick={() => { openPane({key:'fixture', title:'Fixture settings'}); }}>Fixture settings</button>{#if probe.extra}<div tabindex="0" data-testid="tabbable"><span>Tabbable option</span></div><a href="#fixture">Fixture link</a><span>Plain option text</span>{/if}
