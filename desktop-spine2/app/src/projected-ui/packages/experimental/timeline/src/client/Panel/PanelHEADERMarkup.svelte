<script>
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0, value1 } = $props();
</script>
{#each [[value0, value1]] as [value0, value1]}
<header class={"timeline-panel-header"}><span><strong>{scalarText(value0)}</strong><small>{scalarText(value1)}</small></span></header>{/each}
