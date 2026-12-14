<!-- Port of ReviewThread in client-ui-forge/src/client/ReviewThread.tsx: a saved comment at its line, with its state, the
     menu of its less frequent actions, its text, and Add to input. A reference or a publication receipt can be removed
     from the view; a comment draft kept in the browser can be edited, deleted after a confirmation, or moved into the
     pending review on the code host. -->
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Tag from '../../primitives/Tag.svelte';
  import { controlAutofocus } from '../../primitives/control-dom.js';
  import { INPUT_QUOTE_COPY, reviewRange, settleQuote } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review.js';
  import { textChange } from '../shared/text-change.js';
  import CardMenu from './CardMenu.svelte';
  import DeleteConfirm from './DeleteConfirm.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  import composerCss from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  let { thread, actions, locked, outdated, t } = $props();
  let mode = $state('view');
  let body = $state(untrack(() => thread.selection.comment.body));
  let error = $state(null);
  let moving = $state(false);
  const comment = $derived(thread.selection.comment);
  // A draft published while its form is open becomes a receipt, which has neither form.
  const editing = $derived(mode === 'edit' && thread.kind === 'pending');
  const confirming = $derived(mode === 'delete' && thread.kind === 'pending');
  const quoted = $derived(editing ? { ...thread.selection, comment: { ...comment, body } } : thread.selection);
  const range = $derived(reviewRange(comment));
  const copy = $derived(actions.quoteCopy ?? INPUT_QUOTE_COPY);
  const status = $derived(thread.kind === 'pending' ? 'review.browserDraft' : thread.kind === 'published' ? 'review.published' : copy.added);
  const waiting = $derived(locked || moving);
  const save = () => actions.records?.editThread(thread.key, body) === true;
  /** Add the draft to the pending review on the code host, then delete it from the browser. */
  // The draft moved is deleted from the records it was read from, as the original's closure holds them across the await.
  async function move(add) {
    const { key, selection } = thread;
    const records = actions.records;
    moving = true;
    error = null;
    try {
      const failure = await add(selection);
      if (failure !== undefined) error = failure;
      else if (records?.editThread(key, null) !== true) error = t('review.saveFailed');
    } catch (_error) {
      error = t('review.unknown');
    } finally {
      moving = false;
    }
  }
  function select(id) {
    if (id === 'edit') {
      body = comment.body;
      mode = 'edit';
    } else if (id === 'delete') mode = 'delete';
    else {
      const removed = actions.records?.removeRecord(thread.key) ?? null;
      if (removed === null) error = t('review.saveFailed');
      else actions.onRemoved?.(removed);
    }
  }
  // A draft being edited keeps Delete, the way out of a draft whose text the reader emptied.
  const items = $derived(thread.kind === 'pending'
    ? [...editing ? [] : [{ id: 'edit', label: t('review.edit') }], { id: 'delete', label: t('review.remove') }]
    : [{ id: 'remove', label: t('review.removeRecord') }]);
  const edit = textChange((event) => {
    const value = event.currentTarget.value;
    body = value;
    if (actions.records?.editThread(thread.key, value) === true) error = null;
    else error = t('review.saveFailed');
  });
</script>
<section class={css.card} data-forge-review-thread={thread.kind} data-side={comment.side} aria-label={t('review.range', { range })}><div class={css.recordHeader}><div class={css.recordInfo}><span class={css.place}>{range}</span><Tag tone="neutral">{t(status)}</Tag>{#if outdated}<Tag tone="neutral">{t('review.outdated')}</Tag>{/if}</div>{#if !confirming}<CardMenu label={t('review.recordActions', { range })} disabled={thread.kind === 'pending' && waiting} {select} {items} />{/if}</div>{#if editing}<textarea use:controlAutofocus={true} {@attach edit} class={composerCss.input} rows={3} value={body} defaultValue={body} disabled={locked} aria-label={t('review.comment')}></textarea>{:else}<div class={css.plain}>{comment.body}</div>{/if}{#if confirming}<DeleteConfirm question={t('thread.deleteConfirm')} confirmLabel={t('review.remove')} disabled={waiting} {error} cancel={() => { error = null; mode = 'view'; }} confirm={() => { if (actions.records?.editThread(thread.key, null) !== true) error = t('review.saveFailed'); }} {t} />{/if}{#if error !== null && !confirming}<div class={composerCss.error} role="alert">{error}</div>{/if}<div class={css.actions}><Button size="sm" disabled={quoted.comment.body.trim() === ''} onClick={() => {
  settleQuote(actions.addToInput(quoted), (accepted) => { if (!accepted) error = t(copy.failed); });
}}>{t(copy.add)}</Button>{#if editing}<Button size="sm" disabled={waiting || body.trim() === ''} onClick={() => {
  if (save()) { mode = 'view'; error = null; } else error = t('review.saveFailed');
}}>{t('review.done')}</Button>{/if}{#if thread.kind === 'pending' && actions.queue !== undefined && mode === 'view' && !outdated}<Button size="sm" disabled={waiting} onClick={() => { void move(actions.queue); }}>{t(moving ? 'review.publishing' : actions.reviewStarted === true ? 'review.queue' : 'review.startReview')}</Button>{/if}{#if thread.kind === 'published' && actions.openLink !== undefined}<Button size="sm" onClick={() => { actions.openLink?.(thread.url); }}>{t('review.recheck')}</Button>{/if}</div></section>
