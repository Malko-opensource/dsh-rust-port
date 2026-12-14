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
let { size = 16, className, strokeWidth } = $props();
</script>

<svg width={attributeValue("width", size)} height={attributeValue("height", size)} {...classAttributes(attributeValue("className", className))} viewBox={"0 0 16 16"} fill={"none"} xmlns={"http://www.w3.org/2000/svg"} aria-hidden={"true"} stroke-width={attributeValue("strokeWidth", strokeWidth)}><path vector-effect={"non-scaling-stroke"} d={"M14 6.68994V4L9.40444 2.14859C8.49914 1.80919 7.50155 1.80917 6.59624 2.14853L2 4V7.11961C2 11.6089 5.44423 13.5975 8.00035 14.5779C8.404 14.4231 8.8303 14.2432 9.264 14.035"} stroke={"currentColor"} stroke-linejoin={"round"}></path><path vector-effect={"non-scaling-stroke"} d={"M5.5 6.5H10.5M5.5 10H8.5"} stroke={"currentColor"}></path><path vector-effect={"non-scaling-stroke"} d={"M10.37865 13.47795L14.23015 8.23882M12.5 13H15.5"} stroke={"currentColor"}></path></svg>
