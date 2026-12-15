<script>
  import {getContext} from 'svelte';
  import {slotEnvironment} from './slot-elements.js';
  import {factoryOccurrence,currentFactoryBinding} from './factory-scope.js';
  import {localFactoryProps,reportFactoryFailure,trackIncarnation} from './factory-outlet.js';
  let {choice,localProps}=$props();
  const current=getContext(factoryOccurrence)??null;
  const environment=getContext(slotEnvironment);
  const binding=$derived(currentFactoryBinding(choice.host,environment?.binding));
  const advance=trackIncarnation();
  const epoch=$derived(advance(binding));
  const view=$derived(localFactoryProps(choice,current,binding,epoch,localProps));
</script>
{#snippet content()}
  {#key view.localScopeIdentity}
    <svelte:boundary onerror={error=>reportFactoryFailure(choice.localSlotKey,e=>choice.host.reportFactoryError(choice.definition.name,view.localOwner,e),error)}>
      <choice.Selected {...view.props}/>
      {#snippet failed()}<svelte:element this={choice.Anchor} data-plugin="" data-factory-error={choice.localSlotKey}/>{/snippet}
    </svelte:boundary>
  {/key}
{/snippet}
{#if choice.usesFallback}{@render content()}{:else}
  <svelte:element this={choice.Anchor} data-plugin={view.localOwner.module??''} data-slot-factory-children={choice.localSlotKey} style="display: contents">{@render content()}</svelte:element>
{/if}
