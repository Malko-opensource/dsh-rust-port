<script>
  import SlotContent from './SlotContent.svelte';
  import { createSubscriber } from 'svelte/reactivity';
  import { selectSlot, reportSlotError } from './slot-dispatch.js';

  let { host, slot, scopeKey, occupant, fallback, children } = $props();
  const outletKey = $derived(slot.slotKey);
  const locale = $derived(host.locale);
  const slotVersion = $derived.by(() => {
    const key = outletKey, registry = host;
    return createSubscriber(update => registry.subscribe(key,update));
  });
  const localeVersion = $derived.by(() => {
    const face = locale;
    return createSubscriber(update => face?.subscribe(update));
  });
  const view = $derived.by(() => {
    slotVersion();
    localeVersion();
    const placeholder = fallback ?? slot.opts?.fallback;
    const inner = children ?? slot.opts?.children;
    const asContent = value => typeof value === 'function' ? {kind:'snippet',snippet:value} : value;
    const opts = placeholder == null && inner == null ? slot.opts : {...slot.opts,
      ...(placeholder != null ? {fallback:asContent(placeholder)} : {}),
      ...(inner != null ? {children:asContent(inner)} : {})};
    return selectSlot(host, {...slot,opts}, {key:scopeKey});
  });
</script>

{#snippet content(node)}
  {#if node != null && typeof node !== 'boolean'}
    {#if typeof node === 'number' || typeof node === 'string' || typeof node === 'bigint'}{node}
    {:else if Array.isArray(node)}{@render sequence(node)}
    {:else if node.kind === 'anchor'}
      <svelte:element this={node.tag} {...node.attrs}>{@render sequence(node.children)}</svelte:element>
    {:else if node.kind === 'fragment'}
      {@render sequence(node.children)}
    {:else if node.kind === 'snippet'}
      {@render node.snippet()}
    {:else if node.kind === 'barrier'}
      <svelte:boundary onerror={node.propagate}>{@render content(node.children)}</svelte:boundary>
    {:else if node.kind === 'layer'}
      {#key node.identity}
        {#snippet inner()}{@render content(node.inner)}{/snippet}
        <svelte:boundary onerror={error => reportSlotError(outletKey,node.onEntryError,error)}>
          {#if occupant}{@render occupant(node.entry,node.owner,node,inner)}
          {:else}<node.entry.component {...node.owner} children={inner}/>{/if}
          {#snippet failed()}{@render inner()}{/snippet}
        </svelte:boundary>
      {/key}
    {:else if node.kind === 'entry'}
      <svelte:boundary onerror={error => reportSlotError(outletKey,node.onEntryError,error)}>
        {#if occupant}{@render occupant(node.entry,node.owner,node)}{:else}<node.entry.component {...node.owner}/>{/if}
        {#snippet failed()}<svelte:element this={view.tag} data-plugin="" data-slot-error={outletKey} />{/snippet}
      </svelte:boundary>
    {:else}<SlotContent value={node} />
    {/if}
  {/if}
{/snippet}

{#snippet sequence(children)}
  {#each children as child, i (child?.key === undefined ? 'position:'+i : 'key:'+child.key)}
    {@render content(child)}
  {/each}
{/snippet}

{@render content(view)}
