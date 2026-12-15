<!-- Port of ReviewNavIcon in client-ui-forge/src/client/review-page/ReviewNav.tsx: the review page's sidebar glyph. -->
<script>
  import ChangeRequestGlyph from '../ChangeRequestGlyph.svelte';
  let { size } = $props();
</script>
<ChangeRequestGlyph tone="open" tinted={false} {size} />
