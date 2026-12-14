<script>
import css from "../../../../../../../../ported/packages/client/ui-subagent/src/client/sidebar-chat/SessionDropZone.module.css";
import IconPanelLeftOutlineRegular from "../../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconPanelLeftOutlineRegular.svelte";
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

<div {...classAttributes(attributeValue("className", css.card))}><IconPanelLeftOutlineRegular className={css.icon} aria-hidden={"true"}></IconPanelLeftOutlineRegular><span {...classAttributes(attributeValue("className", css.label))}>{scalarText(value0)}</span></div>
