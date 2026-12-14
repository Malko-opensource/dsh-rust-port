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
let { size = 36, className } = $props();
</script>

<svg width={attributeValue("width", size)} height={attributeValue("height", size)} {...classAttributes(attributeValue("className", className))} viewBox={"0 0 36 36"} fill={"none"} xmlns={"http://www.w3.org/2000/svg"}><path d={"M10 11L16.606 17.606C16.6841 17.6841 16.6841 17.8107 16.606 17.8888L10 24.4948"} stroke={"#679EFE"} stroke-width={"3.5"}></path><path d={"M20.1211 24.4946H26.8685"} stroke={"#679EFE"} stroke-width={"3.5"}></path></svg>
