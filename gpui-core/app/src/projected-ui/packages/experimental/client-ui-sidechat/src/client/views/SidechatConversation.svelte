<script>
import SidechatChatView from "./SidechatChatView.svelte";
import HostOutlet_ from "../../../../../../../FactoryOutlet.svelte";
import { ignoreWorkspacePick } from "./values.js";
let { useSession, renderFactorySlot } = $props();
let selectionFrame = $derived.by(() => {
  if (!$effect.tracking()) throw Error("Missing getServerSnapshot, which is required for server-rendered content. Will revert to client rendering.");
  const phase = useSession(session => session.openState === 'loading' ? 'settling' : 'active');
  return {phase};
});
let {phase} = $derived(selectionFrame);
</script>

{#each [selectionFrame] as currentFrame}<HostOutlet_ request={renderFactorySlot('conversation.content', { variant: 'embedded', phase, hero: false, onWorkspaceSelected: ignoreWorkspacePick }, {
        slots: { views: SidechatChatView },
    })}/>{/each}
