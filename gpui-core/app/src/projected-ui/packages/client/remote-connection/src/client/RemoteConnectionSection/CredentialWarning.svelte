<script>
import css from "../../../../../../../ported/packages/client/remote-connection/src/client/RemoteConnectionSection.module.css";
import IconWarningOutlineMedium from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconWarningOutlineMedium.svelte";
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
let { t, http, method } = $props();
</script>

<div {...classAttributes(attributeValue("className", css.caution))}><span {...classAttributes(attributeValue("className", css.cautionIcon))} aria-hidden={"true"}><IconWarningOutlineMedium></IconWarningOutlineMedium></span><div {...classAttributes(attributeValue("className", css.cautionBody))}><p {...classAttributes(attributeValue("className", css.cautionTitle))}>{t(method === 'qr' ? 'warningTitle' : 'linkWarningTitle')}</p><p {...classAttributes(attributeValue("className", css.warning))}>{t(method === 'qr' ? 'warning' : 'linkWarning')}</p>{#each [http] as guardValue}{#if guardValue}<p {...classAttributes(attributeValue("className", css.warning))}>{t('httpWarning')}</p>{:else}{scalarText(guardValue)}{/if}{/each}</div></div>
