<!-- Port of client-ui-forge/src/client/WorktreeNameDialog.tsx: names the new branch of a requested worktree. -->
<script>
  import { textChange } from '../shared/text-change.js';
  import clsx from 'clsx';
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import Input from '../../primitives/Input.svelte';
  import Modal from '../../primitives/Modal.svelte';
  import { branchLabel, branchNameProblem } from '../../client-modules/packages/experimental/client-ui-forge/src/branch-name.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/WorktreeNameDialog.module.css';
  let { mode, initial, prefix, from, named, submit, close, t } = $props();
  let value = $state(untrack(() => initial));
  let refusal = $state.raw(null);
  let busy = $state(false);
  // React mints two ids; Svelte allows one $props.id() per component, so the message id derives from it.
  const fieldId = $props.id();
  const messageId = `${fieldId}x1`;
  // The starting prefix names no branch yet, so it gets the hint rather than a rule it breaks, such as a trailing `/`.
  const blank = $derived(value === prefix);
  const problem = $derived(blank ? null : branchNameProblem(value));
  const error = $derived(problem !== null ? t(`branchName.${problem}`) : refusal?.name === value ? refusal.text : null);
  const retry = $derived(mode === 'retry');
  const send = (name) => {
    busy = true;
    void submit(name).then((result) => {
      busy = false;
      if (result === 'accepted') close();
      else if (name !== null && result === 'branch-exists') refusal = { name, text: t('branchName.exists', { name }) };
      else if (name !== null && result === 'invalid-name') refusal = { name, text: t('branchName.invalid') };
    });
  };
  const confirmable = $derived(!busy && error === null && !blank);
  const base = $derived(from === null ? null : branchLabel(from));
  const hint = $derived(blank && prefix !== '' ? t('nameDialog.prefixOnly') : base === null ? t('nameDialog.hintHead') : t('nameDialog.hint', { branch: base }));
  // Reports as React's onChange does, on input and on a scripted change event alike.
  const nameChange = textChange((event) => { value = event.target.value; });
  const nameField = node => ({ destroy: nameChange(node) });
</script>
{#snippet footer()}{#if named && !retry}<Button variant="outline" className={css.auto} disabled={busy} onClick={() => { send(null); }}>{t('nameDialog.auto')}</Button>{/if}<Button variant="outline" onClick={close}>{t('nameDialog.cancel')}</Button><Button variant="primary" disabled={!confirmable} onClick={() => { send(value); }}>{t(retry ? 'nameDialog.retry' : 'nameDialog.confirm')}</Button>{/snippet}
<Modal open onClose={close} title={t(retry ? 'nameDialog.retryTitle' : 'nameDialog.title')} closeLabel={t('nameDialog.close')} {footer}><div class={css.form} data-forge-worktree-name=""><label class={css.label} for={fieldId}>{t('nameDialog.field')}</label><Input id={fieldId} data-modal-autofocus="true" className={clsx(css.field, error !== null && css.invalid)} {value} spellcheck="false" autocapitalize="off" autocomplete="off" aria-invalid={String(error !== null)} aria-describedby={messageId} attach={nameField} onkeydown={(event) => {
  if (event.key !== 'Enter' || event.isComposing) return;
  event.preventDefault();
  if (confirmable) send(value);
}} /><p id={messageId} class={clsx(css.message, error !== null && css.error)} role={error === null ? undefined : 'alert'}>{error ?? hint}</p></div></Modal>
