<!-- Port of DisableConfirmationForm (TeamDisableConfirmation.tsx:44-75 @ 841f76d): one confirmation keeps its failure
     visible until retry or cancellation. -->
<script>
  import Button from '../primitives/Button.svelte';
  import Modal from '../primitives/Modal.svelte';
  import css from '../ported/packages/client/ui-agent-team/src/client/TeamDisableConfirmation.module.css';

  let { sessionId, cancelDisable, disableTeam, t } = $props();
  let state = $state.raw({ kind: 'ready' });
  const saving = $derived(state.kind === 'saving');
  const cancel = () => {
    if (!saving) cancelDisable(sessionId);
  };
  const confirm = () => {
    if (saving) return;
    // The form's Session is fixed for its lifetime (keyed by it); Svelte props stay live after a replacement request
    // unmounts this form, so the outcome is settled for the Session captured here, as the React closure does.
    const target = sessionId;
    state = { kind: 'saving' };
    void disableTeam(target).then((failure) => {
      if (failure === null) cancelDisable(target);
      else state = { kind: 'failed', message: failure };
    }, (error) => {
      state = { kind: 'failed', message: error instanceof Error ? error.message : String(error) };
    });
  };
</script>
{#snippet footer()}<Button variant="outline" disabled={saving} data-modal-autofocus="true" onClick={cancel}>{t('disable.cancel')}</Button><Button
  variant="primary" disabled={saving} onClick={confirm}>{t('disable.confirm')}</Button>{/snippet}
{#snippet body()}<div class={css.copy}><p>{t('disable.description')}</p><p>{t('disable.warning')}</p></div>{#if state.kind === 'failed'}<p
  role="alert" class={css.error}>{t('mode.failed', { message: state.message })}</p>{/if}{/snippet}
<Modal open tone="warning" title={t('disable.title')} closeLabel={t('disable.close')} onClose={cancel} className={css.dialog ?? ''}
  contentClassName={css.content ?? ''} {footer} children={body} />
