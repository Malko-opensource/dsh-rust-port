<!-- Desktop host of the `conversation.content` Factory for one opened Session. The desktop shell has no `sessions`
     service and no installed 'session' scope adapter, so FactoryOutlet (which takes its binding from that adapter,
     and whose kit requires it for the Factory's Session children) cannot render the Factory there. This host renders
     the same occurrence over the explicit Session binding its caller builds, as the right sidebar renders its
     per-Session tabs (sidebar-session-host.js:60-66, SidebarTab.svelte); the binding is the slot environment of
     every child entry. Without a registered `conversation.content` Factory it renders `fallback`. -->
<script>
  import {createSubscriber} from 'svelte/reactivity';
  import ConversationOccurrence from './ConversationOccurrence.svelte';
  import {reportFactoryFailure} from '../factory-outlet.js';
  import {StaleAuthorizationError} from '../client-modules/packages/client/ui-slots/src/client/index.js';
  const NAME = 'conversation.content';
  let {host, binding, inputProps, fallback} = $props();
  const watch = $derived.by(() => {
    const face = host;
    return createSubscriber(update => face.subscribeFactory(NAME, update));
  });
  const definition = $derived.by(() => { watch(); return host.factoryOf(NAME); });
  const version = $derived.by(() => { watch(); return host.getFactoryVersion(NAME); });
</script>
{#if definition}
  {#key `${version}:${binding.key}`}
    <div data-plugin={definition.module ?? ''} data-slot-factory={NAME} style="display: contents">
      <!-- As FactoryOutlet: a crashing occurrence is reported and leaves an error anchor (a stale-authorization read
           from an occurrence that is leaving is not a crash and is not reported). -->
      <svelte:boundary onerror={error => {
        if (!(error instanceof StaleAuthorizationError)) reportFactoryFailure(NAME, e => host.reportFactoryError(NAME, definition, e), error);
      }}>
        <ConversationOccurrence {host} {definition} {binding} {inputProps} />
        {#snippet failed()}<div data-plugin="" data-factory-error={NAME}></div>{/snippet}
      </svelte:boundary>
    </div>
  {/key}
{:else}{@render fallback?.()}{/if}
