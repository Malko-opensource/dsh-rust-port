<script>
  import {getContext} from 'svelte';
  import ChildOutlet from './ChildOutlet.svelte';
  import SlotEntry from './SlotEntry.svelte';
  import {slotEnvironment} from './slot-elements.js';
  let {slot:legacy,request=legacy,fallback,children} = $props();
  const environment = getContext(slotEnvironment);
</script>
<ChildOutlet host={environment.host} scopeKey={environment.binding?.key} slot={request} {fallback} {children}>
  {#snippet occupant(entry,owner,node,inner)}
    <SlotEntry host={environment.host} binding={environment.binding} slotKey={request.slotKey} {entry} {owner}
      hookContext={node.hookContext} hasHookContext={node.hasHookContext} children={inner} />
  {/snippet}
</ChildOutlet>
