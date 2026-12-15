<script>
import css from "../../../../../../../../ported/packages/client/ui-conversation/src/client/skeleton/InputBar.module.css";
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
</script>

<svg {...classAttributes(attributeValue("className", css.sendingSpinner))} viewBox={"0 0 16 16"} width={"16"} height={"16"} aria-hidden={attributeValue("aria-hidden", true)}><circle cx={"8"} cy={"8"} r={"6"} fill={"none"} stroke={"currentColor"} stroke-opacity={"0.35"} stroke-width={"2"}></circle><path d={"M8 2a6 6 0 0 1 6 6"} fill={"none"} stroke={"currentColor"} stroke-width={"2"} stroke-linecap={"round"}></path></svg>
