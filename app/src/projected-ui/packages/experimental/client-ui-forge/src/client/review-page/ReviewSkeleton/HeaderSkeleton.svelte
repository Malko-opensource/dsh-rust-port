<script>
import css from "../../../../../../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css";
import Fill from "./Fill.svelte";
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

<div {...classAttributes(attributeValue("className", css.skeletonTitle))} aria-hidden={"true"}><Fill></Fill></div><div {...classAttributes(attributeValue("className", css.skeletonDetailMeta))} aria-hidden={"true"}><Fill></Fill></div><div {...classAttributes(attributeValue("className", css.tabs))} aria-hidden={"true"}>{#each [0, 1, 2] as tab ("" + tab)}<span {...classAttributes(attributeValue("className", css.skeletonTab))}><Fill></Fill></span>{/each}</div>
