<!-- Root owner of the ui-tool registration test, standing in for the Chat view's node calls (SessionTranscript
     renderChatNode): renders each given `tool-call` Chat node through the keyed `conversation.chat.node` slot with the
     Chat node owner props (ChatNodeSeat.tsx: node, cwd, openFile, inspectCall, loadImage, useDisclosure, useTurnData). -->
<script>
  import ForwardSlot from '../../../../app/src/ForwardSlot.svelte';
  import {useDisclosure} from '../../../../app/src/transcript-reasoning/disclosure.svelte.js';
  let {renderSlot, nodes, owner} = $props();
</script>
{#each nodes as node (node.key)}<div data-probe-node={node.key}><ForwardSlot request={renderSlot('conversation.chat.node',
  {...owner, node, useDisclosure, useTurnData:() => undefined}, {entryKey:'tool-call'})} /></div>{/each}
