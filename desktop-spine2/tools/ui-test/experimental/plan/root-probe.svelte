<!-- Root owner for the W3 registration tests (ui-plan, ui-goal, ui-secret-mask), standing in for the desktop main
     area: `content` renders the `conversation.content` Factory for the Session (composer, input dock, plan seat);
     `tail` renders one Turn tail through the keyed `conversation.chat.node` slot as SessionTranscript's renderChatNode
     does; `chatNode` renders one projected Chat Node (`useNode`) through the same keyed slot under its own kind;
     `userText` renders the `conversation.user.text` Factory for `text`, as the user message row does
     (ui-conversation UserMessage). -->
<script>
  import ForwardSlot from '../../../../app/src/ForwardSlot.svelte';
  import FactoryOutlet from '../../../../app/src/FactoryOutlet.svelte';
  let {mode, renderSlot, renderFactorySlot, tail: fixedTail, text, facts = {}, useNode, useTail} = $props();
  // `useTail` (a root hook) lets a test hand over the Turn tail once its Chat target exists, as the transcript only
  // renders a Turn tail from an assembled Chat snapshot.
  const tail = $derived(useTail ? useTail(value => value) : fixedTail);
  const node = $derived(mode === 'chatNode' ? useNode(value => value) : undefined);
</script>
{#if mode === 'content'}<FactoryOutlet request={renderFactorySlot('conversation.content', {variant:'main', phase:'active', hero:false,
  onWorkspaceSelected:async () => {}})} />{:else if mode === 'tail'}{#if tail}<div data-probe-tail=""><ForwardSlot
  request={renderSlot('conversation.chat.node', tail, {entryKey:'turn-tail'})} /></div>{/if}{:else if mode === 'chatNode'}{#if node}<div
  data-probe-node=""><ForwardSlot request={renderSlot('conversation.chat.node', {node}, {entryKey:node.kind})} /></div>{/if}{:else if
  mode === 'userText'}<div data-probe-user-text=""><FactoryOutlet request={renderFactorySlot('conversation.user.text',
  {text, facts, interactive:true})} /></div>{/if}
