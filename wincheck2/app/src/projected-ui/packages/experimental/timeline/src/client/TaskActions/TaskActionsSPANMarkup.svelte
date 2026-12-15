<script>
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0, value1, value2 } = $props();
</script>
{#each [[value0, value1, value2]] as [value0, value1, value2]}
<span class={"timeline-priority-option"}><span class={"timeline-priority-badge"} data-priority={attributeValue("data-priority", value0)}>{scalarText(value1)}</span>{scalarText(value2)}</span>{/each}
