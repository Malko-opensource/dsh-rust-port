<!-- Port of packages/client/ui-message-feedback/src/client/FeedbackDialog.tsx.
     The feedback dialog and its acknowledgement and failure toasts, rendered as one entry of
     `conversation.input.overlay` so each Session owns exactly one of each. The Modal and the Toast both portal to
     `document.body`; the overlay slot only supplies the per-session controller and the composer card the toast centers
     over. -->
<script>
  import Button from '../primitives/Button.svelte';
  import Modal from '../primitives/Modal.svelte';
  import Toast from '../primitives/Toast.svelte';
  import {IconWarningOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-message-feedback/src/client/FeedbackDialog.module.css';

  /**
   * The chips in presentation order. A client bundle may not import a Host
   * package's values, so the taxonomy is restated as a complete record of the
   * `FeedbackCategory` union: a missing or foreign id is a compile error.
   */
  const CATEGORY_CHIPS = {
    'task-result': true,
    'instruction-following': true,
    'product-interaction': true,
    'service-stability': true,
    'resource-cost': true,
    'security-privacy-permission': true,
    'other': true,
  };
  const CATEGORIES = Object.keys(CATEGORY_CHIPS);

  /** Failure codes with their own copy; every other code reads the generic line. */
  const FAILURE_COPY = {
    'version-conflict': 'error.conflict',
    'note-too-large': 'error.noteTooLarge',
  };

  /** The dialog hook, the draft verbs, and the locale seat. */
  let {useDialog, edit, submit, dismiss, dismissFailure, dismissToast, t} = $props();
  const state = $derived(useDialog(s => s));
  // The toast centers over the composer card this entry renders inside of.
  let card = $state.raw(null);
  const probe = (node) => { card = node.closest('[data-composer-card]') ?? null; };
  const toast = $derived(state.toast);
  const onToastDone = () => { dismissToast(toast); };
  // A toast retires with the entry that showed it: the Toast's own timer dies
  // on unmount, and the Session's controller must not replay it on return.
  $effect(() => {
    const shown = toast;
    const retire = dismissToast;
    return () => { retire(shown); };
  });
  const failureCode = $derived(state.failure);
  const failure = $derived(failureCode === null ? null : t(FAILURE_COPY[failureCode] ?? 'error.generic'));
  const onFailureDone = () => { dismissFailure(); };
</script>

{#snippet warningIcon()}<IconWarningOutlineRegular />{/snippet}
{#snippet footer()}<Button variant="primary" className={css.submit} disabled={state.submitting}
  onClick={() => { void submit(); }}>{state.submitting ? t('submitting') : t('submit')}</Button>{/snippet}
<span {@attach probe} hidden></span>{#if toast > 0 && failure === null}{#key toast}<Toast text={t('toast.recorded')} tone="success"
  anchor={card} onDone={onToastDone} />{/key}{/if}{#if failure !== null}{#key `failure-${failureCode}`}<Toast text={failure}
  icon={warningIcon} anchor={card} holdMs={6000} onDone={onFailureDone} />{/key}{/if}<Modal open={state.target !== null}
  title={t('dialog.title')} closeLabel={t('close')} onClose={dismiss} className={css.dialog} {footer}><div class={css.categories}
  role="group" aria-label={t('dialog.categories')}>{#each CATEGORIES as category (category)}<button type="button"
  class={state.category === category ? `${css.chip} ${css.chipActive}` : css.chip} aria-pressed={state.category === category}
  disabled={state.submitting} onclick={() => { edit({category:state.category === category ? null : category}); }}>{t(`category.${category}`)}</button>{/each}</div><textarea
  class={css.detail} aria-label={t('dialog.detail')} placeholder={t('dialog.hint')} value={state.text} defaultValue={state.text} readonly={state.submitting}
  oninput={(event) => { edit({text:event.currentTarget.value}); }}></textarea></Modal>
