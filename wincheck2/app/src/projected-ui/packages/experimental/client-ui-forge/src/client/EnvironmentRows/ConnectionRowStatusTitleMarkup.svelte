<script>
import css from "../../../../../../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css";
import IconWarningTriangleOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconWarningTriangleOutlineRegular.svelte";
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
<span data-row-part={"body"}><span data-row-part={"icon"} aria-hidden={"true"}><IconWarningTriangleOutlineRegular size={16}></IconWarningTriangleOutlineRegular></span><span data-row-part={"lines"}><span data-row-part={"content"}><span {...classAttributes(attributeValue("className", css.statusTitle))}>{scalarText(value0)}</span></span><span data-row-part={"detail"}>{scalarText(value1)}</span></span></span>{/each}
