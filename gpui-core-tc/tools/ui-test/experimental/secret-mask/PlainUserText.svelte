<!-- Test stand-in for PlainUserText (packages/client/ui-conversation/src/client/user-text/UserText.tsx:53-55). -->
<script>
  import UserTextRun from '../../../../app/src/primitives/UserTextRun.svelte';
  let {node} = $props();
</script>
<UserTextRun text={node.data.display ?? node.data.text} />
