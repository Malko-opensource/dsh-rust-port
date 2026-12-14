<script>
  import SlotContent from './SlotContent.svelte';
  import {getContext} from 'svelte';
  import {createSubscriber} from 'svelte/reactivity';
  import FactoryOccurrence from './FactoryOccurrence.svelte';
  import {factoryPlan,reportFactoryFailure,trackIncarnation,EMPTY_FACTORY_SELECTION} from './factory-outlet.js';
  import {factoryAncestors,currentFactoryBinding} from './factory-scope.js';
  import {slotEnvironment} from './slot-elements.js';
  let {request,fallback}=$props();
  const environment=getContext(slotEnvironment);
  const inherited=getContext(factoryAncestors);
  const ancestors=$derived(inherited?.value ?? new Set());
  const nextAncestors=$derived(new Set(ancestors).add(request.name));
  const watch=$derived.by(()=>{
    const host=environment.host,name=request.name;
    return createSubscriber(update=>host.subscribeFactory(name,update));
  });
  const binding=$derived(currentFactoryBinding(environment.host,environment.binding));
  const incarnation=trackIncarnation();
  const epoch=$derived(incarnation(binding));
  const selected=$derived(request.slots??EMPTY_FACTORY_SELECTION);
  const plan=$derived.by(()=>{
    watch();
    const host=environment.host;
    return factoryPlan(host,request.name,ancestors,selected,binding,epoch,host.getFactoryVersion(request.name));
  });
  const missing=$derived(fallback??request.fallback);
</script>
{#if plan}
  <svelte:element this={plan.Anchor} data-plugin={plan.definition.module??''} data-slot-factory={request.name} style="display: contents">
    {#key plan.key}
      <svelte:boundary onerror={error=>reportFactoryFailure(request.name,e=>environment.host.reportFactoryError(request.name,plan.definition,e),error)}>
        <FactoryOccurrence ancestors={nextAncestors} definition={plan.definition} host={environment.host} {binding} {selected} caller={request.caller} inputProps={request.inputProps}/>
        {#snippet failed()}<svelte:element this={plan.Anchor} data-plugin="" data-factory-error={request.name}/>{/snippet}
      </svelte:boundary>
    {/key}
  </svelte:element>
{:else}<SlotContent value={missing} />{/if}
