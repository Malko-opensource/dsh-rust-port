<script>
import ForwardSlot from "../../ForwardSlot.svelte";
let { renderSlot } = $props();

</script>
<ForwardSlot slot={renderSlot('settings.general.group.notifications.item', {})}/>
