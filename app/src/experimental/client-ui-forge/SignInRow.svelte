<!-- Port of SignInRow in client-ui-forge/src/client/ChangeRequestsSection.tsx: the sign-in the repository's host still needs. -->
<script>
  import Button from '../../primitives/Button.svelte';
  import MarqueeText from '../../primitives/MarqueeText.svelte';
  import { useHoverMarquee } from '../../primitives/marquee.svelte.js';
  import { IconWarningTriangleOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import ReasonButton from './ReasonButton.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  let { need, copyText, t } = $props();
  const titleRef = { current: null };
  const commandRef = { current: null };
  const titleMarquee = useHoverMarquee(titleRef);
  const commandMarquee = useHoverMarquee(commandRef);
  const unavailable = $derived(need.readiness.state === 'unavailable');
  const command = $derived(unavailable ? undefined : need.readiness.signIn?.command);
  const marquee = $derived(command === undefined ? titleMarquee : commandMarquee);
  const reason = $derived(command === undefined && need.readiness.message !== null && need.readiness.message !== '' ? need.readiness.message : undefined);
</script>
{#snippet title()}<span data-row-part="content"><MarqueeText ref={titleRef} className={css.statusTitle}>{t(unavailable ? 'signin.unavailable' : 'signin.title', { host: need.host })}</MarqueeText></span>{/snippet}
<div role="status" data-session-panel-row="" data-forge-signin={need.readiness.state} onpointerenter={marquee.onPointerEnter} onpointerleave={marquee.onPointerLeave}><span data-row-part="body"><span data-row-part="icon" aria-hidden="true"><IconWarningTriangleOutlineRegular size={16} /></span>{#if command === undefined}{@render title()}{:else}<span data-row-part="lines">{@render title()}<span data-row-part="detail"><MarqueeText ref={commandRef} className={css.signinCommand}>{command}</MarqueeText></span></span>{/if}</span>{#if command !== undefined}<span data-row-part="trailing"><Button size="sm" variant="outline" aria-label={t('signin.copy')} onClick={() => { copyText(command); }}>{t('signin.copyShort')}</Button></span>{:else if reason !== undefined}<span data-row-part="trailing"><ReasonButton {reason} label={t('reason.show')} /></span>{/if}</div>
