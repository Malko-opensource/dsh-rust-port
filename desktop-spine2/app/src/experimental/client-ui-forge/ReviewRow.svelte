<!-- Port of ReviewRow in client-ui-forge/src/client/ChangeRequestOverview.tsx: the review decision with avatars and its menu. -->
<script>
  import clsx from 'clsx';
  import Menu from '../../primitives/Menu.svelte';
  import MenuItemButton from '../../primitives/MenuItemButton.svelte';
  import { IconUserOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import OverviewAvatar from './OverviewAvatar.svelte';
  import ReviewerLine from './ReviewerLine.svelte';
  import ReviewerSearch from './ReviewerSearch.svelte';
  import ReviewRequestItems from './ReviewRequestItems.svelte';
  import RowParts from './RowParts.svelte';
  import { AVATARS, createBusy, reviewersToAskAgain } from './overview.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  import overview from '../../ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css';
  let { entry, snapshot, value, tone, requestReviews, reviewerCandidates, openLink, coarsePointer, t } = $props();
  let open = $state(false);
  let searching = $state(false);
  const busy = createBusy();
  const reviewers = $derived(snapshot.reviewers);
  const ask = $derived(snapshot.canRequestReviews && reviewerCandidates !== undefined ? requestReviews : undefined);
  const opens = $derived(reviewers.length > 0 || ask !== undefined);
  const close = () => {
    open = false;
    searching = false;
  };
  const request = $derived(ask === undefined ? undefined : (reviewer) => {
    close();
    busy.run(() => ask(entry, [reviewer]));
  });
  const again = $derived(reviewersToAskAgain(reviewers));
</script>
{#snippet userIcon()}<IconUserOutlineRegular size={16} />{/snippet}
{#snippet avatars()}<span class={overview.avatars} aria-hidden="true">{#each reviewers.slice(0, AVATARS) as reviewer (`${reviewer.kind}:${reviewer.login}`)}<OverviewAvatar url={reviewer.avatarUrl} login={reviewer.login} size={18} />{/each}{#if reviewers.length > AVATARS}<span class={overview.moreCount}>{`+${reviewers.length - AVATARS}`}</span>{/if}</span>{/snippet}
{#snippet parts()}<RowParts label={t('change.row.review')} icon={userIcon} {value} {tone} trailing={reviewers.length === 0 ? undefined : avatars} {opens} />{/snippet}
{#snippet anchor()}<button type="button" class={clsx(css.row, css.rowButton)} aria-haspopup="menu" aria-expanded={open} data-forge-review="" disabled={busy.busy} onclick={() => { if (open) close(); else open = true; }}>{@render parts()}</button>{/snippet}
{#snippet body()}{#if searching && request !== undefined && reviewerCandidates !== undefined}<ReviewerSearch url={snapshot.url} list={reviewerCandidates} choose={(login) => { request({ kind: 'user', login }); }} {coarsePointer} {t} />{:else}{#if reviewers.length === 0}<div class={overview.menuStatus}>{t('reviewers.none')}</div>{/if}{#each reviewers as reviewer (`${reviewer.kind}:${reviewer.login}`)}<ReviewerLine {reviewer} headSha={snapshot.headSha} {t} />{/each}{#if snapshot.reviewersTruncated}<MenuItemButton onSelect={() => { close(); openLink(snapshot.url); }}>{t('reviewers.truncated')}</MenuItemButton>{/if}{#if request !== undefined}<ReviewRequestItems {again} separated onRequest={request} onSearch={() => { searching = true; }} {t} />{/if}{/if}{/snippet}
{#if !opens}<div class={css.row}>{@render parts()}</div>{:else}<Menu {open} onClose={close} portal dense align="end" className={overview.rowAnchor} listClassName={overview.menu} {anchor} children={body} />{/if}
