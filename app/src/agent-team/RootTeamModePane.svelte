<!-- Port of RootTeamModePane (TeamModeToggle.tsx:72-100 @ 841f76d): read and change the selection only for root
     Sessions. Disabling after a recorded model request dismisses the menu and asks for confirmation outside it. -->
<script>
  import Switch from '../primitives/Switch.svelte';
  import css from '../ported/packages/client/ui-agent-team/src/client/TeamModeToggle.module.css';

  let { useProjection, locked, dismiss, reportFailure, selectTeamMode, requestDisableConfirmation, t } = $props();
  const mode = $derived(useProjection('agentTeam'));
  const modelSelection = $derived(useProjection('modelSelection'));
  let pending = $state(false);
  const descriptionId = $props.id();
  const select = (enabled) => {
    if (!enabled && modelSelection !== undefined && modelSelection.lastUsed !== null) {
      dismiss();
      requestDisableConfirmation();
      return;
    }
    pending = true;
    void selectTeamMode(enabled).then((failure) => {
      if (failure !== null) reportFailure(t('mode.failed', { message: failure }));
    }, (error) => {
      reportFailure(t('mode.failed', { message: error instanceof Error ? error.message : String(error) }));
    }).finally(() => { pending = false; });
  };
</script>
{#if mode !== undefined}<div class={css.pane}><div class={css.row}><span class={css.label}>{t('mode.label')}</span><Switch className={css.toggle}
  checked={mode.enabled} disabled={locked || pending || modelSelection === undefined} label={t('mode.label')} onChange={select} autoFocus
  describedBy={descriptionId} /></div><p id={descriptionId} class={css.description}>{t('mode.description')}</p></div>{/if}
