<script>
import css from "../../../../../../../ported/packages/client/ui-settings-account/src/client/AccountAvatar.module.css";
import IconUserOutlineMedium from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconUserOutlineMedium.svelte";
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
let { avatar, avatarFailed } = $props();
let eventHandler = $derived(((avatarFailed, avatar) => (() => { avatarFailed(avatar); }))(avatarFailed, avatar));
</script>

{#if avatar?.status === 'ready'}<img {...classAttributes(attributeValue("className", css.image))} src={attributeValue("src", avatar.url)} alt={""} referrerpolicy={"no-referrer"} onerror={eventHandler} />{:else}<IconUserOutlineMedium size={16}></IconUserOutlineMedium>{/if}
