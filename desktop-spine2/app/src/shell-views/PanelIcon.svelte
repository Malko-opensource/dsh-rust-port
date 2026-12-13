<script>
import ForwardSlot from "../ForwardSlot.svelte";
let { id, size, active, renderSlot }=$props();


</script>

<ForwardSlot request={renderSlot('sidebar.panellist', { size, active }, {only: id})} />
