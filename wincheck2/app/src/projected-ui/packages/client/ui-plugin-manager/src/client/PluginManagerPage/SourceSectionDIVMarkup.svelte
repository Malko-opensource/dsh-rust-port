<script>
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0, value1 } = $props();
</script>
{#each [[value0, value1]] as [value0, value1]}
<div><dt>{scalarText(value0)}</dt><dd>{scalarText(value1)}</dd></div>{/each}
