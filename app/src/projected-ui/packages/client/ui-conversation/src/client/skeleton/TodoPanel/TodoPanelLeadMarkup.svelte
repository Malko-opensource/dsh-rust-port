<script>
import css from "../../../../../../../../ported/packages/client/ui-conversation/src/client/skeleton/TodoPanel.module.css";
import IconChecklistOutlineRegular from "../../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconChecklistOutlineRegular.svelte";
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

<span {...classAttributes(attributeValue("className", css.lead))} aria-hidden={attributeValue("aria-hidden", true)}><IconChecklistOutlineRegular></IconChecklistOutlineRegular></span>
