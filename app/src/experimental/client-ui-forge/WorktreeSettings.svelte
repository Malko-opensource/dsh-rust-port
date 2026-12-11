<!-- Port of client-ui-forge/src/client/WorktreeSettings.tsx: the worktree row page's archive cleanup switch. -->
<script>
  import SettingsForm from '../../primitives/SettingsForm.svelte';
  import Switch from '../../primitives/Switch.svelte';
  import { rowFormLabels } from '../../client-modules/packages/experimental/client-ui-forge/src/client/row-form-labels.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/WorktreeSettings.module.css';
  let props = $props();
  const t = $derived(props.t);
  const id = $props.id();
  const state = $derived(props.useWorktreeForm(value => value));
  const disabled = $derived(!state.writable || state.saving);
</script>
{#snippet body()}<div class={css.row}><div class={css.text}><label class={css.title} for={id}>{t('settings.retainOnArchive.title')}</label><p class={css.description}>{t('settings.retainOnArchive.description')}</p></div><Switch checked={state.retainOnArchive.text === 'true'} {disabled} label={t('settings.retainOnArchive.title')} onChange={(next) => { props.edit('retainOnArchive', next ? 'true' : 'false'); }} /></div>{/snippet}
{#if props.view === 'summary'}{t('settings.retainOnArchive.title')}{:else}<SettingsForm labels={rowFormLabels(t, 'settings.unavailable')} {state} onSave={props.save} onDiscard={props.discard} children={body} />{/if}
