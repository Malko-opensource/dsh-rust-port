<!-- Port of client-ui-forge/src/client/SubmitReview.tsx: review submission with summary, decision, pending-comment count and discarding. -->
<script>
  import { textChange } from '../shared/text-change.js';
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import Modal from '../../primitives/Modal.svelte';
  import { snapshot } from '../../sidebar-snapshot.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/SubmitReview.module.css';
  import reviewCss from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  import { initialChecked } from './field-defaults.js';
  let { queue, url, headSha, pending, events, busy, error, submit, discard, close, check, reconcile, t } = $props();
  const state = $derived(snapshot(queue));
  let confirming = $state(false);
  const name = $props.id();
  const summaryHint = `${name}-summary-hint`;
  const requiresSummary = $derived(state.event === 'request-changes');
  const locked = $derived(busy || state.uncertain !== null);
  const allowed = event => events === null || events.includes(event);
  // A decision kept from another change request stays chosen until the reader picks an allowed one.
  const refused = $derived(!allowed(state.event));
  // The host allows only comments, as GitHub does for the author of a pull request.
  const commentOnly = $derived(events !== null && events.length === 1 && events[0] === 'comment');
  const count = $derived(pending?.comments ?? state.comments.length);
  // Drafts kept in the browser join only a review published without a pending one on the code host.
  const blocked = $derived(pending !== null && state.comments.length > 0);
  const stale = $derived(pending === null
    && state.comments.some(item => item.source.kind !== 'change' || item.source.url !== url || item.source.headSha !== headSha));
  const empty = $derived((pending === null && state.comments.some(item => item.comment.body.trim() === ''))
    || (requiresSummary && state.body.trim() === '')
    || (state.event === 'comment' && state.body.trim() === '' && count === 0));
  const notice = $derived(state.error !== null ? t(state.error === 'load' ? 'review.loadFailed' : 'review.saveFailed')
    : blocked ? t('review.browserDrafts', { count: state.comments.length }) : stale ? t('review.stale') : error);
  let form = $state(null);
  // The fields show the queue, as React's controlled fields do: when the queue refuses a change (an uncertain write, or
  // storage that cannot save it), the summary and the chosen decision return to what the queue holds.
  function summarize(body, event) {
    queue.summarize(body, event);
    const held = queue.getSnapshot();
    const summary = form?.querySelector('textarea');
    if (summary && summary.value !== held.body) summary.value = held.body;
    for (const option of form?.querySelectorAll('input[type=radio]') ?? []) option.checked = option.value === held.event;
  }
  // Reports as React's onChange does, on input and on a scripted change event alike.
  const summaryChange = textChange((event) => { summarize(event.target.value, state.event); });
</script>
{#snippet footer()}{#if discard !== undefined}<Button variant="outline" className={clsx(css.discard)} disabled={locked || confirming} onClick={() => { confirming = true; }}>{t('review.discard')}</Button>{/if}<Button variant="outline" onClick={close}>{t('review.cancel')}</Button><Button variant="primary" disabled={locked || confirming || blocked || stale || empty || refused || state.error !== null} onClick={submit}>{t(busy && !confirming ? 'review.submitting' : 'review.submit')}</Button>{/snippet}
<Modal open onClose={close} title={t('review.submit')} closeLabel={t('review.close')} className={clsx(css.modal)} contentClassName={clsx(css.content)} {footer}><div class={css.form} bind:this={form}><div class={css.count}>{t('review.drafts', { count })}</div>{#if discard !== undefined && confirming}<div class={css.confirm} role="group" aria-label={t('review.discard')}><span class={css.confirmText}>{t('review.discardConfirm', { count })}</span><Button size="sm" variant="outline" disabled={busy} onClick={() => { confirming = false; }}>{t('review.cancel')}</Button><Button size="sm" variant="primary" disabled={busy} onClick={discard}>{t(busy ? 'review.discarding' : 'review.discard')}</Button></div>{/if}<div class={css.summary}><textarea data-modal-autofocus="true" class={clsx(reviewCss.input, css.input)} rows={4} disabled={locked} value={state.body} defaultValue={state.body} aria-label={t('review.summary')} placeholder={t('review.summary')} required={requiresSummary} aria-describedby={requiresSummary ? summaryHint : undefined} {@attach summaryChange}></textarea><div id={summaryHint} class={css.hint} role="status">{requiresSummary ? t('review.summaryRequired') : ''}</div></div><div class={css.decisions}>{#each ['comment', 'approve', 'request-changes'] as value (value)}<label><input type="radio" {name} {value} checked={state.event === value} {@attach initialChecked(() => state.event === value)} disabled={locked || !allowed(value)} onchange={() => { summarize(state.body, value); }} />{t(value === 'comment' ? 'review.commentOnly' : value === 'approve' ? 'review.approve' : 'review.requestChanges')}</label>{/each}</div>{#if commentOnly}<div class={css.hint}>{t('review.decisionsLimited')}</div>{/if}{#if notice !== null}<div class={css.error} role="alert">{notice}</div>{/if}{#if state.uncertain !== null && !busy}<div class={css.reconcile}><Button size="sm" variant="outline" onClick={check}>{t('review.recheck')}</Button><Button size="sm" variant="outline" onClick={reconcile}>{t('review.confirmRetry')}</Button></div>{/if}</div></Modal>
