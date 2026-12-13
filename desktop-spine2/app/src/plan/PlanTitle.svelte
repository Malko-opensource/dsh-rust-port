<!-- Port of PlanTitle (packages/client/ui-plan/src/client/PlanPreview.tsx:43-54 @ 841f76d): the keyed
     `sidebar.right.pane.tab.title` renderer. A decorative file icon followed by the recovered heading, or the tab's
     initial localized label while the resource has none. -->
<script>
  import FileTypeIcon from '../primitives/FileTypeIcon.svelte';
  import {isReviewPreviewAddress} from '../client-modules/packages/client/ui-plan/src/client/review-preview.js';
  import css from '../ported/packages/client/ui-plan/src/client/PlanPreview.module.css';

  let {useTabInfo, useResource} = $props();
  const tab = $derived(useTabInfo());
  const resource = $derived(useResource(tab.tab.navigation.address));
  const params = $derived(tab.tab.navigation.params);
  const plan = $derived(isReviewPreviewAddress(tab.tab.navigation.address)
    ? (params !== undefined && 'planReview' in params ? params.planReview : undefined) : resource.value);
</script>

<FileTypeIcon kind="other" size={16} className={css.titleIcon} />{plan?.title ?? tab.tab.title}
