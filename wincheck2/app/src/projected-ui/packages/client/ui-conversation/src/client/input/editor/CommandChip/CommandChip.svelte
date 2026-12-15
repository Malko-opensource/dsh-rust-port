<script>
import { default as clsx } from "clsx";
import css from "../../../../../../../../../ported/packages/client/ui-conversation/src/client/input/editor/ReferenceChip.module.css";
import referenceCss from "../../../../../../../../../ported/packages/client/ui-conversation/src/client/input/editor/composer-editor.module.css";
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
let { token } = $props();
</script>

<span {...classAttributes(attributeValue("className", clsx(referenceCss.reference, css.chip)))}><span {...classAttributes(attributeValue("className", css.label))}>{scalarText(token)}</span></span>
