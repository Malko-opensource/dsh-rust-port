<!-- Port of ActivitySkeleton in client-ui-forge/src/client/review-page/ReviewSkeleton.tsx: two lines, a comment card, one more line. -->
<script>
  import SkeletonFill from './SkeletonFill.svelte';
  import SkeletonLines from './SkeletonLines.svelte';
  import SkeletonRow from './SkeletonRow.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
</script>
<div class={css.activityLines} aria-hidden="true" data-forge-review-skeleton="activity"><SkeletonRow width={34} timed /><SkeletonRow width={52} timed /><div class={css.activityComment}><div class={css.activityCommentHead}><SkeletonFill className={css.skeletonAvatar} /><SkeletonFill className={css.skeletonBar} width="96px" /></div><SkeletonLines widths={[94, 60]} /></div><SkeletonRow width={40} timed /></div>
