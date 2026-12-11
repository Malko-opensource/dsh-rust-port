<script>
import Glyph from "./Glyph.svelte";
let props = $props();
</script>

<Glyph {...props}><circle data-fill={""} cx={"10"} cy={"10"} r={"7"}></circle><circle cx={"10"} cy={"10"} r={"1.75"} fill={"currentColor"} stroke={"none"}></circle></Glyph>
