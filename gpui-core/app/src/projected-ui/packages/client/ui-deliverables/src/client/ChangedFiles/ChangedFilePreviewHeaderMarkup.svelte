<script>
import diffCss from "../../../../../../../ported/packages/client/ui-deliverables/src/client/FileDiff.module.css";
import css from "../../../../../../../ported/packages/client/ui-deliverables/src/client/ChangedFiles.module.css";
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

<div {...classAttributes(attributeValue("className", diffCss.header))}><span {...classAttributes(attributeValue("className", css.previewPath))} data-changes-preview-path={attributeValue("data-changes-preview-path", true)}>{scalarText(value0)}</span></div>
