<!-- Port of SessionReference (user-text/UserText.tsx): a confirmed Session label as the non-interactive Session chip. -->
<script>
  import ReferenceChip from '../../primitives/ReferenceChip.svelte';
  let {node, raw} = $props();
</script>
<ReferenceChip appearance="session" label={node.data.label} title={raw} />
