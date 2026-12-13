<!-- Port of Reviewers in client-ui-forge/src/client/review-page/ReviewStatus.tsx: each reviewer, and the request menu. -->
<script module>
  /** Reviewers a block lists before it folds the rest. */
  const LISTED = 5;
</script>
<script>
  import clsx from 'clsx';
  import Menu from '../../../primitives/Menu.svelte';
  import { IconPlusOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ReviewerLine from '../ReviewerLine.svelte';
  import ReviewerSearch from '../ReviewerSearch.svelte';
  import ReviewRequestItems from '../ReviewRequestItems.svelte';
  import StatusFold from './StatusFold.svelte';
  import { reviewOutcome } from '../change-request-card.js';
  import { createBusy, reviewersToAskAgain } from '../overview.svelte.js';
  import overview from '../../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { frame, snapshot, actions, coarsePointer, t } = $props();
  let all = $state(false);
  let open = $state(false);
  let searching = $state(false);
  const busy = createBusy();
  const reviewers = $derived(snapshot.reviewers);
  const label = $derived(t('change.row.review'));
  const ongoing = $derived(snapshot.state === 'open');
  const outcome = $derived(reviewOutcome(snapshot, t));
  const requesting = $derived(ongoing && snapshot.canRequestReviews && actions.requestReviews !== undefined && actions.reviewerCandidates !== undefined
    ? { ask: actions.requestReviews, list: actions.reviewerCandidates } : undefined);
  const again = $derived(reviewersToAskAgain(reviewers));
  const close = () => {
    open = false;
    searching = false;
  };
  const lined = $derived(reviewers.length > 0 || snapshot.reviewersTruncated || requesting !== undefined);
</script>
{#snippet anchor()}<button type="button" class={clsx(css.statusLine, css.statusLineButton, css.statusAction)} aria-haspopup="menu" aria-expanded={open} disabled={busy.busy} data-forge-review-request="" onclick={() => { if (open) close(); else open = true; }}><span class={css.statusIcon}><IconPlusOutlineRegular size={14} /></span>{t('reviewPage.requestReview')}</button>{/snippet}
{#snippet body()}{#if searching || again.length === 0}<ReviewerSearch url={snapshot.url} list={requesting.list} {coarsePointer} {t} choose={(login) => {
  const ask = requesting.ask;
  close();
  busy.run(() => ask(frame, [{ kind: 'user', login }]));
}} />{:else}<ReviewRequestItems {again} separated={false} onSearch={() => { searching = true; }} {t} onRequest={(reviewer) => {
  const ask = requesting.ask;
  close();
  busy.run(() => ask(frame, [reviewer]));
}} />{/if}{/snippet}
<section class={css.statusSection} aria-label={label} data-forge-review-reviewers=""><h3 class={css.statusHead}><span>{label}</span>{#if ongoing}<span class={css.statusSummary} data-tone={outcome.tone}>{outcome.value}</span>{/if}</h3>{#if lined}<div class={css.statusList}>{#each all ? reviewers : reviewers.slice(0, LISTED) as reviewer (`${reviewer.kind}:${reviewer.login}`)}<ReviewerLine {reviewer} headSha={snapshot.headSha} {t} />{/each}{#if reviewers.length > LISTED}<StatusFold expanded={all} total={reviewers.length} onToggle={() => { all = !all; }} {t} />{/if}{#if snapshot.reviewersTruncated}<button type="button" class={clsx(css.statusLine, css.statusLineButton, css.statusFold)} onclick={() => { actions.openLink(snapshot.url); }}>{t('reviewers.truncated')}</button>{/if}{#if requesting !== undefined}<Menu {open} onClose={close} portal dense align="start" className={css.statusAnchor} listClassName={overview.menu} {anchor} children={body} />{/if}</div>{/if}</section>
