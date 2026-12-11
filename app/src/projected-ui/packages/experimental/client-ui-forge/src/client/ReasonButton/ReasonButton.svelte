<script>
import css from "../../../../../../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css";
import Tooltip from "../../../../../../../primitives/Tooltip.svelte";
import IconInfoOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconInfoOutlineRegular.svelte";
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
let { reason, label } = $props();
</script>

<Tooltip label={reason} side={"bottom"} align={"end"} delayMs={500} maxWidth={320} openOnClick={true} portal={true}>{#snippet children(attachAnchor, anchorEvents)}<button type={"button"} {...classAttributes(attributeValue("className", css.reason))} aria-label={attributeValue("aria-label", label)} data-forge-reason={""} use:attachAnchor {...anchorEvents({})}><IconInfoOutlineRegular size={16}></IconInfoOutlineRegular></button>{/snippet}</Tooltip>
