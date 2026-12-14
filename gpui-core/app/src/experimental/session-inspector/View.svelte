<script>
// Port of SessionInspectorView (views/View.tsx): one Sidebar Inspector with locally selected Chat and Session-log
// presentations, an in-toolbar presentation selector and the Chat picker. `<InspectorTable key={mode}>` → {#key mode}.
import { untrack } from 'svelte';
import SessionInspectorViewSVGMarkup from '../../projected-ui/packages/experimental/session-inspector/src/client/views/View/SessionInspectorViewSVGMarkup.svelte';
import css from '../../ported/packages/experimental/session-inspector/src/client/views/inspector.module.css';
import InspectorTable from './InspectorTable.svelte';
import { InspectorChatRevealer } from './reveal.js';
let { useSession, useDocumentPortal, useMediaQuery, chatRoot, pickChat, resolveChatTargets, useChatRows, useLogRows,
  useChatRecord, useLogRecord, loadOlder, objects, recordType, logChatTarget, pickRow, t } = $props();
let mode = $state('session-log');
let picking = $state(false);
let pickFailed = $state(false);
let pickedRow = $state.raw();
let pickButton = $state();
const Portal = $derived(useDocumentPortal());
const reducedMotion = $derived(useMediaQuery('(prefers-reduced-motion: reduce)'));
const chat = $derived(mode === 'chat-node');
const revealer = $derived(new InspectorChatRevealer(chatRoot));
$effect(() => {
  const current = revealer;
  void mode;
  return () => { current.dispose(); };
});
const typeOf = $derived.by(() => {
  const read = recordType, current = mode;
  return key => read(key, current);
});
const revealChat = $derived.by(() => {
  const current = revealer, resolve = resolveChatTargets;
  return target => { current.reveal(resolve(target)); };
});
const navigation = $derived.by(() => {
  const reveal = revealChat, isChat = chat, sources = objects, logTarget = logChatTarget;
  return { reveal, target: isChat ? key => sources.row(key)?.target : logTarget };
});
$effect(() => {
  const active = picking, button = pickButton, current = mode, pick = pickChat, toRow = pickRow, owner = revealer;
  if (!active || button == null) return;
  return untrack(() => {
    owner.dispose();
    const stopPicking = pick(button, (target) => {
      const key = toRow(target, current);
      if (key === undefined) { pickFailed = true; return false; }
      pickedRow = { key };
      picking = false;
      pickFailed = false;
      return true;
    }, () => { picking = false; pickFailed = false; });
    if (stopPicking === undefined) { picking = false; pickFailed = true; }
    return stopPicking;
  });
});
const notice = $derived(picking ? t(pickFailed ? 'picker.noMatch' : 'picker.instructions') : pickFailed ? t('picker.noChat') : undefined);
</script>
{#snippet selector()}<span class={css.modeControls}><select class={css.modeSelector} aria-label={t('view.presentation')} value={mode}
    onchange={(event) => {
      picking = false; pickFailed = false; pickedRow = undefined;
      mode = event.currentTarget.value === 'chat-node' ? 'chat-node' : 'session-log';
    }}><option value="session-log">{t('view.sessionLog')}</option><option value="chat-node">{t('view.chatNode')}</option></select><button bind:this={pickButton} type="button" class={css.pickButton}
    aria-pressed={picking} aria-label={t('picker.pick')} title={t(picking ? 'picker.cancel' : 'picker.pick')}
    onclick={() => { pickFailed = false; picking = !picking; }}><SessionInspectorViewSVGMarkup /></button></span>{/snippet}
{#key mode}<InspectorTable title={t(chat ? 'view.chatNode' : 'view.sessionLog')}
  modeSelector={selector} {pickedRow} {notice}
  useRows={chat ? useChatRows : useLogRows}
  useRecord={chat ? useChatRecord : useLogRecord} {useSession}
  {loadOlder} {typeOf} {t} flash={chat} {reducedMotion} showTime={!chat}
  {navigation} {Portal} objects={chat ? objects : undefined} />{/key}
