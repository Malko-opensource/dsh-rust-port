<script>
import HostOutlet from "../../../../../../../ForwardSlot.svelte";
let { renderSlot } = $props();
</script>

<HostOutlet request={renderSlot('conversation.session', { view: 'chat' })}/>
