<script>
  import css from './ported/packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody.module.css';
  import CompassGlyph from './CompassGlyph.svelte';
  let {children} = $props();
</script>
<div class={css.guide} data-sidebar-right-guide={true}><span class={css.hero} aria-hidden="true"><CompassGlyph size={56}></CompassGlyph></span>{@render children()}</div>
