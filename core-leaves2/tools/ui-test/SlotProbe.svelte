<script>
  let { label, matched, children } = $props();
</script>
<b data-entry={label}>{matched ?? label}{@render children?.()}</b>
