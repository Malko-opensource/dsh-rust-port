<!-- Port of DeleteConfirm in client-ui-forge/src/client/ReviewThreads.tsx: a deletion question under the content it deletes. -->
<script>
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  import composerCss from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  let { question, confirmLabel, disabled, error, cancel, confirm, t } = $props();
</script>
<div class={css.confirm} role="group" aria-label={question}><span class={css.confirmText}>{question}</span><Button size="sm" {disabled} onClick={cancel}>{t('review.cancel')}</Button><Button size="sm" variant="primary" {disabled} onClick={confirm}>{confirmLabel}</Button>{#if error !== null}<div class={clsx(composerCss.error, css.confirmError)} role="alert">{error}</div>{/if}</div>
