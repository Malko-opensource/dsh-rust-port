<script>
import css from "../../../../../../../ported/packages/client/ui-trajectory/src/client/TrajectoryTimeline.module.css";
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
let { t } = $props();
</script>

<div {...classAttributes(attributeValue("className", css.labels))} aria-hidden={"true"}><span>{t('column.input')}</span><span>{t('column.model')}</span><span>{t('column.tools')}</span></div>
