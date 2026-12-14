<script>
import IconRightUpOutlineRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconRightUpOutlineRegular.svelte";
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
let { icon } = $props();
let failedSource = $state.raw(undefined);
function setFailedSource(nextState){ failedSource = typeof nextState === "function" ? nextState(failedSource) : nextState; }
let eventHandler = $derived(((icon) => (() => { setFailedSource(icon.src); }))(icon));
</script>

{#if icon.src && icon.src !== failedSource}<img src={attributeValue("src", icon.src)} width={14} height={14} alt={""} draggable={attributeValue("draggable", false)} onerror={eventHandler} />{:else}<IconRightUpOutlineRegular></IconRightUpOutlineRegular>{/if}
