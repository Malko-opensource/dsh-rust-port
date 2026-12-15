<script>
import css from "../../../../../../../ported/packages/client/ui-trajectory/src/client/TrajectoryTable.module.css";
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

<svg {...classAttributes(attributeValue("className", css.assistantToolCallIcon))} width={"12"} height={"12"} viewBox={"0 0 24 24"} fill={"none"} aria-hidden={"true"}><path d={"M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94z"} stroke={"currentColor"} stroke-width={"1.8"} stroke-linecap={"round"} stroke-linejoin={"round"}></path></svg>
