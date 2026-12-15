<script>
import css from "../../../../../../../../../ported/packages/client/ui-tool/src/client/tool/components/ExitCodeBadge.module.css";
import Tag from "../../../../../../../../../primitives/Tag.svelte";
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
let { label } = $props();
</script>

<Tag tone={"neutral"} className={css.badge}><span {...classAttributes(attributeValue("className", css.dot))} aria-hidden={attributeValue("aria-hidden", true)}></span>{scalarText(label)}</Tag>
