<script>
import {createAttachmentKey as newAttachmentKey} from "svelte/attachments";
const classAttachment = newAttachmentKey();
function keepEmptyClass(node){node.setAttribute("class", "");}
function classAttributes(value){return {class: value, [classAttachment]: value === "" ? keepEmptyClass : undefined};}
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { size = 14, className, strokeWidth } = $props();
</script>

<svg width={attributeValue("width", size)} height={attributeValue("height", size)} {...classAttributes(attributeValue("className", className))} viewBox={"0 0 16 16"} fill={"none"} xmlns={"http://www.w3.org/2000/svg"} aria-hidden={"true"} stroke-width={attributeValue("strokeWidth", strokeWidth)}><path vector-effect={"non-scaling-stroke"} d={"M4.67398 4.25061L1.36094 7.86484C1.29085 7.9413 1.29085 8.05866 1.36094 8.13513L4.67398 11.7494"} stroke={"currentColor"}></path><path vector-effect={"non-scaling-stroke"} d={"M11.3262 4.25061L14.6392 7.86484C14.7093 7.9413 14.7093 8.05866 14.6392 8.13513L11.3262 11.7494"} stroke={"currentColor"}></path><path vector-effect={"non-scaling-stroke"} d={"M9.56222 3.62573L6.43774 12.3743"} stroke={"currentColor"}></path></svg>
