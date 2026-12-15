<!-- Port of SplitAction in client-ui-forge/src/client/ReviewComposer.tsx: a primary action with an optional second action in its menu. -->
<script>
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  let { disabled, label, run, menuLabel, menu, other } = $props();
  let open = $state(false);
</script>
{#snippet anchor()}<Button size="sm" variant="primary" className={clsx(css.gitArrow)} {disabled} aria-haspopup="menu" aria-expanded={open && !disabled} aria-label={menuLabel} onClick={() => { open = !open; }}><IconChevronDownOutlineRegular size={14} /></Button>{/snippet}
{#snippet item()}<MenuItemButton onSelect={() => { open = false; menu(); }}>{other}</MenuItemButton>{/snippet}
<div class={css.gitAction}><Button size="sm" variant="primary" className={clsx(other !== undefined && css.gitMain)} {disabled} onClick={run}>{label}</Button>{#if other !== undefined}<Menu open={open && !disabled} portal dense align="end" autoFocus onClose={() => { open = false; }} {anchor} children={item} />{/if}</div>
