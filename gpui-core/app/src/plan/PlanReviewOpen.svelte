<!-- Port of PlanReviewOpen (packages/client/ui-plan/src/client/PlanCard.tsx:65-83 @ 841f76d): the
     `conversation.plan-review.actions` entry. Opens each pending plan automatically and retains a manual opener without
     answering it. The automatic open waits for a Session on screen: `sidebarRight.mounted` names the Session before the
     commit that brings its Conversation back renders, so a review that arrived while the Conversation was off screen
     opens from the effect of the update that mounts it. -->
<script>
  import {IconChevronRightOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-plan/src/client/PlanPreview.module.css';

  let {review, requestKey, openReview, useSidebarMounted, t, useStore, actions} = $props();
  const identity = $derived(review.callId === undefined ? `review:${requestKey}` : `call:${review.callId}`);
  const opened = $derived(useStore(state => state.opened[identity] === true));
  const mounted = $derived(useSidebarMounted(session => session !== undefined));
  // useEffect([identity, opened, mounted, openReview, review, requestKey, actions]) (PlanCard.tsx:76-80).
  $effect(() => {
    if (opened || !mounted) return;
    openReview(review, requestKey);
    actions.markOpened(identity);
  });
</script>

<button type="button" class={css.reviewLink} title={t('preview.open')} aria-label={t('preview.open')}
  onclick={() => { openReview(review, requestKey); }}>{t('preview.full')}<IconChevronRightOutlineRegular size={14} /></button>
