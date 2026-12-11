<script>
  let { className, expanded, hidden, labels, onToggle } = $props();
</script>

<button type="button" class={className} aria-expanded={expanded} aria-label={expanded ? labels.collapseAria : labels.expandAria(hidden)} onclick={() => onToggle()}>{expanded ? labels.collapse : labels.expand(hidden)}</button>
