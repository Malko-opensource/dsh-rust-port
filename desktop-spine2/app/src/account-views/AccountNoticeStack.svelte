<script>
  import { SvelteSet } from 'svelte/reactivity';
  import Button from '../primitives/Button.svelte';
  import { IconCloseOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import css from '../ported/packages/client/ui-account-notifications/src/client/AccountNotifications.module.css';
  import NoticeCardCopy from '../projected-ui/packages/client/ui-account-notifications/src/client/AccountNotifications/NoticeCardCopyMarkup.svelte';

  let { active, useNotices, openAccount, t } = $props();
  const notices = $derived(useNotices(value => value));
  const dismissed = new SvelteSet();
  let expiryTick = $state(0);

  function deadline({ displayUntil }) {
    const timestamp = displayUntil === null ? NaN : Date.parse(displayUntil);
    return Number.isNaN(timestamp) ? Infinity : timestamp;
  }

  const live = $derived.by(() => {
    void expiryTick;
    if (!active) return [];
    const now = Date.now();
    return notices.filter(notice => !dismissed.has(notice.id) && deadline(notice) > now);
  });

  $effect(() => {
    const current = new Set(notices.map(notice => notice.id));
    for (const id of dismissed) {
      if (!current.has(id)) dismissed.delete(id);
    }
  });

  $effect(() => {
    let next = Infinity;
    for (const notice of live) next = Math.min(next, deadline(notice));
    if (next === Infinity) return;
    const timer = setTimeout(() => expiryTick++, Math.min(2_147_483_647, Math.max(0, next - Date.now())));
    return () => clearTimeout(timer);
  });

  function act(notice, target) {
    if (live[0]?.id !== notice.id || deadline(notice) <= Date.now()) return;
    if (target === 'dismiss') dismissed.add(notice.id);
    if (target === 'app_route') openAccount();
  }
</script>

{#if active}
<div class={css.stack}>
  {#each live as notice, depth (notice.id)}
    <aside class={css.card} data-front={depth === 0} aria-hidden={depth !== 0} inert={depth !== 0}
      style:--notice-depth={depth} style:--notice-scale={Math.pow(252 / 260, depth)}>
      <NoticeCardCopy value0={notice.title} value1={notice.body} />
      {#if notice.actions.length > 0}
        <div class={css.actions}>
          {#each notice.actions as action}
            <Button size="sm" className={css.action} variant={action.style === 'primary' ? 'primary' : 'outline'}
              onclick={() => act(notice, action.target.type)}>{action.label}</Button>
          {/each}
        </div>
      {/if}
      <button type="button" class={css.close} aria-label={t('close')} onclick={() => act(notice, 'dismiss')}>
        <IconCloseOutlineRegular size={10} />
      </button>
    </aside>
  {/each}
</div>
{/if}
