<script>
import css from "../../../../../../../ported/packages/client/ui-open-in-app/src/client/OpenTargetButton.module.css";
import IconRightUpOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconRightUpOutlineRegular.svelte";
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
let { source, size = 14 } = $props();
let failed = $state.raw(false);
function setFailed(nextState){ failed = typeof nextState === "function" ? nextState(failed) : nextState; }
let eventHandler = $derived((() => (() => { setFailed(true); }))());
</script>

{#if source === null || failed}<IconRightUpOutlineRegular size={size}></IconRightUpOutlineRegular>{:else}<img src={attributeValue("src", source)} width={attributeValue("width", size)} height={attributeValue("height", size)} {...classAttributes(attributeValue("className", css.appIcon))} alt={""} draggable={attributeValue("draggable", false)} onerror={eventHandler} />{/if}
