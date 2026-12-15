<script>
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { size = 14 } = $props();
</script>

<svg width={attributeValue("width", size)} height={attributeValue("height", size)} viewBox={"0 0 16 16"} fill={"none"} aria-hidden={"true"}><path d={"M3 4.2C3 3.5 3.5 3 4.2 3h7.6c.7 0 1.2.5 1.2 1.2v5.4c0 .7-.5 1.2-1.2 1.2H7.3L4.6 13v-2.2h-.4C3.5 10.8 3 10.3 3 9.6z"} stroke={"currentColor"} stroke-width={1.2} stroke-linejoin={"round"}></path></svg>
