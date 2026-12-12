<!-- Port of ThreadCard in client-ui-forge/src/client/ReviewThreads.tsx: one thread, or its folded row while resolved. -->
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Tag from '../../primitives/Tag.svelte';
  import { IconCheckOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { anchorRange } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review-threads.js';
  import { INPUT_QUOTE_COPY, settleQuote } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review.js';
  import ForgeGlyph from './ForgeGlyph.svelte';
  import OriginalFile from './OriginalFile.svelte';
  import ThreadComment from './ThreadComment.svelte';
  import ThreadExcerpt from './ThreadExcerpt.svelte';
  import ThreadReply from './ThreadReply.svelte';
  import ThreadResolution from './ThreadResolution.svelte';
  import { markdownLabels } from './thread-writing.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { thread, place, actions, t } = $props();
  let open = $state(false);
  // The jump the reader folded the thread after, which no longer unfolds it.
  let foldedAt = $state(null);
  const labels = $derived(markdownLabels(t));
  const focused = $derived(actions.focused?.id === thread.id && actions.focused.revision !== foldedAt);
  // A thread resolved elsewhere while the reader writes a reply or an edit stays open, so the text is not lost.
  let drafts = $state.raw(new Set());
  // The children's effects call this; reading the set untracked keeps one form's report from waking the other's effect.
  const drafting = (form, active) => {
    const current = untrack(() => drafts);
    if (current.has(form) === active) return;
    const next = new Set(current);
    if (active) next.add(form);
    else next.delete(form);
    drafts = next;
  };
  const unfolded = $derived(open || !thread.resolved || focused || drafts.size > 0);
  // The original samples the time on every render of the card: whenever a prop (thread, place, actions, copy) or the
  // card's own state (open, folded jump, drafts) changes, ages are measured anew.
  const now = $derived.by(() => { void thread; void thread.comments; void place; void actions; void t; void open; void foldedAt; void drafts; return Date.now(); });
  const side = $derived(place.kind === 'line' ? place.side : thread.side);
  const original = $derived(place.kind === 'outdated' && thread.original !== null ? thread.original : null);
  // The composer names an outdated thread by the lines it was written on, as its label does.
  const range = $derived(place.kind === 'line' ? anchorRange(place.side, place) : original !== null ? anchorRange(thread.side, original) : null);
  const commit = $derived(thread.original === null ? null : thread.original.commit.slice(0, 7));
  const first = $derived(thread.comments[0]);
  const url = $derived(first?.url ?? null);
  const writes = $derived(actions.writes);
  const label = $derived(original !== null ? t('thread.originally', { range: anchorRange(thread.side, original) }) : range ?? t('thread.fileLevel'));
</script>
{#if !unfolded}<div class={css.folded} data-forge-thread={thread.id} data-side={side}><IconCheckOutlineRegular size={14} /><span class={css.foldedText}>{t('thread.resolvedRow', { author: first?.author?.login ?? t('thread.deletedAuthor') })}</span><button type="button" class={css.link} aria-expanded="false" onclick={() => { open = true; }}>{t('thread.expand')}</button></div>{:else}<section class={css.card} data-forge-thread={thread.id} data-side={side} data-resolved={thread.resolved ? '' : undefined} aria-label={label} tabindex="-1"><div class={css.header}><span class={css.place}>{label}{#if commit !== null}{' · '}{t('thread.onCommit', { commit })}{/if}</span>{#if place.kind === 'outdated'}<Tag tone="warning">{t('thread.outdatedTag')}</Tag>{/if}{#if thread.resolved}<Tag tone="success">{t('thread.filter.resolved')}</Tag>{/if}<span class={css.spacer}></span>{#if thread.resolved}<button type="button" class={css.link} aria-expanded="true" onclick={() => {
  open = false;
  foldedAt = actions.focused?.revision ?? null;
}}>{t('thread.collapse')}</button>{/if}{#if original !== null && thread.side === 'R'}<OriginalFile {thread} commit={original.commit} {actions} {t} />{/if}</div>{#if place.kind === 'outdated' && thread.diffHunk !== null && original !== null}<ThreadExcerpt hunk={thread.diffHunk} side={thread.side} lines={original.endLine - original.startLine + 1} />{/if}<div class={css.comments}>{#each thread.comments as comment (comment.id)}<ThreadComment {comment} last={thread.comments.length === 1} {actions} {labels} {now} {drafting} {t} />{/each}</div>{#if writes !== null && thread.viewerCanReply}<ThreadReply {thread} {writes} {drafting} {t} />{/if}<div class={css.actions}><Button size="sm" onClick={() => { settleQuote(actions.addToInput(thread, range), (accepted) => { if (!accepted) actions.inputFailed(); }); }}>{t((actions.quoteCopy ?? INPUT_QUOTE_COPY).add)}</Button>{#if url !== null}<Button size="sm" onClick={() => { actions.openLink(url); }}><ForgeGlyph forge={actions.forge} />{t('thread.openOnHost')}</Button>{/if}{#if writes !== null && thread.viewerCanResolve}<ThreadResolution {thread} {writes} {t} />{/if}</div></section>{/if}
