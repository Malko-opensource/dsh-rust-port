<!-- Port of client-ui-read-aloud/src/client/ReadAloudNotice.tsx: the Session's read-aloud notice as a toast over the
     composer, and the Session's exit: when this entry leaves the screen, its Session's reading stops. -->
<script>
  import Toast from '../../primitives/Toast.svelte';
  import { IconWarningOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  let { sessionId, useReader, leave, dismissNotice, t } = $props();
  /** A notice names what to do next, so it stays longer than the default three seconds. */
  const HOLD_MS = 6000;
  const notice = $derived(useReader(state => state.notice?.sessionId === sessionId ? state.notice : null));
  // The toast centers over the composer card this entry renders inside of.
  let card = $state.raw(null);
  const probe = (node) => { card = node.closest('[data-composer-card]') ?? null; return () => { card = null; }; };
  // Leaving the Session ends its reading: no control for it remains on screen.
  $effect(() => leave);
</script>
{#snippet icon()}<IconWarningOutlineRegular />{/snippet}
<span {@attach probe} hidden></span>{#if notice !== null}{#key notice.seq}<Toast text={t(`notice.${notice.kind}`)} {icon} anchor={card} holdMs={HOLD_MS}
  onDone={() => { dismissNotice(notice.seq); }} />{/key}{/if}
