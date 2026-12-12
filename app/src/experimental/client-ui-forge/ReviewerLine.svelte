<!-- Port of ReviewerLine in client-ui-forge/src/client/ChangeRequestOverview.tsx: one reviewer with their latest outcome. -->
<script module>
  const VERDICT = {
    'approved': { key: 'reviewers.approved', tone: 'success' },
    'changes-requested': { key: 'reviewers.changesRequested', tone: 'error' },
    'commented': { key: 'reviewers.commented', tone: undefined },
    'dismissed': { key: 'reviewers.dismissed', tone: undefined },
  };
</script>
<script>
  import OverviewAvatar from './OverviewAvatar.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  let { reviewer, headSha, t } = $props();
  const verdict = $derived(reviewer.verdict === null ? undefined : VERDICT[reviewer.verdict]);
  // A shown outcome older than the head; a requested review hides the outcome.
  const older = $derived(!reviewer.requested && reviewer.verdict !== null && reviewer.reviewedSha !== null
    && reviewer.reviewedSha.toLowerCase() !== headSha.toLowerCase());
  const kind = $derived(reviewer.codeOwner ? t('reviewers.codeOwner') : reviewer.kind === 'team' ? t('reviewers.team')
    : reviewer.kind === 'bot' ? t('reviewers.bot') : undefined);
</script>
<div class={overview.reviewer} role="presentation" data-forge-reviewer={reviewer.login}><OverviewAvatar url={reviewer.avatarUrl} login={reviewer.login} /><span class={overview.who}><span class={css.ellipsis}>{reviewer.login}</span>{#if kind !== undefined}<span class={overview.kind}>{kind}</span>{/if}</span><span class={overview.outcome}>{#if reviewer.requested}<span data-tone="pending">{t('reviewers.pending')}</span>{:else if verdict !== undefined}<span data-tone={verdict.tone}>{t(verdict.key)}</span>{/if}{#if older}<span class={overview.older}>{t('reviewers.older')}</span>{/if}</span></div>
