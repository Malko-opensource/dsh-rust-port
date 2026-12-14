<script>
import HostOutlet from "../../../../../../../ForwardSlot.svelte";
let { presentation, dismissOverlay, renderSlot } = $props();
</script>

<HostOutlet request={renderSlot('conversation.session.panel.environment.row', { presentation, dismissOverlay })}/>
