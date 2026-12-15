<!-- Test stand-in for the original UserText Factory component (packages/client/ui-conversation/src/client/user-text/
     UserText.tsx:17-45 @ 841f76d): evaluates the text through the registered rules and renders each node through the
     keyed `conversation.user.text.node` slot (entry key = node id) with the raw run as fallback. -->
<script>
  import ForwardSlot from '../../../../app/src/ForwardSlot.svelte';
  import HoverCardGroup from '../../../../app/src/primitives/HoverCardGroup.svelte';
  import UserTextRun from '../../../../app/src/primitives/UserTextRun.svelte';
  import css from '../../../../app/src/ported/packages/client/ui-conversation/src/client/user-text/UserText.module.css';
  let {text, facts, interactive = false, ellipsis = false, useUserTextRevision, createUserTextEvaluator, renderSlot} = $props();
  const revision = $derived(useUserTextRevision(value => value));
  const nodes = $derived.by(() => { revision; return createUserTextEvaluator()({text, facts}); });
</script>
{#snippet content()}{#each nodes as node (`${node.id}:${node.start}`)}{@const raw = text.slice(node.start, node.end)}{#snippet fallback()}<UserTextRun
  text={node.id === 'text' ? node.data.display ?? raw : raw} />{/snippet}<ForwardSlot request={renderSlot('conversation.user.text.node',
  {node, raw, interactive}, {entryKey:node.id})} {fallback} />{/each}{/snippet}
<HoverCardGroup as="span" className={ellipsis ? css.ellipsis : css.root} children={content} />
