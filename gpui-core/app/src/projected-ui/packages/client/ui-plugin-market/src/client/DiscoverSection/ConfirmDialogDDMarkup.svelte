<script>
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0 } = $props();
</script>

<dd><code>{scalarText(value0)}</code></dd>
