<!-- Port of ScopeMenu in client-ui-forge/src/client/ChangesTab.tsx: the local changes view's scope picker. -->
<script>
  import Menu from '../../primitives/Menu.svelte';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { SCOPE_LABEL } from './changes-view.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  let { scope, choose, t } = $props();
  let open = $state(false);
  const items = $derived([
    { id: 'uncommitted', label: t(SCOPE_LABEL.uncommitted) },
    { id: 'unstaged', label: t(SCOPE_LABEL.unstaged) },
    { id: 'staged', label: t(SCOPE_LABEL.staged) },
    { type: 'separator', id: 'separator' },
    { id: 'branch', label: t(SCOPE_LABEL.branch) },
  ]);
</script>
{#snippet anchor()}<button type="button" class={css.select} aria-haspopup="menu" aria-expanded={open} data-forge-scope={scope} onclick={() => { open = !open; }}>{t(SCOPE_LABEL[scope])}<IconChevronDownOutlineRegular size={12} /></button>{/snippet}
<Menu {open} portal align="start" dense autoFocus selectedId={scope} {items} onClose={() => { open = false; }} onSelect={(id) => { open = false; choose(id); }} {anchor} />
