<script>
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0 } = $props();
</script>

<div><dt>{scalarText(value0)}</dt><dd>{"—"}</dd></div>
