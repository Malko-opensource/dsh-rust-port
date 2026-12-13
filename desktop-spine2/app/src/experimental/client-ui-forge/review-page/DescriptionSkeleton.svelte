<!-- Port of DescriptionSkeleton in client-ui-forge/src/client/review-page/ReviewSkeleton.tsx. -->
<script module>
  /** Widths of the description's lines in percent; zero is the gap between two paragraphs. */
  const DESCRIPTION_LINES = [96, 100, 88, 54, 0, 92, 70, 38];
</script>
<script>
  import SkeletonLines from './SkeletonLines.svelte';
</script>
<div aria-hidden="true" data-forge-review-skeleton="description"><SkeletonLines widths={DESCRIPTION_LINES} /></div>
