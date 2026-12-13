<!-- The 'assistant-step' chat node (chat/register-node-renderers.ts:58-72). Owner props follow the Chat node contract
     (`node`, `useTurnData`, `useDisclosure`); AssistantNodeView is not ported, so the body is the transcript's block
     markup (`content`), called with this node's reasoning-body renderer, presentation selector and disclosure hook. -->
<script>
  let {content, renderSlot, usePresentation, useDisclosure} = $props();
</script>
{@render content({renderSlot, usePresentation, useDisclosure})}
