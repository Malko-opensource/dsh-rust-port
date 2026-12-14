<script>
import HostOutlet from "../../../../../../../../FactoryOutlet.svelte";
let { text, running, renderFactorySlot } = $props();
</script>

<HostOutlet request={renderFactorySlot('conversation.chat.reasoning.content', { text, running })}/>
