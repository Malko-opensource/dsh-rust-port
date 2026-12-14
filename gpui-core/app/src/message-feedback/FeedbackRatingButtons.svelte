<!-- Port of FeedbackRatingButtons in packages/client/ui-message-feedback/src/client/MessageFeedbackActions.tsx: one
     message's rating buttons with any failure notice beside them. -->
<script>
  import {onDestroy} from 'svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import {
    IconDislikeFillRegular, IconDislikeOutlineRegular, IconLikeFillRegular, IconLikeOutlineRegular,
  } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-message-feedback/src/client/MessageFeedbackActions.module.css';

  let {messageId, ensure, current, retract, openDialog, useFeedback, t} = $props();
  const item = $derived(useFeedback(view => view.items.get(messageId)));
  const loadFailed = $derived(useFeedback(view => view.status === 'error'));
  const rating = $derived(item?.rating);
  let pending = $state(false);
  // A rating or load failure surfaces beside the rating buttons.
  let failure = $state(null);
  // The controls mount for every settled message in the transcript, so the
  // Session's feedback is read once on first hover/focus rather than on mount.
  let seeded = false;
  const seed = () => {
    if (seeded) return;
    seeded = true;
    void ensure();
  };

  let alive = true;
  onDestroy(() => { alive = false; });

  const errorCopy = result => result.error.code === 'version-conflict' ? t('error.conflict') : t('error.generic');

  // A recorded rating retracts on click; either unrecorded rating opens the
  // dialog and records only after submission. The decision waits for the
  // seeding read, so a click on a cold row still sees the stored judgment.
  const choose = (nextRating) => {
    pending = true;
    failure = null;
    void ensure().then((loaded) => {
      if (!alive) return;
      if (!loaded.ok || current(messageId)?.rating !== nextRating) {
        pending = false;
        openDialog(messageId, nextRating);
        return;
      }
      void retract(messageId, nextRating).then((result) => {
        if (!alive) return;
        pending = false;
        if (!result.ok) failure = errorCopy(result);
      });
    });
  };

  const onLike = () => { choose('positive'); };
  const onDislike = () => { choose('negative'); };

  const likeLabel = $derived(rating === 'positive' ? t('action.likeActive') : t('action.like'));
  const dislikeLabel = $derived(rating === 'negative' ? t('action.dislikeActive') : t('action.dislike'));
</script>
<Tooltip label={likeLabel} side="bottom">{#snippet children(attach, events)}<button use:attach
  {...events({onclick:onLike, onfocus:seed, onpointerenter:seed})} type="button" class={css.action} aria-label={likeLabel}
  aria-pressed={rating === 'positive'} data-active={rating === 'positive' ? 'true' : undefined}
  disabled={pending}>{#if rating === 'positive'}<IconLikeFillRegular />{:else}<IconLikeOutlineRegular />{/if}</button>{/snippet}</Tooltip><Tooltip
  label={dislikeLabel} side="bottom">{#snippet children(attach, events)}<button use:attach
  {...events({onclick:onDislike, onfocus:seed, onpointerenter:seed})} type="button" class={css.action} aria-label={dislikeLabel}
  aria-pressed={rating === 'negative'} data-active={rating === 'negative' ? 'true' : undefined}
  disabled={pending}>{#if rating === 'negative'}<IconDislikeFillRegular />{:else}<IconDislikeOutlineRegular />{/if}</button>{/snippet}</Tooltip>{#if failure === null && loadFailed}<span
  class={css.failure} role="status">{t('error.load')}</span>{/if}{#if failure !== null}<span class={css.failure} role="status">{failure}</span>{/if}
