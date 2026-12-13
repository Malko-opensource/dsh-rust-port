<!-- Port of client-ui-forge/src/client/ChangeRequestCard.tsx: one change request as a compact card of the Session panel. -->
<script>
  import clsx from 'clsx';
  import FactoryOutlet from '../../FactoryOutlet.svelte';
  import ForwardSlot from '../../ForwardSlot.svelte';
  import Button from '../../primitives/Button.svelte';
  import HoverCard from '../../primitives/HoverCard.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import { IconChevronDownOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { ciSummary, numberOf, TONE_LABEL, toneOf } from '../../client-modules/packages/experimental/client-ui-forge/src/client/status.js';
  import ChangeRequestCardMenu from './ChangeRequestCardMenu.svelte';
  import ChangeRequestGlyph from './ChangeRequestGlyph.svelte';
  import ChangeRequestPrimary from './ChangeRequestPrimary.svelte';
  import ChangesRow from './ChangesRow.svelte';
  import CheckGlyph from './CheckGlyph.svelte';
  import ChecksRow from './ChecksRow.svelte';
  import FinishedRow from './FinishedRow.svelte';
  import IssuesRow from './IssuesRow.svelte';
  import MergeStateRow from './MergeStateRow.svelte';
  import ReviewRow from './ReviewRow.svelte';
  import { dotOf, failureOf, FAILURE, identity, openOnLabel, reviewOutcome, ROLLUP, statusText } from './change-request-card.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  // actions.renderActions(owner) returns the `forge.change-request.card.actions` slot request (ForwardSlot);
  // actions.renderDetails(details) returns the factory request of the hover card's content (FactoryOutlet).
  let { entry, expanded, onToggle, now, actions, locale, coarsePointer, t } = $props();
  const snapshot = $derived(entry.snapshot);
  const number = $derived(numberOf(entry));
  const url = $derived(snapshot?.url ?? entry.url);
  const failure = $derived(failureOf(entry));
  const notice = $derived(entry.ref === null ? 'change.unserved' : failure === undefined ? undefined : FAILURE[failure.code]);
  const tone = $derived(toneOf(snapshot));
  const name = $derived(number === null ? snapshot?.title ?? url : t('change.number', { number }));
  const title = $derived(snapshot?.title ?? url.replace(/^https?:\/\//i, ''));
  // A notice replaces the status, so a failed read never reads its stale status beside it.
  const status = $derived(notice !== undefined
    ? { state: 'warning', label: t(notice) }
    : snapshot === null ? undefined : { state: dotOf(tone, snapshot), label: statusText(snapshot, now, t) });
  const viewChanges = $derived(snapshot !== null && entry.ref !== null ? actions.viewChanges : undefined);
  const open = (event) => {
    if (viewChanges === undefined || event.metaKey || event.ctrlKey) actions.openLink(url);
    else viewChanges(entry);
  };
  const ci = $derived(snapshot === null || snapshot.state !== 'open' ? null : ciSummary(snapshot));
  const details = $derived(actions.renderDetails?.({ title, lines: identity(number, snapshot, t), ...status === undefined ? {} : { status } }));
  const review = $derived(snapshot === null ? null : reviewOutcome(snapshot, t));
</script>
{#snippet mark()}{#if snapshot === null}<StateDot state="ongoing" size={12} />{:else if ci !== null && ci.kind !== 'none'}<CheckGlyph state={ci.kind === 'cancelled' ? 'cancelled' : ROLLUP[snapshot.checksRollup]} size={12} />{/if}{/snippet}
{#snippet head()}<div class={css.changeHead} data-session-panel-row=""><button type="button" data-row-part="body" data-forge-opens={viewChanges === undefined ? 'link' : 'changes'} onclick={open} onauxclick={(event) => { if (event.button === 1) actions.openLink(url); }}><span data-row-part="icon"><ChangeRequestGlyph {tone} size={16} label={t('change.stateAria', { state: t(TONE_LABEL[tone]) })} /></span><span data-row-part="content">{title}</span></button><span data-row-part="trailing" class={css.status}>{#if number !== null}<span class={css.number}>{t('change.number', { number })}</span>{/if}{#if notice === undefined}{@render mark()}{/if}{#if !expanded && notice === undefined && status !== undefined}<span class={css.visuallyHidden}>{status.label}</span>{/if}{#if actions.renderActions !== undefined}<ForwardSlot request={actions.renderActions({ url: entry.url, ref: entry.ref, headSha: snapshot?.headSha ?? null, state: snapshot?.state ?? null })} />{/if}</span><span data-row-part="menu"><ChangeRequestCardMenu {entry} {snapshot} {name} {url} {actions} {t} /></span><span data-row-part="trailing" class={css.end}><button type="button" class={css.expand} aria-expanded={expanded} aria-label={t(expanded ? 'change.collapse' : 'change.expand', { name })} onclick={onToggle}><IconChevronDownOutlineRegular size={14} className={clsx(css.chevron, expanded && css.chevronOpen)} /></button></span></div>{/snippet}
{#snippet content()}<FactoryOutlet request={details} />{/snippet}
<li class={css.change} data-forge-change={entry.url} data-expanded={expanded ? '' : undefined}>{#if details === undefined}{@render head()}{:else}<HoverCard grouped anchor={head} {content} />{/if}{#if notice !== undefined}<div class={css.notice}><span>{t(notice)}</span>{#if entry.ref === null}<Button size="sm" variant="outline" onClick={() => { actions.openLink(url); }}>{openOnLabel(t, entry.forge?.label ?? null)}</Button>{:else}<Button size="sm" variant="outline" onClick={() => { void actions.retry(); }}>{t('retry')}</Button>{/if}</div>{/if}{#if expanded && snapshot !== null}{#if snapshot.state !== 'open'}<div class={css.rows}><FinishedRow {snapshot} {now} {t} /><ChangesRow {entry} {snapshot} {name} {actions} {locale} {t} /></div>{:else}<div class={css.rows}>{#key snapshot.headSha}<ChecksRow {entry} {snapshot} openLink={actions.openLink} readChecks={actions.readChecks} rerunChecks={actions.rerunChecks} {t} />{/key}<ReviewRow {entry} {snapshot} tone={review.tone} openLink={actions.openLink} value={review.value} requestReviews={actions.requestReviews} reviewerCandidates={actions.reviewerCandidates} {coarsePointer} {t} /><MergeStateRow {entry} {snapshot} updateBranch={actions.updateBranch} {t} /><ChangesRow {entry} {snapshot} {name} {actions} {locale} {t} /><IssuesRow {snapshot} openLink={actions.openLink} {t} /></div>{/if}<ChangeRequestPrimary {entry} {snapshot} {name} {actions} {t} />{/if}</li>
