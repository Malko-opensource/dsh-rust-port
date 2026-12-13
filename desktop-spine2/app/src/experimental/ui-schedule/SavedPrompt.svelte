<!-- Port of SavedPrompt from packages/client/ui-schedule/src/client/DeliveryHistory.tsx: one saved prompt clamped to two
     lines; the toggle appears only while the clamp hides text. Width changes re-measure a collapsed prompt; an expanded
     prompt keeps its toggle until collapsed. -->
<script>
  import { untrack } from 'svelte';
  import { IconChevronDownOutlineRegular, IconChevronUpOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { prompt, t } = $props();
  let paragraph = $state(null);
  const id = $props.id();
  let expanded = $state(false);
  let clamped = $state(false);
  $effect(() => {
    void prompt;
    if (expanded || paragraph === null) return;
    const node = paragraph;
    return untrack(() => {
      const measure = () => { clamped = node.scrollHeight > node.clientHeight; };
      measure();
      const observer = new ResizeObserver(measure);
      observer.observe(node);
      return () => { observer.disconnect(); };
    });
  });
</script>
<p bind:this={paragraph} {id} class={css.savedPrompt} data-expanded={expanded || undefined}>{prompt}</p>{#if clamped}<button type="button" class={css.savedPromptToggle} aria-expanded={expanded} aria-controls={id} onclick={() => { expanded = !expanded; }}>{t(expanded ? 'delivery.collapse' : 'delivery.expand')}{#if expanded}<IconChevronUpOutlineRegular size={14} />{:else}<IconChevronDownOutlineRegular size={14} />{/if}</button>{/if}
