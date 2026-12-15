<script>
import css from "../../../../../../../ported/packages/client/ui-plugin-market/src/client/DiscoverSection.module.css";
import PluginArtworkDefault from "../../../../ui-primitives/src/client/plugin-artwork/PluginArtworkDefault.svelte";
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
let { src, size } = $props();
let failed = $state.raw(undefined);
function setFailed(nextState){ failed = typeof nextState === "function" ? nextState(failed) : nextState; }
let eventHandler = $derived(((src) => (() => { setFailed(src); }))(src));
</script>

{#if src === undefined || src === failed}<PluginArtworkDefault size={size}></PluginArtworkDefault>{:else}<img {...classAttributes(attributeValue("className", css.image))} src={attributeValue("src", src)} width={attributeValue("width", size)} height={attributeValue("height", size)} alt={""} loading={"lazy"} referrerpolicy={"no-referrer"} onerror={eventHandler} />{/if}
