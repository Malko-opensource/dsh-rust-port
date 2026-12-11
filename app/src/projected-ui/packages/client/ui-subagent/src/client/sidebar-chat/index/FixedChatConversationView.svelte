<script>
import HostOutlet from "../../../../../../../../ForwardSlot.svelte";
let props = $props();
</script>

<HostOutlet request={props.renderSlot('conversation.session', { view: 'chat' })}/>
