<script>
import { ICON_REGULAR_STROKE as ICON_REGULAR_STROKE } from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/artwork.ts";
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
</script>

<svg width={"14"} height={"14"} viewBox={"-.5 -.5 17 17"} fill={"none"} xmlns={"http://www.w3.org/2000/svg"} aria-hidden={"true"} stroke-width={attributeValue("strokeWidth", ICON_REGULAR_STROKE)}><path vector-effect={"non-scaling-stroke"} d={"M5.5 1.5H3C2.17 1.5 1.5 2.17 1.5 3V13C1.5 13.83 2.17 14.5 3 14.5H5.5M5 8H14.5M10.5 4L14.5 8L10.5 12"} stroke={"currentColor"} stroke-linejoin={"round"}></path></svg>
