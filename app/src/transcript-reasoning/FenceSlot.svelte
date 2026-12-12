<!-- The Chat flow's Markdown fence seat (ui-chat chat/ChatView.tsx:116-122 renderCode): every fence dispatches by its
     language word through the 'conversation.chat.markdown.fence' hoc Slot, whose content is the plain code block, so a
     language without a layer renders as code without diff rows. `renderFence(fence, children)` is the Chat view
     entry's renderSlot for that Slot (ChatView.svelte); `labels` are the transcript's code-block labels. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import FenceCodeBlock from '../primitives/FenceCodeBlock.svelte';
  let {fence, renderFence, labels} = $props();
  const request = $derived(renderFence(fence, code));
</script>

{#snippet code()}<FenceCodeBlock lang={fence.lang} code={fence.code} streaming={fence.streaming} {labels} diff={false} />{/snippet}
<ForwardSlot {request} />
