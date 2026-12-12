<!-- Port of ReviewComposer in client-ui-forge/src/client/ReviewComposer.tsx: plain-text comment editor for a frozen selection. -->
<script>
  import clsx from 'clsx';
  import { onMount, untrack } from 'svelte';
  import ForwardSlot from '../../ForwardSlot.svelte';
  import Button from '../../primitives/Button.svelte';
  import { INPUT_QUOTE_COPY, reviewRange, settleQuote } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review.js';
  import { textChange } from '../shared/text-change.js';
  import SplitAction from './SplitAction.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  // `actions.renderActions(owner)` returns the `forge.diff.comment.actions` slot request, rendered by ForwardSlot.
  let { selection, actions, close, visible = true, t } = $props();
  // The native field owns draft text; only action availability changes the surrounding state.
  let body = untrack(() => selection.comment.body);
  // Set once, as React's initTextarea sets the live value (which marks it edited); later bodies change only the reset
  // default, as the original's uncontrolled defaultValue does.
  const initialBody = body;
  let empty = $state(untrack(() => body.trim() === ''));
  let busy = $state(false);
  let error = $state(null);
  const copy = $derived(actions.quoteCopy ?? INPUT_QUOTE_COPY);
  let running = false;
  let input;
  onMount(() => { input?.focus(); });
  const comment = () => ({ ...selection, comment: { ...selection.comment, body } });
  const range = $derived(reviewRange(selection.comment));
  // React's onChange: every edit, and a change event that finds a value the field did not report.
  const typed = textChange((event) => {
    body = event.target.value;
    const nextEmpty = body.trim() === '';
    if (nextEmpty !== empty) empty = nextEmpty;
    if (error !== null) error = null;
  });
  /** Send the comment to the code host, closing the form once it is taken and keeping its text otherwise. */
  const send = async (destination) => {
    if (running || destination === undefined) return;
    running = true;
    busy = true;
    error = null;
    try {
      const failure = await destination(comment());
      if (failure === undefined) close();
      else error = failure;
    } catch (_error) {
      error = t('review.unknown');
    } finally {
      running = false;
      busy = false;
    }
  };
</script>
<section class={css.root} aria-label={t('review.range', { range })} data-forge-comment={`${selection.comment.side}${selection.comment.startLine}-${selection.comment.endLine}`}><div class={css.title}>{t('review.range', { range })}</div><textarea bind:this={input} class={css.input} rows={3} value={initialBody} defaultValue={selection.comment.body} disabled={busy} aria-label={t('review.comment')} placeholder={t('review.comment')} {@attach typed}></textarea>{#if error !== null}<div class={css.error} role="alert">{error}</div>{/if}<div class={css.actions}><Button size="sm" className={clsx(css.cancel)} disabled={busy} onClick={close}>{t('review.cancel')}</Button><Button size="sm" variant={actions.queue === undefined ? 'primary' : 'outline'} disabled={busy || empty} onClick={() => {
  const selected = comment();
  settleQuote(actions.addToInput(selected), (accepted) => {
    if (accepted) { actions.onQuoted?.(selected); close(); }
    else error = t(copy.failed);
  });
}}>{t(copy.add)}</Button>{#if actions.renderActions !== undefined}{@const slot = actions.renderActions({
  selection: { path: selection.comment.path, side: selection.comment.side, startLine: selection.comment.startLine, endLine: selection.comment.endLine },
  empty,
  busy,
  send: (deliver) => { void send(async () => await deliver(body)); },
})}{#if slot != null}<ForwardSlot request={slot} />{/if}{/if}{#if visible && actions.queue !== undefined}<SplitAction disabled={busy || actions.publishingBlocked === true || empty} label={t(busy ? 'review.publishing' : actions.reviewStarted === true ? 'review.queue' : 'review.startReview')} run={() => { void send(actions.queue); }} menuLabel={t('review.hostActions')} other={actions.publish === undefined ? undefined : t('review.publish')} menu={() => { void send(actions.publish); }} />{/if}{#if actions.queue === undefined && actions.publish !== undefined}<Button size="sm" variant="primary" disabled={busy || actions.publishingBlocked === true || empty} onClick={() => { void send(actions.publish); }}>{t('review.publish')}</Button>{/if}</div></section>
