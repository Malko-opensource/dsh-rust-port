<script>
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
let { size = 36, className } = $props();
const componentId_ = $props.id();
const uid = "dsh_plugin_art_" + componentId_.replace(/[^\w-]/g, "") + "";
</script>

<svg width={attributeValue("width", size)} height={attributeValue("height", size)} {...classAttributes(attributeValue("className", className))} viewBox={"0 0 36 36"} fill={"none"} xmlns={"http://www.w3.org/2000/svg"}><rect x={"14.9893"} y={"15.1877"} width={"12.2365"} height={"12.2365"} rx={"2"} fill={attributeValue("fill", `url(#${uid}a)`)} fill-opacity={"0.8"}></rect><rect x={"8.87109"} y={"9.0697"} width={"12.2365"} height={"12.2365"} rx={"2"} fill={attributeValue("fill", `url(#${uid}b)`)} fill-opacity={"0.8"}></rect><defs><linearGradient id={attributeValue("id", `${uid}a`)} x1={"21.1075"} y1={"15.1877"} x2={"21.1075"} y2={"27.4243"} gradientUnits={"userSpaceOnUse"}><stop stop-color={"#45E7A4"}></stop><stop offset={"1"} stop-color={"#05909D"}></stop></linearGradient><linearGradient id={attributeValue("id", `${uid}b`)} x1={"14.9894"} y1={"9.0697"} x2={"14.9894"} y2={"21.3063"} gradientUnits={"userSpaceOnUse"}><stop stop-color={"#69B9FF"}></stop><stop offset={"1"} stop-color={"#324DE2"}></stop></linearGradient></defs></svg>
