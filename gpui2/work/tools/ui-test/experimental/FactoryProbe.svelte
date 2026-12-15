<!-- A factory entry for parity tests: shows the factory name and the occurrence's data props (functions of the kit left out). -->
<script>
  let { probeFactory, ...props } = $props();
  const data = $derived(JSON.stringify(Object.fromEntries(Object.entries(props).filter(([, value]) => typeof value !== 'function').sort(([a], [b]) => a < b ? -1 : 1))));
</script>
<i data-factory={probeFactory} data-props={data}></i>
