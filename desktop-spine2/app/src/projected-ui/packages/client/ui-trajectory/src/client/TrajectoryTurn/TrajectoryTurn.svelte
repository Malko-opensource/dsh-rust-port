<script>
import css from "../../../../../../../ported/packages/client/ui-trajectory/src/client/TrajectoryTurn.module.css";
import TrajectoryTurnHeader from "../TrajectoryTurnHeader/TrajectoryTurnHeader.svelte";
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
let { turn, children, t } = $props();
</script>
{#snippet renderValue(node)}{#if typeof node === "function"}{@render node()}{:else if node != null && typeof node === "object" && Symbol.iterator in node}{#each Array.from(node) as part}{@render renderValue(part)}{/each}{:else if node != null && typeof node.then === "function"}{#await node then part}{@render renderValue(part)}{/await}{:else if typeof node === "number" || typeof node === "bigint" || typeof node === "string"}{node}{/if}{/snippet}
<section {...classAttributes(attributeValue("className", css.root))} data-turn={attributeValue("data-turn", turn)}><TrajectoryTurnHeader turn={turn} t={t}></TrajectoryTurnHeader><div {...classAttributes(attributeValue("className", css.body))}>{@render renderValue(children)}</div></section>
