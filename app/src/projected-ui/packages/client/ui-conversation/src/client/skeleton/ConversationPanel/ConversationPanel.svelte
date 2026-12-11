<script>
import HostOutlet from "../../../../../../../../ForwardSlot.svelte";
let { renderSlot } = $props();
</script>

<HostOutlet request={renderSlot('main.conversation', {})}/>
