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
function scalarText(value){return value == null || typeof value === "boolean" ? "" : value;}
let { value0, value1 } = $props();
</script>
{#each [[value0, value1]] as [value0, value1]}
<header {...classAttributes(attributeValue("className", css.schemaIntro))}><h3 {...classAttributes(attributeValue("className", css.schemaName))}>{scalarText(value0)}</h3><p {...classAttributes(attributeValue("className", css.schemaDescription))}>{scalarText(value1)}</p></header>{/each}
