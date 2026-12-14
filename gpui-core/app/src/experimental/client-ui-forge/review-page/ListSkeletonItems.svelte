<!-- Port of SkeletonItems in client-ui-forge/src/client/review-page/ReviewList.tsx: rows drawn while a list is read. -->
<script module>
  /** Bar widths of the skeleton rows: the title's first line, its second line or 0, and the meta line. */
  export const SKELETON_ROWS = [
    { title: 94, wrapped: 46, meta: 38 },
    { title: 82, wrapped: 0, meta: 45 },
    { title: 97, wrapped: 63, meta: 33 },
    { title: 71, wrapped: 0, meta: 41 },
    { title: 90, wrapped: 35, meta: 48 },
    { title: 86, wrapped: 57, meta: 36 },
  ];
</script>
<script>
  import clsx from 'clsx';
  import loading from '../../../ported/packages/experimental/client-ui-forge/src/client/ChangesLoading.module.css';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { view, count } = $props();
</script>
<div aria-hidden="true" data-forge-review-skeleton={view}>{#each SKELETON_ROWS.slice(0, count) as row, index (index)}{#if view === 'compact'}<div class={css.skeletonCompact}><span class={clsx(loading.fill, css.skeletonGlyph)}></span><span class={css.skeletonText}><span class={clsx(loading.fill, css.skeletonBar)} style:width={`${row.title}%`}></span></span><span class={clsx(loading.fill, css.skeletonTime)}></span></div>{:else}<div class={css.skeletonItem}><span class={clsx(loading.fill, css.skeletonGlyph)}></span><span class={css.skeletonText}><span class={clsx(loading.fill, css.skeletonBar)} style:width={`${row.title}%`}></span>{#if row.wrapped > 0}<span class={clsx(loading.fill, css.skeletonBar)} style:width={`${row.wrapped}%`}></span>{/if}<span class={clsx(loading.fill, css.skeletonBar, css.skeletonMeta)} style:width={`${row.meta}%`}></span></span></div>{/if}{/each}</div>
