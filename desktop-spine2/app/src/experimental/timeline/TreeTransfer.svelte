<script>
// Port of TreeTransfer (TreeTransfer.tsx): review a local checkpoint or confirm deletion through the same
// user-owned storage path.
import { onDestroy } from 'svelte';
import Button from '../../primitives/Button.svelte';
import Modal from '../../primitives/Modal.svelte';
import { formatProgress } from '../../projected-ui/packages/experimental/timeline/src/client/Progress/values.js';
import { Checkpoint, CHECKPOINT_BYTES } from './model/checkpoint.ts';
import { measureAll } from './tasks.js';
import { exportTree } from './tree-transfer.js';
// Original: `import { randomUUID } from '@deepseek-ai/dsh-util-crypto'` (getRandomValues only; works on plain-HTTP LAN origins).
import { randomUUID } from '../../ported/packages/util/crypto/src/browser-base64.js';
let { mode, sessionId, tree, view, running, decimals, close, imported, removed, importTree, removeTree, t } = $props();
let input = $state();
let version = 0;
let requestId = randomUUID();
let saving = false;
let file = $state.raw(null);
let proceed = $state(false);
let copy = $state(false);
let busy = $state(false);
let error = $state(null);
onDestroy(() => { version++; });
const read = async (selected) => {
  const current = ++version;
  busy = true;
  file = null;
  error = null;
  try {
    if (selected.size > CHECKPOINT_BYTES) throw new Error('Timeline checkpoint exceeds 2 MiB');
    const content = await selected.text();
    if (version !== current) return;
    const checkpoint = Checkpoint.fromString(content);
    file = { name: selected.name, content, checkpoint };
    requestId = randomUUID();
  } catch (caught) {
    if (version === current) error = caught instanceof Error ? caught.message.slice(0, 1000) : t('treeTransferFailed');
  } finally {
    if (version === current) busy = false;
  }
};
const remove = $derived(mode === 'remove' && tree !== undefined);
const submit = $derived(remove
  ? async () => {
    const result = await removeTree(tree.id);
    removed(result.removed && !result.notified && !result.draft);
  }
  : mode === 'import' && file !== null
    ? async () => {
      const result = await importTree({ id: requestId, content: file.content, copy, continue: proceed });
      imported(result.tree, proceed && !result.notified);
    }
    : undefined);
const perform = async (run) => {
  if (saving) return;
  saving = true;
  busy = true;
  error = null;
  try {
    await run();
    close();
  } catch (caught) {
    error = caught instanceof Error ? caught.message.slice(0, 1000) : t('treeTransferFailed');
  } finally {
    saving = false;
    busy = false;
  }
};
const progress = $derived(file === null ? 0 : (measureAll(file.checkpoint.tasks).get(null)?.progress ?? 0));
</script>
{#snippet footer()}{#if remove}<Button disabled={busy} onClick={() => {
  try {
    // Props may arrive as reactive proxies, which structuredClone inside the checkpoint encoder rejects.
    exportTree($state.snapshot(tree), $state.snapshot(view.annotations), sessionId);
  } catch (caught) {
    error = caught instanceof Error ? caught.message : t('treeTransferFailed');
  }
}}>{t('exportTree')}</Button>{/if}<Button disabled={busy} onClick={close}>{t('cancel')}</Button><Button variant={mode === 'remove' ? 'outline' : 'primary'} className={mode === 'remove' ? 'timeline-delete' : undefined} disabled={busy || running || submit === undefined} onClick={submit === undefined ? undefined : () => { void perform(submit); }}>{t(busy ? 'saving' : mode === 'remove' ? 'deleteTree' : 'importTree')}</Button>{/snippet}
<Modal open={mode !== null} onClose={() => { if (!busy) close(); }} title={t(mode === 'remove' ? 'deleteTree' : 'importTree')} closeLabel={t('cancel')} className="timeline-transfer" description={remove ? t('deleteTreeHint', { title: tree.title }) : t('checkpointHint')} {footer}>{#if mode === 'import'}<div class="timeline-transfer-options"><input bind:this={input} type="file" accept=".json,application/json" hidden aria-label={t('chooseCheckpoint')} onchange={(event) => {
  const selected = event.currentTarget.files?.[0];
  event.currentTarget.value = '';
  if (selected !== undefined) void read(selected);
}} /><Button variant="outline" disabled={busy} data-modal-autofocus="true" onClick={() => input?.click()}>{t('chooseCheckpoint')}</Button>{#if file !== null}<div><strong>{file.checkpoint.toJson().title}</strong><p class="timeline-muted">{file.name}</p><p>{`${t('taskCount', { count: file.checkpoint.tasks.length })} · ${formatProgress(progress, decimals)}%`}</p></div>{/if}<label><input type="checkbox" disabled={busy} checked={proceed} onchange={(event) => { proceed = event.currentTarget.checked; requestId = randomUUID(); }} />{t('continueCheckpoint')}</label><label><input type="checkbox" disabled={busy} checked={copy} onchange={(event) => { copy = event.currentTarget.checked; requestId = randomUUID(); }} />{t('copyCheckpoint')}</label></div>{/if}{#if running}<p role="status">{t('treeIdleRequired')}</p>{/if}{#if error !== null}<p class="timeline-error" role="alert">{error}</p>{/if}</Modal>
