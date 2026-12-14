<!-- Port of CardMenu in client-ui-forge/src/client/ChangeRequestCard.tsx: view, open on the host, copy, mark ready, remove. -->
<script>
  import Menu from '../../primitives/Menu.svelte';
  import {
    IconCheckCircleOutlineRegular, IconCloseOutlineRegular, IconCopyOutlineRegular, IconEllipsisOutlineRegular, IconFilesDiffOutlineRegular,
  } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ForgeGlyph from './ForgeGlyph.svelte';
  import { openOnLabel } from './change-request-card.js';
  let { entry, snapshot, name, url, actions, t } = $props();
  let open = $state(false);
  // One ready request at a time: the item stays disabled until the previous one settles.
  let busy = $state(false);
  const ready = $derived(actions.markReady !== undefined && snapshot?.state === 'open' && snapshot.draft
    ? () => {
      busy = true;
      void actions.markReady(entry).finally(() => { busy = false; });
    }
    : undefined);
  // Each item carries the action it runs, so a selection never reaches another item's action.
  const choices = $derived([
    ...actions.viewChanges !== undefined && snapshot !== null && entry.ref !== null ? [{
      item: { id: 'changes', label: t('change.viewChanges'), icon: filesIcon },
      run: () => { actions.viewChanges(entry); },
    }] : [],
    { item: { id: 'open', label: openOnLabel(t, entry.forge?.label ?? null), icon: forgeIcon }, run: () => { actions.openLink(url); } },
    { item: { id: 'copy', label: t('change.copy'), icon: copyIcon }, run: () => { actions.copyLink(url); } },
    ...ready === undefined ? [] : [{ item: { id: 'ready', label: t('change.markReady'), icon: readyIcon, disabled: busy }, run: ready }],
    ...actions.remove === undefined ? [] : [{
      item: { id: 'remove', label: t('change.remove'), icon: removeIcon, danger: true },
      run: () => { actions.remove(entry); },
    }],
  ]);
  // Removing sits apart from the other actions.
  const items = $derived(choices.flatMap(({ item }) => item.id === 'remove' ? [{ type: 'separator', id: 'remove-separator' }, item] : [item]));
  const select = (id) => {
    open = false;
    for (const choice of choices) if (choice.item.id === id) choice.run();
  };
</script>
{#snippet filesIcon()}<IconFilesDiffOutlineRegular size={14} />{/snippet}
{#snippet forgeIcon()}<ForgeGlyph forge={entry.forge?.forge ?? null} />{/snippet}
{#snippet copyIcon()}<IconCopyOutlineRegular size={14} />{/snippet}
{#snippet readyIcon()}<IconCheckCircleOutlineRegular size={14} />{/snippet}
{#snippet removeIcon()}<IconCloseOutlineRegular size={14} />{/snippet}
{#snippet anchor()}<button type="button" aria-label={t('change.actions', { name })} aria-haspopup="menu" aria-expanded={open} onclick={() => { open = !open; }}><IconEllipsisOutlineRegular size={16} /></button>{/snippet}
<Menu {open} onClose={() => { open = false; }} portal align="end" {anchor} {items} onSelect={select} />
