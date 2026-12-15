<!-- Port of CommitLine in client-ui-forge/src/client/review-page/ReviewActivity.tsx: opens the changes tab on that commit. -->
<script>
  import ActivityLine from './ActivityLine.svelte';
  import { SHORT_SHA } from './review-activity-ui.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { commit, nested, onOpen, now, t } = $props();
</script>
{#snippet text()}{#if nested}{commit.title}{:else}<b class={css.activityActor}>{commit.title}</b>{/if}{/snippet}
{#snippet end()}<span class={css.activitySha}>{commit.sha.slice(0, SHORT_SHA)}</span>{/snippet}
<ActivityLine glyph="commit" {text} at={commit.at} {nested} {end} {now} {t} act={{ label: `${commit.title}, ${t('reviewPage.activity.viewInChanges')}`, run: () => { onOpen(commit.sha); } }} />
