<!-- Port of client-ui-forge/src/client/ActionToast.tsx: app-wide notice for forge panel actions. -->
<script module>
  /** Full-opacity hold of a notice that offers to undo its action. */
  const UNDO_HOLD_MS = 6000;
</script>
<script>
  import Toast from '../../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  let { useNotice, dismiss, t } = $props();
  const notice = $derived(useNotice(current => current));
  const extra = $derived.by(() => {
    if (notice === null) return {};
    const { undo } = notice;
    return {
      ...(notice.tone === 'success' ? { tone: 'success' } : { icon: warning }),
      ...(undo === undefined ? {} : { holdMs: UNDO_HOLD_MS, actions: [{ label: t('toast.undo'), onClick: () => { dismiss(); undo(); } }] }),
    };
  });
</script>
{#snippet warning()}<IconWarningOutlineRegular />{/snippet}
{#if notice !== null}{#key 'forge-panel-' + String(notice.seq)}<Toast text={t(notice.key, notice.params)} {...extra} onDone={dismiss} />{/key}{/if}
