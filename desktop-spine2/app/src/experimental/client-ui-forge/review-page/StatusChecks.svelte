<!-- Port of Checks in client-ui-forge/src/client/review-page/ReviewStatus.tsx: the checks needing attention, completed while shown. -->
<script module>
  /** Checks a block lists before it folds the rest. */
  const LISTED = 5;
</script>
<script>
  import clsx from 'clsx';
  import { IconRefreshOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { checkCounts } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import ChecksReadStatus from '../ChecksReadStatus.svelte';
  import StatusCheckLine from './StatusCheckLine.svelte';
  import StatusFold from './StatusFold.svelte';
  import { checkGroups, checksValue, createBusy, createCompleteChecks, rerunOf } from '../overview.svelte.js';
  import overview from '../../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { frame, snapshot, actions, t } = $props();
  let all = $state(false);
  const busy = createBusy();
  const complete = createCompleteChecks(() => snapshot, () => true, () => actions.readChecks);
  const displayed = $derived(complete.displayed);
  const label = $derived(t('change.row.checks'));
  const none = $derived(displayed.checks.length === 0 && !displayed.checksTruncated);
  const attention = $derived(checkGroups(displayed.checks, 'attention'));
  const listed = $derived(attention.flatMap((group) => group.checks).slice(0, LISTED));
  const rerun = $derived(rerunOf(displayed, actions.rerunChecks));
  const failed = $derived(!displayed.checksTruncated && checkCounts(displayed.checks).failed > 0);
</script>
<!-- The list is replaced as a whole with each snapshot, and check names can repeat, so lines are keyed by position. -->
{#snippet lines(checks)}{#each checks as check, index (index)}<StatusCheckLine {check} openLink={actions.openLink} {t} />{/each}{/snippet}
<section class={css.statusSection} aria-label={label} data-forge-review-checks=""><h3 class={css.statusHead}><span>{label}</span><span class={css.statusSummary} data-tone={failed ? 'error' : undefined}>{none ? t('change.ci.none') : checksValue(displayed, t)}</span></h3>{#if !none}<div class={css.statusList}>{#if all}{#each [...attention, ...checkGroups(displayed.checks, 'quiet')] as group (group.group)}<div role="group" aria-label={t(group.label)} data-forge-check-group={group.group}><div class={overview.menuLabel} role="presentation">{`${t(group.label)} · ${group.checks.length}`}</div>{@render lines(group.checks)}</div>{/each}{:else}{@render lines(listed)}{/if}<ChecksReadStatus read={complete.read} retry={complete.retry} {t} />{#if displayed.checks.length > listed.length}<StatusFold expanded={all} total={displayed.checks.length} onToggle={() => { all = !all; }} {t} />{/if}{#if rerun !== undefined}<button type="button" class={clsx(css.statusLine, css.statusLineButton, css.statusAction)} disabled={busy.busy} data-forge-review-rerun="" onclick={() => { busy.run(() => rerun(frame, { headSha: snapshot.headSha })); }}><span class={css.statusIcon}><IconRefreshOutlineRegular size={14} /></span>{t('checks.rerunFailed')}</button>{/if}</div>{/if}</section>
