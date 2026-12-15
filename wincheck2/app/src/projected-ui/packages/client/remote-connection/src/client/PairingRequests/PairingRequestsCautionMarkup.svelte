<script>
import card from "../../../../../../../ported/packages/client/remote-connection/src/client/RemoteConnectionSection.module.css";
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
let { value0 } = $props();
</script>

<div {...classAttributes(attributeValue("className", card.caution))} role={"note"}><span {...classAttributes(attributeValue("className", card.cautionIcon))} aria-hidden={"true"}><IconWarningOutlineMedium></IconWarningOutlineMedium></span><p {...classAttributes(attributeValue("className", card.warning))}>{scalarText(value0)}</p></div>
