<!-- Port of client-ui-read-aloud/src/client/ReadAloudAction.tsx: one message's read-aloud control, offered while
     synthesis is available and the current Peer may use it; it stays while this message is being read. -->
<script>
  import ReadControl from './ReadControl.svelte';
  let { sessionId, messageId, toggle, useReader, useReadAloudStatus, useAccess, t } = $props();
  const allowed = $derived(useAccess('readAloud/synthesize'));
  const ready = $derived(useReadAloudStatus(status => status.state === 'ready'));
  const phase = $derived(useReader(({ reading }) => reading?.sessionId === sessionId && reading.messageId === messageId ? reading.phase : undefined));
</script>
{#if !(!allowed || (!ready && phase === undefined))}<ReadControl {phase} idleLabel={t('read')} busyLabel={t('stop')} onToggle={() => { toggle(messageId); }} />{/if}
