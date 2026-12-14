<script>
import Tooltip from "../../../../../../../primitives/Tooltip.svelte";
import IconQuestionOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconQuestionOutlineRegular.svelte";
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { text } = $props();
</script>

<Tooltip label={text} side={"top"} maxWidth={280} portal={true} openOnClick={true}>{#snippet children(attachAnchor, anchorEvents)}<button type={"button"} class={"timeline-option-help"} aria-label={attributeValue("aria-label", text)} use:attachAnchor {...anchorEvents({})}><IconQuestionOutlineRegular size={14}></IconQuestionOutlineRegular></button>{/snippet}</Tooltip>
