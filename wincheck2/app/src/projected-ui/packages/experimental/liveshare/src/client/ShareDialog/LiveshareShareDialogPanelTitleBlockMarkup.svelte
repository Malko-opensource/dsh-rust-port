<script>
import css from "../../../../../../../ported/packages/experimental/liveshare/src/client/ShareDialog.module.css";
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
let { value0, value1, value2 } = $props();
</script>
{#each [[value0, value1, value2]] as [value0, value1, value2]}
<div {...classAttributes(attributeValue("className", css.panelTitleBlock))}><h2 {...classAttributes(attributeValue("className", css.panelTitle))}>{scalarText(value0)}</h2><span {...classAttributes(attributeValue("className", css.sessionTitle))} title={attributeValue("title", value1)}>{scalarText(value2)}</span></div>{/each}
