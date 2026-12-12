<!-- Port of packages/client/ui-sidebar-terminal/src/client/TerminalGuide.tsx @ 841f76d: open the remembered shell from
     the card or choose another shell from its menu. The card displays its effective shortcut; the shell menu sits beside
     the title. -->
<script>
  import { untrack } from 'svelte';
  import Button from '../primitives/Button.svelte';
  import Menu from '../primitives/Menu.svelte';
  import ShortcutKeys from '../primitives/ShortcutKeys.svelte';
  import { IconChevronDownOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { PluginArtworkTerminal } from '../projected-ui/packages/client/ui-primitives/src/client/plugin-artwork/index.js';
  import css from '../ported/packages/client/ui-sidebar-terminal/src/client/TerminalGuide.module.css';

  let { title, description, kind, useTabInfo, loadShells, selectShell, t, useShortcuts } = $props();
  const shortcut = $derived(useShortcuts(entries => entries.find(entry => entry.id === 'terminal.new')));
  const tab = $derived(useTabInfo().tab);
  // Effects compare dependencies by value, as React does: a re-read prop with the same function is no change.
  const shellLoader = $derived(loadShells);
  let open = $state(false);
  let attempt = $state(0);
  let menu = $state.raw({ phase: 'loading' });
  // [open, attempt, loadShells]
  $effect(() => {
    const shown = open, load = shellLoader;
    void attempt;
    if (!shown) return;
    return untrack(() => {
      const lifetime = new AbortController();
      void load(lifetime.signal).then((choices) => {
        if (!lifetime.signal.aborted) menu = { phase: 'ready', choices };
      }, (error) => {
        if (!lifetime.signal.aborted) menu = { phase: 'failed', message: error instanceof Error ? error.message : String(error) };
      });
      return () => { lifetime.abort(); };
    });
  });
  const items = $derived(menu.phase === 'ready'
    ? menu.choices.shells.map(shell => ({ id: shell.path, label: shell.name }))
    : menu.phase === 'loading'
      ? [{ id: 'loading', label: t('shellLoading'), disabled: true }]
      : [{ id: 'error', label: t('failed', { message: menu.message }), disabled: true }, { id: 'retry', label: t('retry') }]);
  function onSelect(path) {
    if (menu.phase === 'failed') { menu = { phase: 'loading' }; attempt += 1; return; }
    selectShell(path);
    open = false;
    tab.actions.openTab('terminal', { replaceTab: true, params: { shellPath: path } });
  }
</script>

{#snippet anchor()}<Button variant="ghost" className={css.trigger} aria-label={t('shell')} aria-haspopup="menu" aria-expanded={open}
  onClick={() => { menu = { phase: 'loading' }; open = !open; }}><IconChevronDownOutlineRegular /></Button>{/snippet}
<div class={css.entry} data-sidebar-right-guide-entry={kind}><Button variant="ghost" className={css.main}
  aria-label={description === undefined ? title : `${title} ${description}`} aria-keyshortcuts={shortcut?.aria}
  onClick={() => { tab.actions.openTab('terminal', { replaceTab: true }); }} /><span class={css.icon}
  aria-hidden="true"><PluginArtworkTerminal size={description === undefined ? 22 : 26} /></span><span class={css.text}><span
  class={css.titleRow}><span class={css.title} aria-hidden="true">{title}</span><Menu
  {open} portal autoFocus align="end" className={css.menu}
  items={items.length === 0 ? [{ id: 'empty', label: t('shellEmpty'), disabled: true }] : items}
  selectedId={menu.phase === 'ready' ? menu.choices.selectedShell : undefined}
  onClose={() => { open = false; }}
  {onSelect}
  {anchor} /></span>{#if description !== undefined}<span class={css.description} aria-hidden="true">{description}</span>{/if}</span
>{#if shortcut !== undefined && shortcut.keys.length > 0}<ShortcutKeys keys={shortcut.keys} className={css.shortcut} />{/if}</div>
