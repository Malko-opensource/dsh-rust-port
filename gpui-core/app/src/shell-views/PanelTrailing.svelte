<script>
import ForwardSlot from "../ForwardSlot.svelte";
let { id, wide, active, renderSlot }=$props();


</script>

<ForwardSlot request={renderSlot('sidebar.panellist.trailing', { wide, active }, {only: id})} />
