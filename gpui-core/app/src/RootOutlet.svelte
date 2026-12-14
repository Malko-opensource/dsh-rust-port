<script>
  import SlotEntry from './SlotEntry.svelte';
  import {snapshot} from './sidebar-snapshot.js';
  import { boundRenderSlot, boundRenderSlotChain } from './slot-dispatch.js';
  import { createSubscriber } from 'svelte/reactivity';
  import { SlotAssemblyError } from './ported/packages/client/ui-renderer/src/client/errors.ts';
  import { rootName, absentRootMessage } from './root-slot-contract.js';

  let { registry, owner } = $props();
  const subscribe = $derived(createSubscriber(update => registry.subscribe(rootName, update)));
  const binding = $derived.by(() => {
    snapshot(registry.scopeRevision);
    return snapshot(registry.scope?.('session-maybe')?.current);
  });
  const winner = $derived.by(() => {
    subscribe();
    snapshot(registry.locale);
    const entry = registry.entriesOfSlot(rootName)[0];
    if (!entry && !(registry.entriesOf ? registry.entriesOf(rootName) : registry.entries(rootName)).length) throw new SlotAssemblyError(absentRootMessage);
    return entry;
  });

  function childBindings(entry) {
    if (!entry.children) return {};
    const bindings = {renderSlot:boundRenderSlot(registry,entry)};
    if (Object.values(entry.children).some(child => child.kind === 'chain')) bindings.renderSlotChain = boundRenderSlotChain(registry,entry);
    return bindings;
  }

  function report(entry, error) {
    if (error instanceof SlotAssemblyError) throw error;
    registry.reportEntryError(rootName, entry, error, { abdicate: true });
  }
</script>

{#if winner}
  {@const entry = winner}
  <div data-plugin={entry.module ?? ''} data-slot={rootName} style="display: contents">
    {#key entry}
      <svelte:boundary onerror={(error) => report(entry, error)}>
        {#if registry.root}
          <SlotEntry host={registry} slotKey={rootName} {binding} {entry} {owner} />
        {:else}
          <entry.component {...childBindings(entry)} {...owner} />
        {/if}
        {#snippet failed()}<div data-plugin="" data-slot-error={rootName}></div>{/snippet}
      </svelte:boundary>
    {/key}
  </div>
{:else}
  <div data-plugin="" data-slot-error={rootName}></div>
{/if}
