<script>
import css from "../../../../../../../ported/packages/client/ui-plugin-market/src/client/DiscoverSection.module.css";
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

<ul {...classAttributes(attributeValue("className", css.cards))} role={"status"} aria-label={attributeValue("aria-label", label)} aria-busy={"true"}>{#each [0, 1, 2, 3] as index ("" + index)}<li {...classAttributes(attributeValue("className", css.card))} aria-hidden={"true"}><span {...classAttributes(attributeValue("className", `${css.icon} ${css.skeletonFill}`))}></span><div {...classAttributes(attributeValue("className", css.main))}><span {...classAttributes(attributeValue("className", `${css.skeletonBar} ${css.skeletonTitle} ${css.skeletonFill}`))}></span><span {...classAttributes(attributeValue("className", `${css.skeletonBar} ${css.skeletonDescription} ${css.skeletonFill}`))}></span></div></li>{/each}</ul>
