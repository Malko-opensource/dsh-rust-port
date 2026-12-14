<script>
import css from "../../../../../../../ported/packages/experimental/client-ui-forge/src/client/WorktreeProgress.module.css";
import IconBranchOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconBranchOutlineRegular.svelte";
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
<div {...classAttributes(attributeValue("className", css.header))}><IconBranchOutlineRegular size={14} className={css.warning}></IconBranchOutlineRegular><span {...classAttributes(attributeValue("className", css.title))}>{scalarText(value0)}</span><span {...classAttributes(attributeValue("className", css.branch))}>{scalarText(value1)}</span></div>{/each}
