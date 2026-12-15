<!-- Port of packages/client/ui-sidebar-terminal/src/client/TerminalRecovery.tsx @ 841f76d: restore terminals when a
     Session is displayed, with a retry action on lookup failure. The original plugin leaves it unregistered; so does the
     port (sidebar-terminal-plugin.js). -->
<script>
  import { untrack } from 'svelte';
  import { primaryClick } from '../primitives/control-dom.js';
  let { restore, t } = $props();
  const restorer = $derived(restore);
  let error = $state();
  let attempt = $state(0);
  // [restore, attempt]
  $effect(() => {
    const run = restorer;
    void attempt;
    return untrack(() => {
      let active = true;
      void run().then(() => { if (active) error = undefined; }, (reason) => {
        if (active) error = reason instanceof Error ? reason.message : String(reason);
      });
      return () => { active = false; };
    });
  });
</script>

{#if error !== undefined}<button type="button" title={t('recoveryFailed', { message: error })}
  onclick={primaryClick(() => { error = undefined; attempt += 1; })}>{t('retryRecovery')}</button>{/if}
