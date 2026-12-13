<!-- A slot entry for the ui2-core parity tests: its label and the named owner props it received (JSON). An entry
     given `onActiveChange` (the composer activity seat) also renders a button that reports itself active. -->
<script>
  let props = $props();
  const data = $derived(JSON.stringify(Object.fromEntries((props.keys ?? []).filter(key => props[key] !== undefined)
    .map(key => [key, props[key]]))));
</script>
<b data-entry={props.label} data-owner={data}>{props.label}</b>{#if props.onActiveChange}<button type="button" data-activate=""
  onclick={() => props.onActiveChange(true)}>{props.label}</button>{/if}
