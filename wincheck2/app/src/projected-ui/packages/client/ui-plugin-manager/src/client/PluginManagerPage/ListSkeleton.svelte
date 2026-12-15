<script>
import css from "../../../../../../../ported/packages/client/ui-plugin-manager/src/client/PluginManagerPage.module.css";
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
let { label } = $props();
</script>

<section {...classAttributes(attributeValue("className", css.group))} role={"status"} aria-label={attributeValue("aria-label", label)} data-plugin-loading={attributeValue("data-plugin-loading", true)}><div {...classAttributes(attributeValue("className", css.groupHead))} aria-hidden={"true"}><span {...classAttributes(attributeValue("className", `${css.groupTitle} ${css.skeletonText} ${css.skeletonHeading}`))}><span {...classAttributes(attributeValue("className", `${css.skeletonFill} ${css.skeletonBar}`))}></span></span></div><ul {...classAttributes(attributeValue("className", css.cards))} aria-hidden={"true"}>{#each [0, 1, 2, 3] as index ("" + index)}<li {...classAttributes(attributeValue("className", css.card))}><div {...classAttributes(attributeValue("className", css.cardHead))}><span {...classAttributes(attributeValue("className", `${css.cardIcon} ${css.skeletonFill} ${css.skeletonIcon}`))}></span><div {...classAttributes(attributeValue("className", css.cardMain))}><div {...classAttributes(attributeValue("className", css.titleRow))}><span {...classAttributes(attributeValue("className", `${css.cardTitle} ${css.skeletonText} ${css.skeletonTitle}`))}><span {...classAttributes(attributeValue("className", `${css.skeletonFill} ${css.skeletonBar}`))}></span></span></div><span {...classAttributes(attributeValue("className", `${css.cardDesc} ${css.skeletonText} ${css.skeletonDescription}`))}><span {...classAttributes(attributeValue("className", `${css.skeletonFill} ${css.skeletonBar}`))}></span></span></div><div {...classAttributes(attributeValue("className", `${css.cardEnd} ${css.skeletonActions}`))}></div></div></li>{/each}</ul></section>
