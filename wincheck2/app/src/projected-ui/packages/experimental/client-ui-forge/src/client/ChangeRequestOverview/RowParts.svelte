<script>
import css from "../../../../../../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css";
import IconChevronRightOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconChevronRightOutlineRegular.svelte";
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
let { label, icon, value, tone, trailing, opens } = $props();
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<span {...classAttributes(attributeValue("className", css.rowIcon))}>{@render renderValue(icon)}</span><span {...classAttributes(attributeValue("className", css.rowValue))} data-tone={attributeValue("data-tone", tone)}>{#each [label !== undefined] as guardValue}{#if guardValue}<span {...classAttributes(attributeValue("className", css.visuallyHidden))}>{scalarText(label)}</span>{:else}{scalarText(guardValue)}{/if}{/each}<span {...classAttributes(attributeValue("className", css.ellipsis))}>{@render renderValue(value)}</span></span>{#each [trailing !== undefined] as guardValue_}{#if guardValue_}<span {...classAttributes(attributeValue("className", css.rowTrailing))}>{@render renderValue(trailing)}</span>{:else}{scalarText(guardValue_)}{/if}{/each}{#each [opens] as guardValue__}{#if guardValue__}<IconChevronRightOutlineRegular size={12} className={css.rowChevron}></IconChevronRightOutlineRegular>{:else}{scalarText(guardValue__)}{/if}{/each}
