<!-- Port of client-ui-forge/src/client/review-page/ReviewStatus.tsx: the summary's status column. -->
<script>
  import ChangesRow from '../ChangesRow.svelte';
  import FinishedRow from '../FinishedRow.svelte';
  import IssuesRow from '../IssuesRow.svelte';
  import MergeStateRow from '../MergeStateRow.svelte';
  import StatusChecks from './StatusChecks.svelte';
  import StatusReviewers from './StatusReviewers.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { frame, snapshot, name, now, actions, locale, coarsePointer, t } = $props();
</script>
{#snippet changes()}<ChangesRow entry={frame} {snapshot} {name} {actions} {locale} {t} />{/snippet}
{#if snapshot.state !== 'open'}<div class={css.statusCard} data-forge-review-finished=""><div class={css.statusRows}><FinishedRow {snapshot} {now} {t} />{@render changes()}</div></div>{#if snapshot.reviewers.length > 0}<StatusReviewers {frame} {snapshot} {actions} {coarsePointer} {t} />{/if}{:else}<div class={css.statusCard} data-tone={snapshot.mergeability === 'conflicting' ? 'error' : undefined} data-forge-review-merge=""><div class={css.statusRows}><MergeStateRow entry={frame} {snapshot} updateBranch={actions.updateBranch} {t} /></div></div><!-- A new head starts both blocks afresh: their folds, and the checks read for the previous head. -->{#key snapshot.headSha}<StatusChecks {frame} {snapshot} {actions} {t} /><StatusReviewers {frame} {snapshot} {actions} {coarsePointer} {t} />{/key}<div class={css.statusCard} data-forge-review-changes=""><div class={css.statusRows}>{@render changes()}<IssuesRow {snapshot} openLink={actions.openLink} {t} /></div></div>{/if}
