<script>
import css from "../../../../../../../ported/packages/experimental/client-ui-forge/src/client/SessionList.module.css";
import IconBranchOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconBranchOutlineRegular.svelte";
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
let { value0 } = $props();
</script>

<span {...classAttributes(attributeValue("className", css.icon))} role={"img"} aria-label={attributeValue("aria-label", value0)} data-forge-row-worktree={""}><IconBranchOutlineRegular size={13}></IconBranchOutlineRegular></span>
