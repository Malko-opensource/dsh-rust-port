<!-- Port of sentence in client-ui-forge/src/client/review-page/ReviewActivity.tsx: the actor's name set apart. -->
<script>
  import { ACTOR } from './review-activity-ui.js';
  import css from '../../../ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css';
  let { text, actor, t } = $props();
  const parts = $derived(text.split(ACTOR));
</script>
{parts[0]}<b class={css.activityActor}>{actor?.login ?? t('thread.deletedAuthor')}</b><span class={css.activityRest}>{parts.slice(1).join('')}</span>
