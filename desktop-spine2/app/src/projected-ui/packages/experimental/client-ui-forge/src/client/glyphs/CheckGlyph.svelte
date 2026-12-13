<script>
import { default as clsx } from "clsx";
import css from "../../../../../../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css";
import IconCheckCircleFillRegular from "../../../../../../../ported/packages/client/ui-primitives/src/client/icons/components/IconCheckCircleFillRegular.svelte";
import { CHECK_TONE } from "./values.js";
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
let { state, size = 16 } = $props();
</script>

<span {...classAttributes(attributeValue("className", clsx(css.checkGlyph, CHECK_TONE[state])))} data-forge-check={attributeValue("data-forge-check", state)} aria-hidden={"true"}>{#if state === 'success'}<IconCheckCircleFillRegular size={size}></IconCheckCircleFillRegular>{:else}<svg width={attributeValue("width", size)} height={attributeValue("height", size)} viewBox={"0 0 16 16"} fill={"none"}><circle cx={"8"} cy={"8"} r={"7.25"} stroke={"currentColor"} stroke-width={1.3}></circle><path {...(state === 'failure' ? {"d":"M5.9 5.9L10.1 10.1M10.1 5.9L5.9 10.1","stroke":"currentColor","stroke-width":1.5,"stroke-linecap":"square"} : (state === 'pending' ? {"d":"M8 2.8A5.2 5.2 0 0 1 8 13.2Z","fill":"currentColor"} : {"d":"M5.5 8H10.5","stroke":"currentColor","stroke-width":1.5,"stroke-linecap":"round"}))}></path></svg>{/if}</span>
