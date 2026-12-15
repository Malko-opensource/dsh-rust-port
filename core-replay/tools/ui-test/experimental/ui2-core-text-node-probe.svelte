<!-- A `conversation.user.text.node` occupant for the transcript user-text test: marks the node it renders. -->
<script>
  let {node, raw, interactive} = $props();
</script>
<mark data-text-probe={node.id} data-interactive={String(interactive)}>{raw}</mark>
