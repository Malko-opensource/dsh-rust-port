<script>
import { default as clsx } from "clsx";
import loading from "../../../../../../../../ported/packages/experimental/client-ui-forge/src/client/ChangesLoading.module.css";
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
let { className, width } = $props();
</script>

<span {...classAttributes(attributeValue("className", clsx(loading.fill, className)))} style:width={width}></span>
