<script>
import css from "../../../../../../../ported/packages/client/ui-workflow-run/src/client/WorkflowRunPanel.module.css";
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

<span {...classAttributes(attributeValue("className", css.memberLabelWrap))} data-member-label-wrap={attributeValue("data-member-label-wrap", true)}><span {...classAttributes(attributeValue("className", css.memberLabel))} data-member-label={attributeValue("data-member-label", true)}>{scalarText(value0)}</span></span>
