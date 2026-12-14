<script>
import css from "../../../../../../../ported/packages/client/ui-plugin-manager/src/client/PluginReference.module.css";
import Tag from "../../../../../../../primitives/Tag.svelte";
import PluginArtworkDefault from "../../../../ui-primitives/src/client/plugin-artwork/PluginArtworkDefault.svelte";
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
let { node, raw } = $props();
</script>

<span {...classAttributes(attributeValue("className", css.chip))} title={attributeValue("title", raw)}><Tag tone={"neutral"}><span {...classAttributes(attributeValue("className", css.content))}><PluginArtworkDefault size={14}></PluginArtworkDefault><span>{scalarText(node.data.label)}</span></span></Tag></span>
