<!-- Port of PlainUserText (user-text/UserText.tsx): an unmatched substring without business interpretation. -->
<script>
  import UserTextRun from '../../primitives/UserTextRun.svelte';
  let {node} = $props();
</script>
<UserTextRun text={node.data.display ?? node.data.text} />
