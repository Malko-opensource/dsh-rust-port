<!-- Port of Resolution in client-ui-forge/src/client/ReviewThreads.tsx: resolve or unresolve a thread. -->
<script>
  import clsx from 'clsx';
  import Button from '../../primitives/Button.svelte';
  import { createWriting } from './thread-writing.svelte.js';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  import composerCss from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  let { thread, writes, t } = $props();
  const writing = createWriting(() => t);
</script>
<Button size="sm" disabled={writing.busy} onClick={() => { void writing.run(() => writes.write({ kind: 'resolve', thread: thread.id, resolved: !thread.resolved })); }}>{t(thread.resolved ? 'thread.unresolve' : 'thread.resolve')}</Button>{#if writing.error !== null}<div class={clsx(composerCss.error, css.actionError)} role="alert">{writing.error}</div>{/if}
