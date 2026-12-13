<script>
// Port of AnnotationEditor (Annotations.tsx): edit a discussion draft and keep its identity across failed saves.
import Button from '../../primitives/Button.svelte';
import { emptyDraft } from '../../client-modules/packages/experimental/timeline/src/client/store.js';
import { newId } from './records.js';
let { target, draft, update, save, t } = $props();
const label = $props.id();
let input = $state();
let sending = false;
const open = $derived(draft.open);
$effect(() => { if (open) input?.focus(); });
// React keeps a controlled textarea's defaultValue (its text content) equal to the value.
const syncDefault = text => (node) => { node.defaultValue = text; };
const submit = async (event) => {
  event.preventDefault();
  const { text, id, busy } = draft;
  if (sending || busy || !text.trim()) return;
  sending = true;
  const identity = id ?? newId('note');
  update({ id: identity, busy: true, messageKey: null });
  try {
    const result = await save({ id: identity, target, text: text.trim() });
    update({ ...emptyDraft, messageKey: result.notified ? 'annotationSaved' : 'annotationNotifyFailed' });
  } catch {
    update({ busy: false, messageKey: 'annotationSaveFailed' });
  } finally {
    sending = false;
  }
};
</script>
{#if draft.open}<form class="timeline-annotation-editor" onsubmit={(event) => { void submit(event); }} aria-busy={String(draft.busy)}><label for={`${label}-input`}>{t('addAnnotation')}</label><textarea id={`${label}-input`} bind:this={input} value={draft.text} {@attach syncDefault(draft.text)} maxlength={4000} rows={4} placeholder={t('annotationPlaceholder')} disabled={draft.busy} oninput={(event) => { update({ text: event.currentTarget.value, id: null, messageKey: null }); }}></textarea><div><span class="timeline-annotation-count">{draft.text.length} / 4,000</span><Button type="button" disabled={draft.busy} onClick={() => { update(emptyDraft); }}>{t('cancelAnnotation')}</Button><Button type="submit" disabled={draft.busy || !draft.text.trim()}>{t('saveAnnotation')}</Button></div></form>{/if}{#if draft.messageKey !== null}<p class={draft.messageKey === 'annotationSaveFailed' ? 'timeline-error' : 'timeline-muted'} role={draft.messageKey === 'annotationSaveFailed' ? 'alert' : 'status'}>{t(draft.messageKey)}</p>{/if}
