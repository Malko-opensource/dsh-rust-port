<script module>
/** A side conversation never shows the Hero, so its Workspace picker is never offered; a pick resolves without adoption. */
export const ignoreWorkspacePick = () => Promise.resolve();
</script>
<script>
// Port of SidechatConversation (views.tsx): the shared Conversation content with Chat view, never the Hero.
import FactoryOutlet from '../../FactoryOutlet.svelte';
import SidechatChatView from './SidechatChatView.svelte';
let { useSession, renderFactorySlot } = $props();
const phase = $derived(useSession(session => session.openState === 'loading' ? 'settling' : 'active'));
</script>
<FactoryOutlet request={renderFactorySlot('conversation.content', { variant: 'embedded', phase, hero: false, onWorkspaceSelected: ignoreWorkspacePick }, { slots: { views: SidechatChatView } })} />
