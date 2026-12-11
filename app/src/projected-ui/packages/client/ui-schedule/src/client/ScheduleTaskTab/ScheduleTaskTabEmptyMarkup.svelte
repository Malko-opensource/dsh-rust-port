<script>
import css from "../../../../../../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css";
import IconClockOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconClockOutlineRegular.svelte";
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

<div {...classAttributes(attributeValue("className", css.empty))} role={"status"}><IconClockOutlineRegular size={24} className={css.emptyGlyph}></IconClockOutlineRegular><h3>{scalarText(value0)}</h3></div>
