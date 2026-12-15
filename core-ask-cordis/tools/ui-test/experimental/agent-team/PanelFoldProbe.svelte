<!-- The Session panel's fold Factory as the original team-board spec renders it (team-board.client.spec.tsx:68-69). -->
<script>
  let { expanded, label, name, onToggle } = $props();
</script>
<button type="button" data-fold="" aria-expanded={expanded} aria-label={name} onclick={onToggle}>{label}</button>
