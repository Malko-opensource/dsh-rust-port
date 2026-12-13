<!-- Port of PlanPreview (packages/client/ui-plan/src/client/PlanPreview.tsx:20-41 @ 841f76d): the keyed
     `sidebar.right.pane.tab` renderer. Read-only Markdown viewer for logged plans and temporary review documents: the
     submitted plan with its complete Markdown, or a localized loading/failure state. -->
<script>
  import MarkdownText from '../primitives/MarkdownText.svelte';
  import {isReviewPreviewAddress} from '../client-modules/packages/client/ui-plan/src/client/review-preview.js';
  import {planFailureLine} from '../client-modules/packages/client/ui-plan/src/client/failure-line.js';
  import css from '../ported/packages/client/ui-plan/src/client/PlanPreview.module.css';

  let {useTabInfo, useResource, t} = $props();
  const tab = $derived(useTabInfo());
  const resource = $derived(useResource(tab.tab.navigation.address));
  const temporary = $derived(isReviewPreviewAddress(tab.tab.navigation.address));
  const params = $derived(tab.tab.navigation.params);
  const plan = $derived(temporary ? (params !== undefined && 'planReview' in params ? params.planReview : undefined) : resource.value);
  const labels = $derived({
    code:{copyLabel:t('copy'), copiedLabel:t('copied'),
      toolbarLabels:{codeLabel:t('codeBlock.title'), wrapLabel:t('codeBlock.wrap'), unwrapLabel:t('codeBlock.unwrap')}},
    footnotes:t('markdown.footnotes'),
  });
</script>

{#if plan === undefined}<div class={css.message} role="status">{temporary ? t('preview.expired') : resource.status === 'none'
  ? t('preview.unavailable') : resource.status === 'failed' ? t('preview.failed') : t('preview.loading')}{#if !temporary
  && resource.failure !== undefined}<p>{planFailureLine(t, resource.failure)}</p>{/if}</div>{:else}<section class={css.preview}
  data-plan-preview={'callId' in plan ? plan.callId : tab.tab.navigation.address} aria-label={plan.title}><div class={css.document}><MarkdownText
  text={plan.markdown} {labels} /></div></section>{/if}
