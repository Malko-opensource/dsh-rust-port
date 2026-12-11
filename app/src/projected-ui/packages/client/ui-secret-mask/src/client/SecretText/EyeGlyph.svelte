<script>
import css from "../../../../../../../ported/packages/client/ui-secret-mask/src/client/SecretText.module.css";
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
let { path } = $props();
</script>

<svg {...classAttributes(attributeValue("className", css.icon))} viewBox={"0 0 16 16"} fill={"none"} stroke={"currentColor"} stroke-width={1.3} stroke-linecap={"round"} aria-hidden={"true"}><path d={attributeValue("d", path)}></path></svg>
