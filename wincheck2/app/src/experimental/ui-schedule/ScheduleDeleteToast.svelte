<!-- Port of packages/client/ui-schedule/src/client/DeleteToast.tsx ScheduleDeleteToast: the app-wide banner of the latest
     settled schedule deletion or bulk removal. `seq` keys the banner so a re-show restarts it. -->
<script>
  import Toast from '../../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { assertNever } from '../../client-modules/packages/util/values/src/index.js';
  let { useToast, dismiss, t } = $props();
  const toast = $derived(useToast(current => current));
  const checked = $derived.by(() => {
    if (toast === null) return null;
    const { kind } = toast;
    if (kind === 'deleted' || kind === 'deleteFailed' || kind === 'cleared' || kind === 'clearFailed') return toast;
    /* v8 ignore next -- the store publishes only the union's members. */
    return assertNever(toast);
  });
</script>
{#snippet warning()}<IconWarningOutlineRegular />{/snippet}
{#if checked !== null}
  {#key `schedule-delete-${String(checked.seq)}`}
    {#if checked.kind === 'deleted'}
      <Toast text={t('toast.deleted')} tone="success" onDone={dismiss} />
    {:else if checked.kind === 'deleteFailed'}
      <Toast text={t('toast.deleteFailed')} icon={warning} onDone={dismiss} />
    {:else if checked.kind === 'cleared'}
      <!-- A removal that found nothing states that instead of a zero count, and without the success tone. -->
      {#if checked.count === 0}
        <Toast text={t('toast.clearedNone')} onDone={dismiss} />
      {:else}
        <Toast text={t(checked.count === 1 ? 'toast.cleared.one' : 'toast.cleared.other', { count: checked.count })} tone="success" onDone={dismiss} />
      {/if}
    {:else}
      <Toast text={t('toast.clearFailed')} icon={warning} onDone={dismiss} />
    {/if}
  {/key}
{/if}
