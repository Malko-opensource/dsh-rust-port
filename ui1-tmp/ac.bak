<!-- Port of Composer in client-ui-forge/src/client/review-page/ReviewActivity.tsx: the field that adds a comment. -->
<script>
  import Button from '../../../primitives/Button.svelte';
  import ShortcutKeys from '../../../primitives/ShortcutKeys.svelte';
  import { sendKeys } from './review-activity-ui.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { url, forge, comment, onPosted, t } = $props();
  let text = $state('');
  let busy = $state(false);
  let error = $state(null);
  let field = $state(null);
  const keys = sendKeys();
  // The field is as tall as its text, between the heights its style allows.
  $effect(() => {
    void text;
    const element = field;
    element?.style.setProperty('height', 'auto');
    element?.style.setProperty('height', `${element?.scrollHeight}px`);
  });
  // One comment is sent at a time; the field stays focused and read-only meanwhile. The outcome is told with the
  // provider, copy and callback of the submission, as the original's handler closes over the render that sent it.
  const post = async () => {
    if (busy || text.trim() === '') return;
    const sent = { url, text, forge, comment, onPosted, t };
    busy = true;
    error = null;
    const result = await sent.comment(sent.url, sent.text);
    busy = false;
    if (result.ok) {
      text = '';
      sent.onPosted();
    } else if (result.error.code === 'forgePanel/action-unknown' && sent.forge !== null) {
      error = sent.t('review.unknown', { forge: sent.forge });
    } else {
      error = sent.t('reviewPage.activity.commentFailed', { message: result.error.message });
    }
  };
</script>
<div class={css.activityCompose}><div class={css.activityComposer} aria-busy={busy}><textarea bind:this={field} rows={3} value={text} defaultValue={text} readonly={busy} aria-label={t('reviewPage.activity.commentPlaceholder')} placeholder={t('reviewPage.activity.commentPlaceholder')} oninput={(event) => { text = event.target.value; }} onkeydown={(event) => {
  if (event.key === 'Enter' && (event.metaKey || event.ctrlKey) && !event.isComposing) {
    event.preventDefault();
    void post();
  }
}}></textarea><div class={css.activityComposerFoot}><span class={css.activityComposerHint}>{forge === null ? t('reviewPage.activity.commentHintPlain') : t('reviewPage.activity.commentHint', { forge })}</span><span class={css.activityComposerKeys} aria-hidden="true"><ShortcutKeys {keys} /></span><Button size="sm" variant="primary" className={css.activitySend} disabled={busy || text.trim() === ''} onClick={() => { void post(); }}>{t(busy ? 'reviewPage.activity.commenting' : 'reviewPage.activity.comment')}</Button></div></div>{#if error !== null}<p class={css.activityError} role="alert">{error}</p>{/if}</div>
