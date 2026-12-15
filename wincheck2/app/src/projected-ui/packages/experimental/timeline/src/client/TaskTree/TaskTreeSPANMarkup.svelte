<script>
import IconChevronRightOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconChevronRightOutlineRegular.svelte";
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { value0 } = $props();
</script>

<span class={"timeline-caret"} data-expanded={attributeValue("data-expanded", value0)}><IconChevronRightOutlineRegular size={14}></IconChevronRightOutlineRegular></span>
