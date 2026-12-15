<!-- Port of Commits in client-ui-forge/src/client/review-page/ReviewActivity.tsx: one commit, or a line that unfolds several. -->
<script>
  import clsx from 'clsx';
  import { IconChevronDownOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ActivityCommitLine from './ActivityCommitLine.svelte';
  import ActivityLine from './ActivityLine.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { commits, onOpen, now, t } = $props();
  let open = $state(false);
  const count = $derived(t('reviewPage.activity.commits', { count: commits.length }));
</script>
{#snippet text()}<b class={css.activityActor}>{count}</b>{/snippet}
{#snippet end()}<IconChevronDownOutlineRegular size={12} className={clsx(css.chevron, !open && css.chevronClosed)} />{/snippet}
{#if commits.length === 1}<ActivityCommitLine commit={commits[0]} nested={false} {onOpen} {now} {t} />{:else}<ActivityLine glyph="commit" {text} at={commits.at(-1).at} expanded={open} act={{ label: count, run: () => { open = !open; } }} {now} {t} {end} />{#if open}{#each commits as commit (commit.sha)}<ActivityCommitLine {commit} nested {onOpen} {now} {t} />{/each}{/if}{/if}
