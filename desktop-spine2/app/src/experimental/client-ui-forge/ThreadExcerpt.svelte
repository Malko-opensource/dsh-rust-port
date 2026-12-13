<!-- Port of Excerpt in client-ui-forge/src/client/ReviewThreads.tsx: the end of a recorded diff hunk. -->
<script>
  import clsx from 'clsx';
  import { hunkExcerpt } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review-threads.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { hunk, side, lines } = $props();
  const excerpt = $derived(hunkExcerpt(hunk, side, lines));
</script>
<div class={css.excerpt}>{#if excerpt.header !== null}<div class={clsx(css.excerptLine, css.excerptHeader)}>{excerpt.header}</div>{/if}{#each excerpt.lines as line, index (index)}<div class={clsx(css.excerptLine, line.startsWith('+') && css.added, line.startsWith('-') && css.deleted)}>{line}</div>{/each}</div>
