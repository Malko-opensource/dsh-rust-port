<!-- Port of ActionCard (packages/client/ui-action-cards/src/client/Card.tsx @ 841f76d): the frame around one card. The
     kind's registered body renders inside it with the frame's summary and fallback snippets, the fold and an action
     bound to the card; without a body the fallback offers only Not now. `useBodies` is the turnTail entry's injected
     hook over the registry (registry.js), `bind` binds a body's own locale namespace. -->
<script>
  import FallbackBody from './FallbackBody.svelte';
  import FoldedText from './FoldedText.svelte';
  import css from '../ported/packages/client/ui-action-cards/src/client/Card.module.css';
  let { proposal, decision, sessionId, act, bind, useBodies, t } = $props();
  const body = $derived(useBodies(bodies => bodies.get(proposal.action)));
  const cardId = $derived(proposal.cardId);
  const send = $derived.by(() => {
    const id = cardId, perform = act;
    return (verb, payload) => perform(id, verb, payload);
  });
  // The frame re-renders on a locale change and so does the body: the original binds the body's namespace on every
  // render, and its body re-renders with the new frame props. Here the body gets a translator whose identity follows the
  // frame's `t`, so its text updates even when `bind` returns one cached translator for the namespace.
  const content = $derived.by(() => {
    if (body === undefined) return undefined;
    void t;
    const bound = bind(body.locale);
    return body.render({ proposal, decision, sessionId, summary, fallback, Folded: FoldedText, act: send }, (...args) => bound(...args));
  });
</script>
{#snippet summary()}<strong class={css.title}>{proposal.title}</strong><FoldedText text={proposal.brief} expandLabel={t('expandBrief')}
  collapseLabel={t('collapseBrief')} />{/snippet}
{#snippet fallback()}<FallbackBody {summary} {decision} act={send} {t} />{/snippet}
<section class={css.card} aria-label={proposal.title} data-action-card={proposal.cardId} data-action={proposal.action}>{#if content === undefined}{@render
  fallback()}{:else}<content.component {...content.props} />{/if}</section>
