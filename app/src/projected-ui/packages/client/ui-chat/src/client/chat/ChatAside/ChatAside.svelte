<script>
import css from "../../../../../../../../ported/packages/client/ui-chat/src/client/chat/ChatView.module.css";
import HostOutlet from "../../../../../../../../ForwardSlot.svelte";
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
let { renderSlot } = $props();
</script>

<div {...classAttributes(attributeValue("className", css.asideSlot))} data-chat-aside={""}><HostOutlet request={renderSlot('conversation.chat.aside', {})}/></div>
