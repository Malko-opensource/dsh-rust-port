<script>
  import css from './ported/packages/client/ui-sidebar-right/src/client/tabs/guide/GuideBody.module.css';
  import CompassGlyph from './CompassGlyph.svelte';
  let {useTabInfo} = $props();
  const {tab} = $derived(useTabInfo());
</script>
<CompassGlyph className={css.titleIcon}></CompassGlyph>{tab.title}
