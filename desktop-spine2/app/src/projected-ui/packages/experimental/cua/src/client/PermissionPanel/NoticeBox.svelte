<script>
import css from "../../../../../../../ported/packages/experimental/cua/src/client/PermissionPanel.module.css";
import IconWarningOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconWarningOutlineRegular.svelte";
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
let { tone, role, title, body, action } = $props();
let danger = $derived(tone === 'danger');
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<div {...classAttributes(attributeValue("className", danger ? css.dangerNotice : css.caution))} role={attributeValue("role", role)}><div {...classAttributes(attributeValue("className", css.noticeMain))}><span {...classAttributes(attributeValue("className", danger ? css.dangerIcon : css.cautionIcon))} aria-hidden={"true"}><IconWarningOutlineRegular size={14}></IconWarningOutlineRegular></span><div {...classAttributes(attributeValue("className", css.cautionBody))}><p {...classAttributes(attributeValue("className", css.cautionTitle))}>{scalarText(title)}</p><p>{scalarText(body)}</p></div></div>{@render renderValue(action)}</div>
