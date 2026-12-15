<!-- Port of CheckoutRow in client-ui-forge/src/client/EnvironmentRows.tsx: the Session's checkout, its kind, and its menu. -->
<script>
  import FactoryOutlet from '../../FactoryOutlet.svelte';
  import Button from '../../primitives/Button.svelte';
  import MarqueeText from '../../primitives/MarqueeText.svelte';
  import StateDot from '../../primitives/StateDot.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { nativeControlProps } from '../../primitives/control-dom.js';
  import { useHoverMarquee } from '../../primitives/marquee.svelte.js';
  import { IconBranchOutlineRegular, IconWarningTriangleOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { checkoutLabel } from '../../client-modules/packages/experimental/client-ui-forge/src/client/checkout.js';
  import ReasonButton from './ReasonButton.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/Forge.module.css';
  // useContextMenu().getTriggerProps returns React-named handlers, mapped by nativeControlProps; renderFactorySlot
  // returns the request FactoryOutlet renders.
  let { sessionId, usePanel, useHost, useContextMenu, renderFactorySlot, refreshIfStale, restore, t } = $props();
  const state = $derived(usePanel(snapshot => snapshot.state));
  const home = $derived(useHost(facts => facts.home));
  const getTriggerProps = $derived(useContextMenu().getTriggerProps);
  const nameRef = { current: null };
  const marquee = useHoverMarquee(nameRef);
  // The name is both the marquee's element and the tooltip's anchor, as React's Tooltip clones it with its handlers.
  const both = (attach) => (element) => {
    nameRef.current = element;
    const anchor = attach(element);
    return () => { nameRef.current = null; anchor.destroy(); };
  };
  $effect(() => {
    const refresh = refreshIfStale;
    refresh();
    const onVisibility = () => { if (document.visibilityState === 'visible') refresh(); };
    window.addEventListener('focus', refresh);
    document.addEventListener('visibilitychange', onVisibility);
    return () => {
      window.removeEventListener('focus', refresh);
      document.removeEventListener('visibilitychange', onVisibility);
    };
  });
  const label = $derived(state === null ? undefined : checkoutLabel(state, home, t));
  const target = $derived(label === undefined ? null : { kind: 'directory', value: { sessionId, path: label.path } });
  const name = $derived(label === undefined ? '' : [label.detached ? t('checkout.detached') : undefined, label.name ?? undefined].filter(part => part !== undefined).join(' · '));
</script>
{#snippet ongoing()}<StateDot state="ongoing" size={14} />{/snippet}
{#if state !== null}{#if label === undefined}{#if state.checkout.state === 'failed'}<div class={css.envRow} data-session-panel-row="" data-forge-checkout="" data-failed=""><span data-row-part="body"><span data-row-part="icon" aria-hidden="true"><IconWarningTriangleOutlineRegular size={16} /></span><span data-row-part="content"><span class={css.envName}>{t('checkout.failed')}</span></span></span><span data-row-part="trailing"><ReasonButton reason={state.checkout.message} label={t('reason.show')} /></span></div>{/if}{:else}<div {...nativeControlProps(getTriggerProps(target))} class={css.envRow} data-session-panel-row="" data-forge-checkout="" data-missing={label.missing ? '' : undefined} onpointerenter={marquee.onPointerEnter} onpointerleave={marquee.onPointerLeave}><span data-row-part="body"><span data-row-part="icon" aria-hidden="true">{#if label.missing}<IconWarningTriangleOutlineRegular size={16} />{:else}<IconBranchOutlineRegular size={16} />{/if}</span><span data-row-part="content"><Tooltip label={label.tooltip} side="left" delayMs={500}>{#snippet children(attach, events)}<MarqueeText ref={both(attach)} className={css.envName} tabIndex={0} {...events({})}>{name}</MarqueeText>{/snippet}</Tooltip></span></span><span data-row-part="trailing"><span class={css.envNote}>{label.kind}</span>{#if label.missing}<Button size="sm" variant="outline" disabled={state.worktree.restoration !== null} icon={state.worktree.restoration === null ? undefined : ongoing} onClick={restore}>{t('checkout.restore')}</Button>{/if}</span>{#if !label.missing}<span data-row-part="menu"><FactoryOutlet request={renderFactorySlot('contextMenu.button', { target, label: t(label.worktree ? 'checkout.worktreeActions' : 'checkout.projectActions') })} /></span>{/if}</div>{/if}{/if}
