<!-- Port of FallbackBody (packages/client/ui-action-cards/src/client/Card.tsx @ 841f76d): title, brief and Not now for
     a card whose kind registered no body in this browser or whose body rejects its `details`. `summary` is the frame's
     snippet; `act(verb)` sends one action for the card. -->
<script>
  import Button from '../primitives/Button.svelte';
  import css from '../ported/packages/client/ui-action-cards/src/client/Card.module.css';
  let { summary, decision, act, t } = $props();
  let pending = $state(false);
  let error = $state(undefined);
  async function dismiss() {
    pending = true;
    error = undefined;
    try {
      const result = await act('dismiss');
      if (result === undefined) error = 'transport';
      else if (result.status === 'refused' || result.status === 'unconfirmed') error = 'unavailable';
    } catch {
      // A lost reply does not prove failure; replay supplies the durable decision.
      error = 'transport';
    } finally { pending = false; }
  }
</script>
<div class={css.body}>{@render summary()}{#if decision?.phase === 'dismissed'}<p role="status" class={css.status}>{t('dismissed')}</p>{/if}{#if error !== undefined}<p
  role="alert" class={css.status}>{t(error)}</p>{/if}{#if decision === undefined}<footer class={css.footer}><Button variant="ghost" size="sm"
  disabled={pending} onClick={() => { void dismiss(); }}>{t('dismiss')}</Button></footer>{/if}</div>
