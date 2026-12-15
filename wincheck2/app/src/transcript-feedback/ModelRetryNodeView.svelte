<script>
  import {failureMessage} from '../markdown/generated/TurnFeedback.js';
  import css from '../ported/packages/client/ui-chat/src/client/chat/MessageItem.module.css';
  import a11y from '../ported/packages/client/ui-chat/src/client/chat/accessibility.module.css';
  import disclosure from '../ported/packages/client/ui-primitives/src/client/DisclosureRow.module.css';
  import shimmer from '../ported/packages/client/ui-primitives/src/client/TextShimmer.module.css';
  import {
    IconChevronDownOutlineRegular, IconChevronUpOutlineRegular, IconWarningOutlineRegular,
    IconWifiOffOutlineRegular, IconWifiOutlineRegular,
  } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';

  let {node, t, inspectRequest} = $props();
  const detailsId = $props.id();
  let open = $state(false);
  let countdown = $state();
  const current = $derived(node.data.current);
  const seq = $derived(current.seq);
  const delay = $derived(current.delayMs);
  const waiting = $derived(current.retryState === 'scheduled');
  const retrying = $derived(waiting || node.data.inFlight);
  const maximum = $derived(current.mode === 'normal' ? current.maxRetries : '∞');
  const Icon = $derived(current.failure.code === 'EMPTY_RESPONSE'
    ? IconWarningOutlineRegular
    : node.data.failed ? IconWifiOffOutlineRegular : IconWifiOutlineRegular);

  const secondsOf = (ms) => Math.max(1, Math.ceil(ms / 1000));
  const seconds = $derived(waiting && countdown?.seq === seq && countdown.delay === delay
    ? countdown.seconds : secondsOf(delay));
  const label = $derived(t(retrying ? 'message.retry.active'
    : current.retryState === 'cancelled' ? 'message.retry.cancelled'
    : current.retryState === 'started' ? 'message.retry.started' : 'message.retry.scheduled'));
  const title = $derived(t('message.retry.title', {label, retry: current.retry, maximum}));
  const status = $derived(t('message.retry.status', {label, retry: current.retry, maximum, seconds}));

  $effect(() => {
    if (!waiting) return;
    const attempt = seq;
    const delayMs = delay;
    // The source timestamp is recorded by the host, whose clock may differ.
    const deadline = Date.now() + delayMs;
    function update() {
      const remaining = secondsOf(deadline - Date.now());
      countdown = {seq: attempt, delay: delayMs, seconds: remaining};
      return remaining;
    }
    if (update() === 1) return;
    const timer = window.setInterval(() => {
      if (update() === 1) window.clearInterval(timer);
    }, 250);
    return () => window.clearInterval(timer);
  });
</script>

{#snippet heading()}
  <span class={`${disclosure.title} ${css.retryTitle}`}>{title}</span>
  <span class={css.retrySeparator} data-shimmer-decoration aria-hidden="true"></span>
  <span class={css.retryProgress}>{t('message.retry.countdown', {seconds})}</span>
{/snippet}

<div data-retry-row data-inspect-scope data-active={retrying || undefined} data-failed={node.data.failed || undefined}>
  <span class={a11y.visuallyHidden} role="status" aria-atomic="true">{status}</span>
  <div class={disclosure.root} data-open={open || undefined}>
    <div class={disclosure.header} data-disclosure-header>
      <button type="button" class={`${disclosure.row} ${css.retryRow} retryButton`}
        data-disclosure-row data-expandable aria-controls={detailsId} aria-expanded={open}
        onclick={() => { open = !open; }}>
        <span class={`${disclosure.leading} ${css.retryLeading}`} aria-hidden="true">
          {#if open}
            <IconChevronUpOutlineRegular/>
          {:else}
            <span class={disclosure.iconIdle}><Icon/></span>
            <IconChevronDownOutlineRegular className={disclosure.chevronHover}/>
          {/if}
        </span>
        <span class={shimmer.root}>
          <span class={shimmer.content}>{@render heading()}</span>
          {#if retrying}
            <span class={shimmer.decoration} aria-hidden="true">
              <span class={shimmer.sweep}>
                <span class={`${shimmer.highlight} shimmerHighlight`}>
                  <span class={shimmer.content}>{@render heading()}</span>
                </span>
              </span>
            </span>
          {/if}
        </span>
      </button>
    </div>
    <div id={detailsId} hidden={!open}>
      <div class={css.retryDetails}>
        <div>
          <span class={css.retryDetailLabel}>{t('message.retry.delay')}</span>
          {t('duration.milliseconds', {milliseconds: Math.round(delay)})}
        </div>
        <div>
          <span class={css.retryDetailLabel}>{t('message.retry.failure')}</span>
          {failureMessage(current.failure.message, current.failure.code, t)}
        </div>
        {#if inspectRequest}
          <button class="inspect" type="button" onclick={() => inspectRequest(current.turn, current.step)}>
            {t('message.retry.inspect')}
          </button>
        {/if}
      </div>
    </div>
  </div>
</div>

<style>
  .retryButton {
    padding: 0;
    border: 0;
    background: transparent;
    text-align: start;
    font: inherit;
  }
  .inspect { align-self: start; margin-block-start: .25rem; font: inherit; cursor: pointer; }
  .shimmerHighlight { display: block; }
</style>
