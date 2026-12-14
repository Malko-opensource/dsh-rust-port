<script>
import css from "../../../../../../../ported/packages/experimental/client-ui-cot-translation/src/client/Translation.module.css";
import IconLoadingOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconLoadingOutlineRegular.svelte";
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { value0 } = $props();
</script>

<span role={"status"} aria-label={attributeValue("aria-label", value0)}><IconLoadingOutlineRegular size={14} className={css.spinner}></IconLoadingOutlineRegular></span>
