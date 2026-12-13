<!-- Port of FileReference in packages/client/ui-reference/src/client/FileReference.tsx.
     File navigation feedback belongs to the individual inline reference that requested it. Renders the original
     spelling until the Host confirms the path exists; afterwards an inline chip and, after a navigation failure, its
     body-portaled dialog. -->
<script>
  import Button from '../primitives/Button.svelte';
  import Modal from '../primitives/Modal.svelte';
  import ReferenceChip from '../primitives/ReferenceChip.svelte';
  import UserTextRun from '../primitives/UserTextRun.svelte';

  /** JSON node, interaction policy, Session-authorized navigation and presence, and locale seat. */
  let {node, raw, interactive, openFile, resolveFilePath, sessionId, useContextMenu, usePathPresence, t} = $props();
  const {getTriggerProps} = $derived(useContextMenu());
  let failedPath = $state(null);
  const path = $derived(node.data.path);
  const label = $derived(node.data.label);
  const presence = $derived(usePathPresence(path));
  const close = () => { failedPath = null; };
  const open = () => {
    try {
      openFile(path);
    } catch {
      failedPath = path;
      return;
    }
    failedPath = null;
  };
</script>

{#snippet footer()}<Button variant="outline" onClick={close}>{t('fileOpen.close')}</Button><Button variant="primary" onClick={open}>{t('fileOpen.retry')}</Button>{/snippet}
{#if presence !== 'present'}<UserTextRun text={raw} />{:else}<ReferenceChip
  appearance="file"
  {label}
  title={raw}
  contextMenuProps={getTriggerProps(interactive ? () => ({kind: 'file', value: {sessionId, path: resolveFilePath(path)}}) : undefined)}
  {...interactive ? {onActivate: open} : {}} />{#if interactive && failedPath === path}<Modal
  open
  onClose={close}
  closeLabel={t('fileOpen.close')}
  title={t('fileOpen.title')}
  description={t('fileOpen.failed', {path})}
  {footer} />{/if}{/if}
