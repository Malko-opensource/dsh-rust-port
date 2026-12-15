<script>
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { mark } = $props();
</script>

<svg width={16} height={16} viewBox={"0 0 16 16"} fill={"none"} stroke={"currentColor"} stroke-width={1} aria-hidden={"true"} data-forge-file-mark={attributeValue("data-forge-file-mark", mark)}>{#each [mark] as artworkKey}{#if artworkKey === "restore"}<g stroke-linecap={"round"} stroke-linejoin={"round"}><path vector-effect={"non-scaling-stroke"} d={"M5.5 2.5L2.5 5.5L5.5 8.5"}></path><path vector-effect={"non-scaling-stroke"} d={"M2.5 5.5H9.5A4 4 0 0 1 9.5 13.5H6"}></path></g>{:else if artworkKey === "unstage"}<path vector-effect={"non-scaling-stroke"} d={"M2 8H14"}></path>{:else if artworkKey === "unviewed"}<circle vector-effect={"non-scaling-stroke"} cx={"8"} cy={"8"} r={"6.5"}></circle>{/if}{/each}</svg>
