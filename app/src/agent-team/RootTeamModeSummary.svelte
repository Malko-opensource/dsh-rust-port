<!-- Port of RootTeamModeSummary (TeamModeToggle.tsx:41-57 @ 841f76d). -->
<script>
  import { IconChevronRightOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-agent-team/src/client/TeamModeToggle.module.css';

  let { useProjection, locked, openPane, t } = $props();
  const mode = $derived(useProjection('agentTeam'));
</script>
{#if mode !== undefined}<button type="button" role="menuitem" class={css.summary} data-model-menu-pane="agent-team" disabled={locked}
  onclick={() => { openPane({ key: 'agent-team', title: t('command.title') }); }}><span class={css.summaryLabel}>{t('command.title')}</span><span
  class={css.state}>{t(mode.enabled ? 'mode.on' : 'mode.off')}</span><IconChevronRightOutlineRegular className={css.chevron} /></button>{/if}
