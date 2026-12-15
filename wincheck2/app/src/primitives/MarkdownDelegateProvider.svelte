<!--
  MarkdownDelegateProvider: scopes the Markdown delegate (openExternalLink, openFile, fileImages, getTriggerProps,
  renderCode) that ported MarkdownText/CodeBlock read through getContext(markdownDelegate) as a getter, so handler
  changes reach rendered links. A nested provider replaces the enclosing delegate, as in React. children: snippet or text.

  renderCode is a snippet taking the fence info, {#snippet renderCode(fence)}…{/snippet} with fence
  {lang, code, streaming, meta}; React's renderer returned a node. The generated Markdown renderer calls
  delegate.renderCode(fence) and mounts what it returns, so the provider hands it a function that returns an
  element-tree node for FenceSnippet.svelte, which renders the snippet with that fence.
-->
<script module>
import { svelteControl, element } from '../markdown/elements.svelte.js';
import FenceSnippet from './FenceSnippet.svelte';
const fenceSnippet = svelteControl(FenceSnippet);
</script>
<script>
import { setContext } from 'svelte';
import { markdownDelegate } from '../markdown/delegate.js';
import Content from './Content.svelte';
let { children, openExternalLink, openFile, fileImages, getTriggerProps, renderCode } = $props();
const renderFence = $derived(renderCode === undefined ? undefined : fence => element(fenceSnippet, { snippet: renderCode, fence }));
// renderCode (element-tree form) is what the generated renderer reads; renderCodeSnippet is the snippet itself,
// which useMarkdownDelegate() returns as renderCode for {@render delegate.renderCode(fence)}.
const delegate = $derived({ openExternalLink, openFile, fileImages, getTriggerProps, renderCode: renderFence, renderCodeSnippet: renderCode });
setContext(markdownDelegate, () => delegate);
</script>
<Content node={children} />
