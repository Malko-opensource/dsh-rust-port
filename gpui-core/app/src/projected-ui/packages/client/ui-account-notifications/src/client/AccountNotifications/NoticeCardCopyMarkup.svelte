<script>
import css from "../../../../../../../ported/packages/client/ui-account-notifications/src/client/AccountNotifications.module.css";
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
let { value0, value1 } = $props();
</script>
{#each [[value0, value1]] as [value0, value1]}
<div role={"status"} {...classAttributes(attributeValue("className", css.copy))}><div {...classAttributes(attributeValue("className", css.title))}><span {...classAttributes(attributeValue("className", css.icon))} aria-hidden={"true"}><svg width={"14"} height={"14"} viewBox={"0 0 14 14"} fill={"none"}><path d={"M3.6355 6.93969C3.6355 4.8398 5.33779 3.1375 7.43768 3.1375C9.53757 3.1375 11.23987 4.8398 11.23987 6.93968V11.363H3.6355V6.93969Z"} fill={"currentColor"} fill-opacity={"0.2"} stroke={"currentColor"} stroke-width={"0.875"}></path><path d={"M1.641 11.3645H12.36M5.053 13.3095H8.9479M7.4375 4.27422V2.70137912"} stroke={"currentColor"} stroke-width={"0.875"}></path></svg></span><span>{scalarText(value0)}</span></div><p>{scalarText(value1)}</p></div>{/each}
