<script>
import css from "../../../../../../../ported/packages/client/ui-primitives/src/client/ImagePreview.module.css";
import IconLoadingOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconLoadingOutlineRegular.svelte";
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
let { src, alt, loadingLabel, failedLabel } = $props();
let state = $state.raw('loading');
function setState(nextState){ state = typeof nextState === "function" ? nextState(state) : nextState; }
let eventHandler = $derived((() => (() => { setState('ready'); }))());
let eventHandler_ = $derived((() => (() => { setState('failed'); }))());
</script>

<span {...classAttributes(attributeValue("className", css.frame))}>{#each [state !== 'failed'] as guardValue}{#if guardValue}<img src={attributeValue("src", src)} alt={attributeValue("alt", alt)} loading={"lazy"} decoding={"async"} referrerpolicy={"no-referrer"} {...classAttributes(attributeValue("className", css.image))} data-ready={attributeValue("data-ready", state === 'ready' || undefined)} onload={eventHandler} onerror={eventHandler_} />{:else}{scalarText(guardValue)}{/if}{/each}{#each [state !== 'ready'] as guardValue__}{#if guardValue__}<span {...classAttributes(attributeValue("className", css.status))} role={"status"}>{#each [state === 'loading'] as guardValue_}{#if guardValue_}<IconLoadingOutlineRegular size={16}></IconLoadingOutlineRegular>{:else}{scalarText(guardValue_)}{/if}{/each}<span>{scalarText(state === 'loading' ? loadingLabel : failedLabel)}</span></span>{:else}{scalarText(guardValue__)}{/if}{/each}</span>
