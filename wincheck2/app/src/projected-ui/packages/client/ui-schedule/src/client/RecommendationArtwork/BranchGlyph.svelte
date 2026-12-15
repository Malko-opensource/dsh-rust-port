<script>
import Glyph from "./Glyph.svelte";
let props = $props();
</script>

<Glyph {...props}><circle data-fill={""} cx={"6"} cy={"4.5"} r={"2"}></circle><circle data-fill={""} cx={"6"} cy={"15.5"} r={"2"}></circle><circle data-fill={""} cx={"14"} cy={"6.5"} r={"2"}></circle><path d={"M6 6.5V13.5"}></path><path d={"M14 8.5V9A4.5 4.5 0 0 1 9.5 13.5H6"}></path></Glyph>
