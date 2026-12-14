<!-- Port of ReasoningContent (packages/client/ui-chat/src/client/chat/ReasoningContent.tsx:14-17): the
     `conversation.chat.reasoning.content` Factory body. Compact Markdown with the caller's labels, or Chat's defaults
     from the Factory's locale seat. -->
<script>
  import MarkdownText from '../primitives/MarkdownText.svelte';
  import {markdownLabels} from '../client-modules/packages/client/ui-chat/src/client/markdown-labels.js';
  let {text, running, labels, t} = $props();
  const resolvedLabels = $derived(labels ?? markdownLabels(t));
</script>
<MarkdownText {text} streaming={running} labels={resolvedLabels} variant="compact" />
