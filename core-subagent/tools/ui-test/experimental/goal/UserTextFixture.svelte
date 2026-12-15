<!-- Fixture `conversation.user.text` Factory for the ui-goal parity tests, mirroring the original component fixture
     (packages/client/ui-conversation/tests/user-text-component-fixture.client.tsx) over the original UserText
     (ui-conversation/src/client/user-text/UserText.tsx:19-45): the same rules evaluate the text and each node renders
     its business component directly — 'command' the ported GoalCommandReference, 'secret' the ported SecretText,
     'text' a plain run — with the raw-text run as the fallback. The product has no `conversation.user.text` Factory yet
     (ui-conversation apply.ts:166-187 is not ported); ui-conversation's own suite owns the real markup. -->
<script>
  import HoverCardGroup from '../../../../app/src/primitives/HoverCardGroup.svelte';
  import UserTextRun from '../../../../app/src/primitives/UserTextRun.svelte';
  import GoalCommandReference from '../../../../app/src/goal/GoalCommandReference.svelte';
  import SecretText from '../../../../app/src/secret-mask/SecretText.svelte';
  import css from '../../../../app/src/ported/packages/client/ui-conversation/src/client/user-text/UserText.module.css';
  let {text, facts, interactive = false, ellipsis = false, evaluate, t} = $props();
  const nodes = $derived(evaluate({text, facts}));
</script>
{#snippet content()}{#each nodes as node (`${node.id}:${node.start}`)}{@const raw = text.slice(node.start, node.end)}{#if node.id === 'command'}<GoalCommandReference
  {node} {raw} {interactive} />{:else if node.id === 'secret'}<SecretText {node} {raw} {interactive} {t} />{:else if node.id === 'text'}<UserTextRun
  text={node.data.display ?? node.data.text} />{:else}<UserTextRun text={raw} />{/if}{/each}{/snippet}
<HoverCardGroup as="span" className={ellipsis ? css.ellipsis : css.root} children={content} />
