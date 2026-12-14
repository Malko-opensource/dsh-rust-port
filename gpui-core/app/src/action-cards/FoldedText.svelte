<!-- Port of FoldedText (packages/client/ui-action-cards/src/client/Card.tsx @ 841f76d): the frame's width-weighted
     text fold, which bodies reuse for their own long fields. Only omitted text offers expansion; the full text is never
     altered. -->
<script>
  import Button from '../primitives/Button.svelte';
  import { foldPreview } from './cards.js';
  import css from '../ported/packages/client/ui-action-cards/src/client/Card.module.css';
  let { text, expandLabel, collapseLabel } = $props();
  const id = $props.id();
  let expanded = $state(false);
  const preview = $derived(foldPreview(text));
</script>
<p {id} class={css.text}>{expanded || preview === undefined ? text : preview}</p>{#if preview !== undefined}<Button variant="ghost" size="sm"
  className={css.toggle} aria-expanded={expanded} aria-controls={id} onClick={() => { expanded = !expanded; }}>{expanded ? collapseLabel : expandLabel}</Button>{/if}
