<!-- Port of HeaderSkeleton in client-ui-forge/src/client/review-page/ReviewSkeleton.tsx: title, meta line and tabs. -->
<script>
  import SkeletonFill from './SkeletonFill.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
</script>
<div class={css.skeletonTitle} aria-hidden="true"><SkeletonFill /></div><div class={css.skeletonDetailMeta} aria-hidden="true"><SkeletonFill /></div><div class={css.tabs} aria-hidden="true">{#each [0, 1, 2] as tab (tab)}<span class={css.skeletonTab}><SkeletonFill /></span>{/each}</div>
