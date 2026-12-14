<script>
import { PANEL_FRAME, ZONE_FILL } from "./values.js";
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { zone } = $props();
</script>

<svg width={"16"} height={"16"} viewBox={"-1 -1 18 18"} fill={"none"} aria-hidden={"true"}><path fill-rule={"evenodd"} clip-rule={"evenodd"} d={attributeValue("d", PANEL_FRAME)} fill={"currentColor"}></path><path d={attributeValue("d", ZONE_FILL[zone])} fill={"currentColor"}></path></svg>
