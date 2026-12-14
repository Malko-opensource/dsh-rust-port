<!-- Port of StatusSkeleton in client-ui-forge/src/client/review-page/ReviewSkeleton.tsx. -->
<script module>
  /** Rows of each block of the status column, as the width of each row's text in percent; a headed block has a caption row. */
  const STATUS_BLOCKS = [
    { head: false, rows: [58] },
    { head: true, rows: [46, 62, 40] },
    { head: true, rows: [34, 30] },
    { head: false, rows: [28] },
  ];
</script>
<script>
  import clsx from 'clsx';
  import SkeletonFill from './SkeletonFill.svelte';
  import SkeletonRow from './SkeletonRow.svelte';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
</script>
<aside class={css.facts} aria-hidden="true" data-forge-review-skeleton="status">{#each STATUS_BLOCKS as block, index (index)}<div class={css.statusSection}>{#if block.head}<div class={css.statusHead}><SkeletonFill className={css.skeletonBar} width="36px" /><SkeletonFill className={css.skeletonSummary} /></div>{/if}<div class={clsx(css.statusList, !block.head && css.skeletonHeadless)}>{#each block.rows as width, row (row)}<SkeletonRow {width} />{/each}</div></div>{/each}</aside>
