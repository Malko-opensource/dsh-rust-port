<!-- Port of Fold in client-ui-forge/src/client/review-page/ReviewStatus.tsx: lists everything a block holds, or folds it. -->
<script>
  import clsx from 'clsx';
  import { IconChevronDownOutlineRegular, IconChevronUpOutlineRegular } from '../../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { expanded, total, onToggle, t } = $props();
</script>
<button type="button" class={clsx(css.statusLine, css.statusLineButton, css.statusFold)} aria-expanded={expanded} onclick={onToggle}><span class={css.statusIcon} data-forge-review-fold={expanded ? 'less' : 'more'}>{#if expanded}<IconChevronUpOutlineRegular size={12} />{:else}<IconChevronDownOutlineRegular size={12} />{/if}</span>{expanded ? t('fold.less') : t('reviewPage.showAll', { count: total })}</button>
