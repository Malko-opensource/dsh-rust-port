<script>
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0 } = $props();
</script>

<p><strong>{scalarText(value0)}</strong></p>
