<script>
// Port of SidechatChatView (views.tsx): fixed embedded Chat selection.
import ForwardSlot from '../../ForwardSlot.svelte';
let { renderSlot } = $props();
</script>
<ForwardSlot request={renderSlot('conversation.session', { view: 'chat' })} />
