<!-- Port of UserText (packages/client/ui-conversation/src/client/user-text/UserText.tsx): the `conversation.user.text`
     Factory. Evaluates the original text through the registered user-text rules (uiConversation.userText) and renders
     each business node through the keyed `conversation.user.text.node` Slot, with the node's raw text as the fallback
     run. A failed parse keeps the whole original text and reports the rule error. -->
<script>
  import ForwardSlot from '../../ForwardSlot.svelte';
  import HoverCardGroup from '../../primitives/HoverCardGroup.svelte';
  import UserTextRun from '../../primitives/UserTextRun.svelte';
  import css from '../../ported/packages/client/ui-conversation/src/client/user-text/UserText.module.css';

  let {text, facts, interactive = false, ellipsis = false, useUserTextRevision, createUserTextEvaluator, reportTransformFailure,
    renderSlot} = $props();
  const revision = $derived(useUserTextRevision(value => value));
  const evaluate = $derived(createUserTextEvaluator());
  const result = $derived.by(() => {
    void revision;
    try { return {nodes:evaluate({text, facts})}; } catch (error) { return {error}; }
  });
  $effect(() => { if (result.nodes === undefined) reportTransformFailure(result.error); });
</script>

{#snippet run(value)}<UserTextRun text={value} />{/snippet}
<HoverCardGroup as="span" className={ellipsis ? css.ellipsis : css.root}>
  {#if result.nodes === undefined}<UserTextRun {text} />{:else}
    {#each result.nodes as node (`${node.id}:${node.start}`)}
      {@const raw = text.slice(node.start, node.end)}
      {#snippet fallback()}{@render run(node.id === 'text' ? node.data.display ?? raw : raw)}{/snippet}
      <ForwardSlot request={renderSlot('conversation.user.text.node', {node, raw, interactive}, {entryKey:node.id, fallback})} />
    {/each}
  {/if}
</HoverCardGroup>
