<!-- Port of packages/client/ui-sidebar-terminal/src/client/TerminalCleanup.tsx @ 841f76d: failed background cleanup stays
     actionable after the originating tab disappears. The original plugin leaves it unregistered; so does the port. -->
<script>
  import { primaryClick } from '../primitives/control-dom.js';
  import css from '../ported/packages/client/ui-sidebar-terminal/src/client/TerminalCleanup.module.css';
  let { useCloseFailures, retryClose, t } = $props();
  const failures = $derived(useCloseFailures(value => value));
</script>

{#if failures.length !== 0}<div class={css.stack}>{#each failures as failure (failure.id)}<div class={css.notice} role="alert"><span
  >{t('cleanupFailed', { title: failure.title, message: failure.message })}</span><button type="button"
  onclick={primaryClick(() => { retryClose(failure.id); })}>{t('retry')}</button></div>{/each}</div>{/if}
