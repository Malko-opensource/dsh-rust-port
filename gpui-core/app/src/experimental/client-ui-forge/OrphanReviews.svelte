<!-- Port of OrphanReviews in client-ui-forge/src/client/ChangesTab.tsx: saved comments of a file the shown changes lack. -->
<script>
  import ReviewThread from './ReviewThread.svelte';
  import { fileReview } from './file-review.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  let { path, actions, t } = $props();
  const state = $derived(fileReview(actions, path));
</script>
<section class={css.reviewFile} data-forge-review-file={path}><h3>{path}</h3>{#each state.threads as thread (thread.key)}<ReviewThread {thread} {actions} locked={state.locked} outdated {t} />{/each}</section>
