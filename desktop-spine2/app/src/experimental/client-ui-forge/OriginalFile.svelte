<!-- Port of OriginalFile in client-ui-forge/src/client/ReviewThreads.tsx: the whole file at a thread's commit, its lines marked. -->
<script>
  import clsx from 'clsx';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css';
  let { thread, commit, actions, t } = $props();
  let view = $state.raw('closed');
  let marked = $state(null);
  $effect(() => { void view; marked?.scrollIntoView({ block: 'center' }); });
  const toggle = () => {
    if (view !== 'closed' && view !== 'loading') { view = 'closed'; return; }
    view = 'loading';
    void actions.readText(commit, thread.path).then((result) => {
      view = result.ok ? { lines: result.value.split('\n') } : { failed: result.error.message };
    });
  };
  const open = $derived(view !== 'closed');
  const range = $derived(thread.original);
</script>
<button type="button" class={css.link} aria-expanded={open} disabled={view === 'loading'} onclick={toggle}>{t(open ? 'thread.hideOriginal' : 'thread.viewOriginal')}</button>{#if open}<div class={css.original} role="region" aria-label={t('thread.viewOriginal')}>{#if view === 'loading'}<div class={css.originalNote}>{t('thread.originalLoading')}</div>{:else if 'failed' in view}<div class={css.originalNote} role="alert">{t('thread.originalFailed', { message: view.failed })}</div>{:else}{#each view.lines as line, index (index)}{@const number = index + 1}{@const inside = range !== null && number >= range.startLine && number <= range.endLine}{#if inside && number === range.startLine}<div bind:this={marked} class={clsx(css.originalLine, inside && css.marked)}><span class={css.originalNumber}>{number}</span><span>{line}</span></div>{:else}<div class={clsx(css.originalLine, inside && css.marked)}><span class={css.originalNumber}>{number}</span><span>{line}</span></div>{/if}{/each}{/if}</div>{/if}
