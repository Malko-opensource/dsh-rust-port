<script>
  import SlotContent from './SlotContent.svelte';
  import {getContext,setContext} from 'svelte';
  import {snapshot} from './sidebar-snapshot.js';
  import {slotEnvironment} from './slot-elements.js';
  let {adapter,areaProps}=$props();
  const inherited=getContext(slotEnvironment);
  const resolved=$derived(snapshot(adapter.bindingSource(areaProps.session)));
  const binding=$derived.by(()=>{
    const target=resolved;
    return Object.hasOwn(areaProps,'session')?target:inherited.binding;
  });
  setContext(slotEnvironment,{get host(){return inherited.host;},get binding(){return binding;}});
  const content=$derived(adapter.renderArea(binding,areaProps));
</script>
<SlotContent value={content} />
