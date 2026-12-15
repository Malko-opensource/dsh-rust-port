<!-- Port of CardMenu in client-ui-forge/src/client/ReviewThreads.tsx: the button that ends a card's header row, with its menu. -->
<script>
  import Menu from '../../primitives/Menu.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { IconEllipsisOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { label, items, select, disabled = false } = $props();
  let open = $state(false);
</script>
{#snippet anchor()}<span class={css.menuAnchor}><Tooltip {label} side="bottom" delayMs={500}>{#snippet children(attach, events)}<button type="button" class={css.icon} {disabled} aria-label={label} aria-haspopup="menu" aria-expanded={open && !disabled} use:attach {...events({ onclick: () => { open = !open; } })}><IconEllipsisOutlineRegular size={14} /></button>{/snippet}</Tooltip></span>{/snippet}
<Menu open={open && !disabled} portal dense align="end" autoFocus onClose={() => { open = false; }} {items} onSelect={(id) => { open = false; select(id); }} {anchor} />
