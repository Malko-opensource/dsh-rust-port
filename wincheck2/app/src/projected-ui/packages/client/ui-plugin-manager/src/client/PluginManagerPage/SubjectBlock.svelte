<script>
import css from "../../../../../../../ported/packages/client/ui-plugin-manager/src/client/PluginManagerPage.module.css";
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
let { lines, t } = $props();
</script>

<div {...classAttributes(attributeValue("className", css.subject))} data-install-subject={attributeValue("data-install-subject", lines.spec)}><p {...classAttributes(attributeValue("className", css.subjectName))}>{scalarText(lines.title)}</p>{#if lines.description === undefined}{:else}<p {...classAttributes(attributeValue("className", css.subjectDesc))}>{scalarText(lines.description)}</p>{/if}{#if lines.version === undefined}{:else}<p {...classAttributes(attributeValue("className", css.subjectMeta))}>{t('installVersion', { version: lines.version })}</p>{/if}{#if lines.showSpec}<p {...classAttributes(attributeValue("className", css.subjectSpec))}>{scalarText(lines.spec)}</p>{:else}{/if}</div>
