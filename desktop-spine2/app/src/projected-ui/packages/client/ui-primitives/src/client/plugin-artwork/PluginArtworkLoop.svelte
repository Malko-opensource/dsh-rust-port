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
const componentId = $props.id();
const uid = "dsh_plugin_art_" + componentId.replace(/[^\w-]/g, "") + "";
</script>

<svg width={attributeValue("width", size)} height={attributeValue("height", size)} {...classAttributes(attributeValue("className", className))} viewBox={"0 0 36 36"} fill={"none"} xmlns={"http://www.w3.org/2000/svg"}><path d={"M18.0486 28.4901C12.0858 28.4901 7.25195 23.6562 7.25195 17.6934C13.2148 17.6934 18.0486 22.5272 18.0486 28.4901Z"} fill={"#A797FC"}></path><path d={"M18.0486 6.89667C12.0858 6.89667 7.25195 11.7305 7.25195 17.6934C13.2148 17.6934 18.0486 12.8595 18.0486 6.89667Z"} fill={attributeValue("fill", `url(#${uid}a)`)}></path><path d={"M18.0485 28.4901C24.0114 28.4901 28.8452 23.6562 28.8452 17.6934C22.8824 17.6934 18.0485 22.5272 18.0485 28.4901Z"} fill={"#4561EE"}></path><path d={"M18.0485 6.89667C24.0114 6.89667 28.8452 11.7305 28.8452 17.6934C22.8824 17.6934 18.0485 12.8595 18.0485 6.89667Z"} fill={"#658EFF"}></path><defs><linearGradient id={attributeValue("id", `${uid}a`)} x1={"16.7911"} y1={"16.1655"} x2={"8.98192"} y2={"8.74289"} gradientUnits={"userSpaceOnUse"}><stop stop-color={"#A23AE7"}></stop><stop offset={"1"} stop-color={"#E2E2E2"}></stop></linearGradient></defs></svg>
