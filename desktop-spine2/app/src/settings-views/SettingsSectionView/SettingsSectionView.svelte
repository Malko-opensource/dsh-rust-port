<script>
import ForwardSlot from "../../ForwardSlot.svelte";
let { id, close, renderSlot } = $props();

</script>
<ForwardSlot slot={renderSlot('settings.section', { close }, { only: id })}/>
