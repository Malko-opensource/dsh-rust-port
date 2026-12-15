<!-- Port of Row in client-ui-forge/src/client/review-page/ReviewSkeleton.tsx. -->
<script>
  import SkeletonFill from './SkeletonFill.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { width, timed = false } = $props();
</script>
<div class={css.skeletonRow}><SkeletonFill className={css.skeletonGlyph} /><SkeletonFill className={css.skeletonBar} width={`${width}%`} />{#if timed}<SkeletonFill className={css.skeletonTime} />{/if}</div>
