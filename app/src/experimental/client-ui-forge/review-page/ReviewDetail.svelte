<!-- Port of client-ui-forge/src/client/review-page/ReviewDetail.tsx: the detail of one change request. -->
<script module>
  const FAILURE = {
    'not-found': 'reviewPage.notFound',
    'unauthenticated': 'change.failure.unauthenticated',
    'rate-limited': 'change.failure.rateLimited',
    'too-large': 'change.failure.unavailable',
    'stale': 'change.failure.unavailable',
    'unsupported': 'change.failure.unavailable',
    'unavailable': 'change.failure.unavailable',
  };
  const TAB_ORDER = ['summary', 'changes', 'chat'];
</script>
<script>
  import clsx from 'clsx';
  import Button from '../../../primitives/Button.svelte';
  import Tooltip from '../../../primitives/Tooltip.svelte';
  import { IconChevronLeftOutlineRegular, IconPanelLeftOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ChangeRequestGlyph from '../ChangeRequestGlyph.svelte';
  import ChangeRequestPrimary from '../ChangeRequestPrimary.svelte';
  import ActivitySkeleton from './ActivitySkeleton.svelte';
  import DescriptionSkeleton from './DescriptionSkeleton.svelte';
  import DetailLinkActions from './DetailLinkActions.svelte';
  import DetailMarkReady from './DetailMarkReady.svelte';
  import DetailSummary from './DetailSummary.svelte';
  import HeaderSkeleton from './HeaderSkeleton.svelte';
  import ReviewLabels from './ReviewLabels.svelte';
  import StatusSkeleton from './StatusSkeleton.svelte';
  import { openOnLabel } from '../change-request-card.js';
  import { formatAgo } from '../format.js';
  import { createDescription } from './description.svelte.js';
  import { TONE_LABEL, toneOf } from '../../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import loading from '../../../ported/packages/experimental/client-ui-forge/src/client/ChangesLoading.module.css';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  // `renderChanges` and `renderChat` are snippets taking the frame. Rendering a stable snippet with the frame as its
  // argument keeps the tab's nodes across status polls, as React keeps the element `renderChanges(frame)` returns.
  let { url, read, tab, onTab, onOpenCommit, listHidden, onToggleList, onBack, now, locale, actions, readDescription, readActivity, addComment,
    onAddHost, renderChanges, renderChat, unseenQuotes, coarsePointer, t } = $props();
  const frame = $derived(read.frame);
  const snapshot = $derived(frame?.snapshot ?? null);
  const description = createDescription(() => url, () => snapshot?.updatedAt ?? null, () => readDescription);
  const forge = $derived(frame?.forge ?? null);
  const failure = $derived(frame?.update !== undefined && frame.update !== null && 'failure' in frame.update ? frame.update.failure : undefined);
  const stopped = $derived(read.stopped !== null);
  const tone = $derived(snapshot === null ? null : toneOf(snapshot));
  const name = $derived(frame === undefined ? '' : t('change.number', { number: frame.ref.number }));
  const created = $derived(description.description === null ? undefined : formatAgo(description.description.createdAt, now, t));
  const updated = $derived(snapshot === null ? undefined : formatAgo(snapshot.updatedAt, now, t));
</script>
{#snippet listToggle()}<button type="button" class={clsx(css.iconButton, css.backButton)} aria-label={t('reviewPage.back')} onclick={onBack}><IconChevronLeftOutlineRegular size={16} /></button><Tooltip label={t(listHidden ? 'reviewPage.showList' : 'reviewPage.hideList')} side="bottom">{#snippet children(attach, events)}<button type="button" class={clsx(css.iconButton, css.listToggle)} aria-pressed={!listHidden} aria-label={t(listHidden ? 'reviewPage.showList' : 'reviewPage.hideList')} use:attach {...events({ onclick: onToggleList })}><IconPanelLeftOutlineRegular size={16} /></button>{/snippet}</Tooltip>{/snippet}
{#snippet tabLabel(value)}{#if value === 'changes'}{t('reviewPage.tab.changes')}<span class={css.added}>{`+${snapshot.additions.toLocaleString(locale)}`}</span><span class={css.deleted}>{`−${snapshot.deletions.toLocaleString(locale)}`}</span>{:else if value === 'summary'}{t('reviewPage.tab.summary')}{:else}{t('reviewPage.tab.chat')}{#if unseenQuotes > 0}<span class={css.tabBadge} aria-label={t('reviewPage.chatQuotes', { count: unseenQuotes })}>{unseenQuotes}</span>{/if}{/if}{/snippet}
{#if frame === undefined || snapshot === null}{#snippet links()}<DetailLinkActions {url} {forge} {actions} onRefresh={stopped ? read.retry : actions.retry} {t} />{/snippet}{#if !stopped && failure === undefined}<!-- Nothing is read yet: the layout of the detail in skeleton rows, with the actions that need only the URL. --><div class={css.detail} data-forge-review-detail={url} aria-busy="true"><span class={css.visuallyHidden} role="status">{t('reviewPage.detailLoading')}</span><header class={css.detailHeader}><div class={css.detailBar}>{@render listToggle()}<span class={clsx(loading.fill, css.skeletonChip)} aria-hidden="true"></span><span class={clsx(loading.fill, css.skeletonRepository)} aria-hidden="true"></span><span class={css.labelsSlot}></span><span class={css.headerActions}>{@render links()}</span></div><HeaderSkeleton /></header><div class={css.panel}><div class={css.summary}><div class={css.document}><section aria-label={t('reviewPage.description')}><h3 class={css.caption}>{t('reviewPage.description')}</h3><DescriptionSkeleton /></section><section class={css.activity} aria-label={t('reviewPage.activity')}><h3 class={css.caption}>{t('reviewPage.activity')}</h3><ActivitySkeleton /></section></div><StatusSkeleton /></div></div></div>{:else}<div class={css.detail} data-forge-review-detail={url}><div class={css.detailBar}>{@render listToggle()}<span class={css.headerActions}>{@render links()}</span></div><div class={css.centered} role="status">{#if read.stopped?.code === 'forgePanel/unrecognized-url'}<p class={css.emptyTitle}>{t('reviewPage.unrecognized')}</p><p class={css.emptyHint}>{t('reviewPage.unrecognizedHint')}</p>{#if onAddHost !== undefined}<div class={css.actions}><Button size="sm" variant="outline" onClick={onAddHost}>{t('reviewPage.addHost')}</Button></div>{/if}{:else}<p class={css.emptyTitle}>{failure === undefined ? t('reviewPage.loadFailed') : t(FAILURE[failure.code])}</p>{#if failure !== undefined && failure.message !== ''}<p class={css.emptyHint}>{failure.message}</p>{/if}<div class={css.actions}><Button size="sm" variant="outline" onClick={() => { void (stopped ? read.retry : actions.retry)(); }}>{t('retry')}</Button><Button size="sm" variant="outline" onClick={() => { actions.openLink(url); }}>{openOnLabel(t, forge?.label ?? null)}</Button></div>{/if}</div></div>{/if}{:else}<div class={css.detail} data-forge-review-detail={url}><header class={css.detailHeader}><div class={css.detailBar}>{@render listToggle()}<span class={css.stateChip} data-tone={tone}><ChangeRequestGlyph {tone} size={14} />{t(TONE_LABEL[tone])}</span><a class={css.repository} href={snapshot.url} target="_blank" rel="noreferrer" onclick={(event) => { event.preventDefault(); actions.openLink(snapshot.url); }}><span class={css.repositoryName}>{`${frame.ref.repository.owner}/${frame.ref.repository.name}`}</span><span class={css.number}>{name}</span></a><span class={css.labelsSlot}>{#if description.description !== null}<ReviewLabels labels={description.description.labels} truncated={description.description.labelsTruncated} {t} />{/if}</span><span class={css.headerActions}>{#if snapshot.state === 'open' && snapshot.draft}<DetailMarkReady {frame} {actions} {t} />{:else}<ChangeRequestPrimary entry={frame} {snapshot} {name} {actions} className={css.primary} blocked {t} />{/if}<DetailLinkActions url={snapshot.url} {forge} {actions} onRefresh={actions.retry} {t} /></span></div><h1 class={css.detailTitle}>{snapshot.title}</h1><div class={css.detailMeta}>{#if snapshot.author !== null}<span>{snapshot.author}</span>{/if}{#if created !== undefined}<span aria-hidden="true">·</span><span>{t('reviewPage.created', { time: created })}</span>{/if}{#if updated !== undefined}<span aria-hidden="true">·</span><span>{t('reviewPage.updated', { time: updated })}</span>{/if}<span aria-hidden="true">·</span><span class={css.branches}>{`${snapshot.headBranch} → ${snapshot.baseBranch}`}</span></div><div class={css.tabs} role="tablist" aria-label={t('reviewPage.tabs')}>{#each TAB_ORDER as value (value)}<button type="button" role="tab" class={css.tab} aria-selected={tab === value} id={`forge-review-tab-${value}`} aria-controls="forge-review-panel" onclick={() => { onTab(value); }}>{@render tabLabel(value)}</button>{/each}</div></header><div class={clsx(css.panel, tab !== 'summary' && css.panelFill)} role="tabpanel" id="forge-review-panel" aria-labelledby={`forge-review-tab-${tab}`}>{#if tab === 'summary'}<DetailSummary {frame} {snapshot} {description} {readActivity} {addComment} onOpenChanges={() => { onTab('changes'); }} {onOpenCommit} {now} {locale} {actions} {coarsePointer} {t} />{/if}<div class={css.changes} hidden={tab !== 'changes'}>{@render renderChanges(frame)}</div>{#if tab === 'chat'}{@render renderChat(frame)}{/if}</div></div>{/if}
