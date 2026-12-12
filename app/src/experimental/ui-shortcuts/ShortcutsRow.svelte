<!-- Port of ShortcutsRow (Reference.tsx): the General Settings action that opens the shortcut reference. -->
<script>
  import Tooltip from '../../primitives/Tooltip.svelte';
  import css from '../../ported/packages/client/ui-shortcuts/src/client/Reference.module.css';

  let props = $props();
  const shortcut = $derived(props.useCatalog(rows => rows.find(row => row.id === 'shortcuts.open')));
</script>

<div class={css.setting}><div class={css.settingText}><div class={css.settingTitle}>{props.t('settings')}</div><p class={css.settingDescription}>{props.t('description')}</p></div><Tooltip disabled={!shortcut?.keys.length} label={props.t('global-hint')} shortcutKeys={shortcut?.keys}>{#snippet children(attach, events)}<button class={css.button} type="button" aria-label={props.t('view')} aria-keyshortcuts={shortcut?.aria} use:attach {...events({ onclick: () => { props.actions.open(); } })}>{props.t('view')}</button>{/snippet}</Tooltip></div>
