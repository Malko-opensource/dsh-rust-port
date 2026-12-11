<script>
import css from "../../../../../../../ported/packages/client/ui-trajectory/src/client/TrajectoryToolbar.module.css";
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

<svg {...classAttributes(attributeValue("className", css.toggleIcon))} viewBox={"0 0 16 16"} fill={"none"} aria-hidden={"true"}><circle cx={"8"} cy={"8"} r={"5.25"}></circle><path d={"M8 4.75V8l2.25 1.5"}></path></svg>
