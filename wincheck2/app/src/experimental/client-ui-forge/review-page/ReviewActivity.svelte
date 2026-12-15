<!-- Port of client-ui-forge/src/client/review-page/ReviewActivity.tsx: a change request's activity and the comment field. -->
<script>
  import Button from '../../../primitives/Button.svelte';
  import ActivityCommits from './ActivityCommits.svelte';
  import ActivityComposer from './ActivityComposer.svelte';
  import ActivityEvent from './ActivityEvent.svelte';
  import ActivitySkeleton from './ActivitySkeleton.svelte';
  import { openOnLabel } from '../change-request-card.js';
  import { activityEntries } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/review-page/review-activity.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { url, revision, forge, read, comment, onOpenChanges, onOpenCommit, openLink, now, markdown, t } = $props();
  // useActivity: read again when the change request changes; an earlier read stays while a later one fails.
  let attempt = $state(0);
  let state = $state.raw(null);
  $effect(() => {
    const shown = url, reader = read;
    void revision;
    void attempt;
    const controller = new AbortController();
    void reader(shown, controller.signal).then((result) => {
      if (controller.signal.aborted) return;
      const previous = state;
      state = result.ok
        ? { url: shown, activity: result.value, failure: null }
        : { url: shown, activity: previous?.url === shown ? previous.activity : undefined, failure: result.error.message };
    });
    return () => { controller.abort(); };
  });
  const current = $derived(state?.url === url ? state : null);
  const activity = $derived(current?.activity);
  const failure = $derived(current?.failure ?? null);
  const reload = () => { attempt += 1; };
  const entries = $derived(activityEntries(activity?.items ?? []));
</script>
{#if activity !== null}<section class={css.activity} aria-label={t('reviewPage.activity')} data-forge-review-activity=""><h3 class={css.caption}>{t('reviewPage.activity')}</h3>{#if failure !== null}<div class={css.notice} role="status"><span>{t('reviewPage.activity.failed', { message: failure })}</span><Button size="sm" variant="outline" onClick={reload}>{t('retry')}</Button></div>{/if}{#if activity === undefined}{#if failure === null}<ActivitySkeleton />{/if}{:else}{#if activity.truncated}<p class={css.activityOlder}>{t('reviewPage.activity.older')}<button type="button" class={css.activityMore} onclick={() => { openLink(url); }}>{openOnLabel(t, forge)}</button></p>{/if}{#if entries.length === 0}<p class={css.muted}>{t('reviewPage.activity.empty')}</p>{/if}<div class={css.activityLines}>{#each entries as entry (entry.key)}{#if entry.kind === 'commits'}<ActivityCommits commits={entry.commits} onOpen={onOpenCommit} {now} {t} />{:else}<ActivityEvent item={entry.item} {onOpenChanges} {now} {markdown} {t} />{/if}{/each}</div>{#if activity.viewerCanComment}<ActivityComposer {url} {forge} {comment} onPosted={reload} {t} />{/if}{/if}</section>{/if}
