<!-- Port of packages/client/ui-schedule/src/client/NewSessionLimit.tsx: the Host's effective interval between
     Session-creating deliveries, read through an injected action; a failed read stays visible and retryable. -->
<script>
  import { untrack } from 'svelte';
  import Button from '../../primitives/Button.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import css from '../../ported/packages/client/ui-schedule/src/client/TaskManagerPage.module.css';
  let { load, t } = $props();
  const reader = $derived(load);
  let attempt = $state(0);
  let interval = $state('loading');
  // The read re-runs when the injected action or the retry attempt changes (the original effect's [load, attempt]).
  $effect(() => {
    const read = reader;
    void attempt;
    return untrack(() => {
      let active = true;
      interval = 'loading';
      void read().then((seconds) => {
        if (active) interval = seconds ?? 'error';
      });
      return () => { active = false; };
    });
  });
  const unit = $derived(typeof interval !== 'number' ? undefined : interval % 3_600 === 0 ? 'hour' : interval % 60 === 0 ? 'minute' : 'second');
  const label = $derived(unit === undefined ? '' : new Intl.NumberFormat(t('time.locale'), { style: 'unit', unit, unitDisplay: 'long' })
    .format(interval / (unit === 'hour' ? 3_600 : unit === 'minute' ? 60 : 1)));
</script>
{#if interval === 'loading'}<div class={css.saveNotice} role="status" aria-label={t('host.limitsLoading')}><StateDot state="ongoing" /></div>{:else if interval === 'error'}<div class={css.notice}><p role="alert">{t('host.limitsError')}</p><Button size="sm" onClick={() => { attempt += 1; }}>{t('list.retry')}</Button></div>{:else}<p class={css.saveNotice}>{t('host.newSessionInterval', { interval: label })}</p>{/if}
