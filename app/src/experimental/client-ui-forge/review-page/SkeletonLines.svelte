<!-- Port of Lines in client-ui-forge/src/client/review-page/ReviewSkeleton.tsx: zero is the gap between two paragraphs. -->
<script>
  import SkeletonFill from './SkeletonFill.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { widths } = $props();
</script>
<div class={css.skeletonLines}>{#each widths as width, index (index)}{#if width === 0}<i></i>{:else}<SkeletonFill width={`${width}%`} />{/if}{/each}</div>
