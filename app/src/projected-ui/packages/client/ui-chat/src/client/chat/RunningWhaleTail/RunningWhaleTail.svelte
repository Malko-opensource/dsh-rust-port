<script>
import css from "../../../../../../../../ported/packages/client/ui-chat/src/client/chat/ChatView.module.css";
import { REST_PATH } from "./values.js";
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

<span {...classAttributes(attributeValue("className", css.runningIcon))} aria-hidden={"true"}><span {...classAttributes(attributeValue("className", css.runningWhaleAnimated))}></span><svg {...classAttributes(attributeValue("className", css.runningWhaleStill))} width={"100%"} height={"100%"} viewBox={"0 0 16 16"} fill={"none"}><path d={attributeValue("d", REST_PATH)} stroke={"currentColor"} stroke-width={1}></path></svg></span>
