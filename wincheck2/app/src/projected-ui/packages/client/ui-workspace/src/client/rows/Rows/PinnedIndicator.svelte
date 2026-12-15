<script>
import css from "../../../../../../../../ported/packages/client/ui-workspace/src/client/rows/Rows.module.css";
import IconPinFillRegular from "../../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconPinFillRegular.svelte";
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
let label = $derived(t('row.pinned'));
</script>

<span {...classAttributes(attributeValue("className", css.pinIndicator))} role={"img"} aria-label={attributeValue("aria-label", label)} title={attributeValue("title", label)}><IconPinFillRegular size={14}></IconPinFillRegular></span>
