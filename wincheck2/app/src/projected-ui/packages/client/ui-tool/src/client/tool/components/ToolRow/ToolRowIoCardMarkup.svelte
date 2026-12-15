<script>
import css from "../../../../../../../../../ported/packages/client/ui-tool/src/client/tool/components/ToolRow.module.css";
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
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0, value1 } = $props();
</script>
{#each [[value0, value1]] as [value0, value1]}
<div {...classAttributes(attributeValue("className", css.ioCard))}><div {...classAttributes(attributeValue("className", css.ioSection))}><span {...classAttributes(attributeValue("className", css.ioLabel))}>{scalarText(value0)}</span><span {...classAttributes(attributeValue("className", css.ioText))} data-error={attributeValue("data-error", true)}>{scalarText(value1)}</span></div></div>{/each}
