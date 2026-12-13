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

<svg width={attributeValue("width", size)} height={attributeValue("height", size)} {...classAttributes(attributeValue("className", className))} viewBox={"0 0 16 16"} fill={"none"} xmlns={"http://www.w3.org/2000/svg"} aria-hidden={"true"} stroke-width={attributeValue("strokeWidth", strokeWidth)}><path vector-effect={"non-scaling-stroke"} d={"M7.99986 14.0887C11.3626 14.0887 14.0886 11.3627 14.0886 7.99998C14.0886 4.63727 11.3626 1.91125 7.99986 1.91125C4.63715 1.91125 1.91113 4.63727 1.91113 7.99998C1.91113 11.3627 4.63715 14.0887 7.99986 14.0887Z"} stroke={"currentColor"}></path><path vector-effect={"non-scaling-stroke"} d={"M2.34619 8H13.6538"} stroke={"currentColor"} stroke-linecap={"square"}></path><path vector-effect={"non-scaling-stroke"} d={"M7.99976 14.0889C9.23509 14.0889 10.1743 11.3629 10.1743 8.00006C10.1743 4.63739 9.23509 1.91138 7.99976 1.91138"} stroke={"currentColor"}></path><path vector-effect={"non-scaling-stroke"} d={"M7.99973 14.0889C6.76445 14.0889 5.8252 11.3629 5.8252 8.00006C5.8252 4.63739 6.76445 1.91138 7.99973 1.91138"} stroke={"currentColor"}></path></svg>
