<script>
import css from "../../../../../../../ported/packages/client/ui-primitives/src/client/MenuGroup.module.css";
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
let { label, children } = $props();
const componentId = $props.id();
const headingId = "" + componentId + "";
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<section role={"group"} aria-labelledby={attributeValue("aria-labelledby", headingId)} data-menu-group={""} {...classAttributes(attributeValue("className", css.group))}><span aria-hidden={"true"} data-menu-group-start={""} {...classAttributes(attributeValue("className", css.start))}></span><div id={attributeValue("id", headingId)} data-menu-group-heading={""} {...classAttributes(attributeValue("className", css.heading))}>{scalarText(label)}</div>{@render renderValue(children)}</section>
