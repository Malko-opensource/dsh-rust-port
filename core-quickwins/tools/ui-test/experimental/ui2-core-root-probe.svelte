<!-- Test root owner for the ui2-core registration tests, standing in for the desktop main area (ui-conversation
     'main.conversation', apply.ts:289-345) and the transcript's Chat node calls (SessionTranscript renderChatNode):
     `content` renders the `conversation.content` Factory for the current Session; `chat` renders one assistant step
     (with its reasoning row) and one Turn tail through the keyed `conversation.chat.node` slot; `sidechat` renders the
     `sidechat.conversation` slot as SidechatTab does; `main` renders the 'conversation' `main` entry as MainPanel does. -->
<script>
  import ForwardSlot from '../../../app/src/ForwardSlot.svelte';
  import FactoryOutlet from '../../../app/src/FactoryOutlet.svelte';
  import ReasoningRow from '../../../app/src/transcript-reasoning/ReasoningRow.svelte';
  import {useDisclosure} from '../../../app/src/transcript-reasoning/disclosure.svelte.js';
  let {mode, renderSlot, renderFactorySlot, t, tail} = $props();
</script>
{#snippet content(node)}<ReasoningRow text={'**Plan** the change\nthen check it'} running={false} renderSlot={node?.renderSlot}
  usePresentation={node?.usePresentation} useDisclosure={node?.useDisclosure} textInteractionSource {t} />{/snippet}
{#if mode === 'content'}<FactoryOutlet request={renderFactorySlot('conversation.content', {variant:'main', phase:'active', hero:false,
  onWorkspaceSelected:async () => {}})} />{:else if mode === 'chat'}<div data-probe-step=""><ForwardSlot
  request={renderSlot('conversation.chat.node', {node:{kind:'assistant-step', key:'7', data:{blocks:[]}}, content, useDisclosure,
  useTurnData:() => undefined}, {entryKey:'assistant-step'})} /></div><div data-probe-tail=""><ForwardSlot
  request={renderSlot('conversation.chat.node', tail, {entryKey:'turn-tail'})} /></div>{:else if mode === 'sidechat'}<ForwardSlot
  request={renderSlot('sidechat.conversation', {})} />{:else if mode === 'main'}<ForwardSlot
  request={renderSlot('main', {}, {entryKey:'conversation'})} />{/if}
