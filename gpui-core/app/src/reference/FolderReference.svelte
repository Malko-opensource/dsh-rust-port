<!-- Port of FolderReference in packages/client/ui-reference/src/client/FileReference.tsx: a directory renders as a label
     once the Host confirms its path exists, even when the containing text permits file navigation; the original
     spelling until then. -->
<script>
  import ReferenceChip from '../primitives/ReferenceChip.svelte';
  import UserTextRun from '../primitives/UserTextRun.svelte';

  /** Directory data, the original reference spelling, and Session-scoped presence. */
  let {node, raw, usePathPresence} = $props();
  const present = $derived(usePathPresence(node.data.path) === 'present');
</script>

{#if present}<ReferenceChip appearance="folder" label={node.data.label} title={raw} />{:else}<UserTextRun text={raw} />{/if}
