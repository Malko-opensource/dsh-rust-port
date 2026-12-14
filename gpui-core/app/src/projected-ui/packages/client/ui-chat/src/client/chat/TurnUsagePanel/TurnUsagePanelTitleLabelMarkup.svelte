<script>
import dialogCss from "../../../../../../../../ported/packages/client/ui-chat/src/client/chat/stat-dialog.module.css";
import IconDatabaseOutlineRegular from "../../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconDatabaseOutlineRegular.svelte";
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

<span {...classAttributes(attributeValue("className", dialogCss.titleLabel))}><IconDatabaseOutlineRegular></IconDatabaseOutlineRegular>{scalarText(value0)}</span>
