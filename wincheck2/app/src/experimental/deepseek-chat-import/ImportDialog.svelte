<script>
// Port of ImportDialog (ImportSessions.tsx): choose an export archive and a Workspace, upload with progress, then
// summarize. Closing or unmounting aborts the running request; late progress and outcomes are ignored.
import { onDestroy, untrack } from 'svelte';
import css from '../../ported/packages/experimental/deepseek-chat-import/src/client/ImportSessions.module.css';
import { fileSizeText } from '../../ported/packages/client/ui-primitives/src/client/file-size.ts';
import Button from '../../primitives/Button.svelte';
import Modal from '../../primitives/Modal.svelte';
import FactoryOutlet from '../../FactoryOutlet.svelte';
import { IconChevronDownOutlineRegular, IconFolderCloseRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
import { failureText, plural, progressAttributes, runningText } from './import-text.js';
let { importArchive, renderFactorySlot, useSessions, useWorkspaces, onClose, t } = $props();
const workspaces = $derived(useWorkspaces(state => state.items));
const currentSessionId = $derived(useSessions(state => Object.values(state.byId)
  .find(session => (session.retainedBy.mainView ?? 0) > 0)?.id));
let file = $state.raw(null);
let workspaceId = $state(untrack(() => workspaces.find(workspace => currentSessionId !== undefined && workspace.sessionIds.includes(currentSessionId))?.workspaceId));
let pickerOpen = $state(false);
let dialog = $state.raw({ phase: 'editing', error: null });
let fileInput;
const workspaceButton = { current: null };
let request = null;
onDestroy(() => { request?.abort(); });
const workspace = $derived(workspaces.find(item => item.workspaceId === workspaceId));
const running = $derived(dialog.phase === 'running');
const close = () => {
  request?.abort();
  onClose();
};
const submit = (chosen, target) => {
  const controller = new AbortController();
  request = controller;
  dialog = { phase: 'running', progress: { phase: 'uploading', fraction: 0 } };
  void importArchive(chosen, target.workspaceId, (progress) => {
    if (!controller.signal.aborted) dialog = { phase: 'running', progress };
  }, controller.signal).then((outcome) => {
    if (controller.signal.aborted) return;
    dialog = outcome.ok
      ? { phase: 'done', result: outcome.result, workspace: target.title }
      : { phase: 'editing', error: failureText(outcome, t) };
  }, (error) => {
    if (controller.signal.aborted) return;
    dialog = { phase: 'editing', error: t('error.unknown', { message: error instanceof Error ? error.message : String(error) }) };
  });
};
const progressText = $derived(dialog.phase === 'running' ? runningText(dialog.progress, t) : t('dialog.import'));
const picker = $derived(renderFactorySlot('workspace.picker', {
  open: pickerOpen,
  anchorRef: workspaceButton,
  selectedId: workspaceId,
  onPick: (id) => {
    workspaceId = id;
    pickerOpen = false;
    dialog = { phase: 'editing', error: null };
  },
  onClose: () => { pickerOpen = false; },
}));
// ProgressBar spreads value/max only when known: remove them (not value=0) for the indeterminate reading phase.
const progressValue = progress => (node) => {
  const attributes = progressAttributes(progress);
  for (const name of ['value', 'max']) {
    if (attributes[name] === undefined) node.removeAttribute(name);
    else node.setAttribute(name, String(attributes[name]));
  }
};
const choose = (event) => {
  const chosen = event.target.files?.[0];
  if (chosen !== undefined) {
    file = chosen;
    dialog = { phase: 'editing', error: null };
  }
  event.target.value = '';
};
</script>
{#snippet doneFooter()}<Button variant="primary" onClick={close}>{t('dialog.done')}</Button>{/snippet}
{#snippet summary()}{@const result = dialog.result}<div class={css.summary} role="status"><p>{t(plural('result.imported', result.sessionIds.length), { count: String(result.sessionIds.length), name: dialog.workspace })}</p>{#if result.omittedByLimit > 0}<p>{t(plural('result.omitted', result.omittedByLimit), { count: String(result.omittedByLimit) })}</p>{/if}{#if result.skipped.length > 0}<p>{t(plural('result.skipped', result.skipped.length), { count: String(result.skipped.length) })}</p>{/if}</div>{/snippet}
{#snippet editFooter()}<Button variant="outline" onClick={close}>{t('dialog.cancel')}</Button><Button variant="primary" disabled={running || file === null || workspace === undefined} onClick={!running && file !== null && workspace !== undefined ? () => { submit(file, workspace); } : undefined}>{progressText}</Button>{/snippet}
{#snippet fileLabel()}{file === null ? t('dialog.chooseFile') : t('dialog.changeFile')}{/snippet}
{#snippet fields()}<div class={css.fields}><div class={css.field}><span class={css.label}>{t('dialog.file')}</span><div class={css.value}>{#if file !== null}<span class={css.fileName} title={file.name}>{file.name}</span>{/if}{#if file !== null}<span class={css.fileSize}>{fileSizeText(file.size)}</span>{/if}<Button className={css.fileButton} variant="outline" size="sm" disabled={running} data-modal-autofocus="true" onClick={() => { fileInput?.click(); }}>{@render fileLabel()}</Button><input bind:this={fileInput} class={css.hiddenInput} type="file" accept=".zip,application/zip" aria-label={t('dialog.file')} tabindex="-1" onchange={choose} /></div></div><div class={css.field}><span class={css.label}>{t('dialog.workspace')}</span><div class={css.value}><button bind:this={workspaceButton.current} type="button" class={css.workspaceButton} disabled={running} aria-haspopup="menu" aria-expanded={String(pickerOpen)} title={workspace?.path} onclick={() => { pickerOpen = !pickerOpen; }}><IconFolderCloseRegular size={16} /><span class={css.workspaceTitle}>{workspace?.title ?? t('dialog.chooseWorkspace')}</span><IconChevronDownOutlineRegular size={14} /></button><FactoryOutlet request={picker} /></div></div></div>{#if dialog.phase === 'running'}<progress class={css.progress} aria-label={progressText} {@attach progressValue(dialog.progress)}></progress>{/if}{#if dialog.phase === 'editing' && dialog.error !== null}<div class={css.error} role="alert">{dialog.error}</div>{/if}{/snippet}
<!-- One Modal for both phases: React reconciles the two <Modal> returns as the same instance, so the dialog (and its
     modal layer and focus) stays mounted when the summary replaces the form. -->
<Modal open onClose={close} closeLabel={t('dialog.close')} title={t('dialog.title')} description={dialog.phase === 'done' ? undefined : t('dialog.description')} footer={dialog.phase === 'done' ? doneFooter : editFooter} children={dialog.phase === 'done' ? summary : fields} />
