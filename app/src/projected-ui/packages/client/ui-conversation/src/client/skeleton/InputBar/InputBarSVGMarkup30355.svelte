<script>
function attributeValue(name,value){
  if(value == null || typeof value === "symbol" || typeof value === "function") return undefined;
  if(typeof value === "boolean" && !name.startsWith("aria-") && !name.startsWith("data-") && name!=="focusable" && name!=="draggable") return undefined;
  if(name==="src" && value==="") return undefined;
  return String(value);
}
</script>

<svg viewBox={"0 0 16 16"} width={"16"} height={"16"} aria-hidden={attributeValue("aria-hidden", true)}><rect x={"3"} y={"3"} width={"10"} height={"10"} rx={"3"} fill={"currentColor"}></rect></svg>
