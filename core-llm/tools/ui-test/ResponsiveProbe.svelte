<script>
  let { useMediaQuery, useMobile, query } = $props();
  const matched = $derived(useMediaQuery?.(query));
</script>
{#if matched !== undefined}<output data-mobile={String(useMobile())}>{matched ? 'match' : 'miss'}</output>{/if}
