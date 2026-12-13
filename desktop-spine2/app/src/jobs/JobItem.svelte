<!-- Port of JobItem (packages/client/ui-jobs/src/client/JobsSection.tsx @ 841f76d): one job row plus, when observable
     and expanded, its live output panel. The row shows the command; the kind and state reach assistive technology in a
     hidden summary and sighted users in the hover card, which stays closed while the pointer is on the stop control.
     useHoverMarquee and the context of Tooltip return React-named handlers, mapped by nativeControlProps; a
     renderFactorySlot result is the request FactoryOutlet renders. -->
<script>
  import FactoryOutlet from '../FactoryOutlet.svelte';
  import HoverCard from '../primitives/HoverCard.svelte';
  import MarqueeText from '../primitives/MarqueeText.svelte';
  import StateDot from '../primitives/StateDot.svelte';
  import TerminalBlock from '../primitives/TerminalBlock.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import { nativeControlProps } from '../primitives/control-dom.js';
  import { useHoverMarquee } from '../primitives/marquee.svelte.js';
  import { IconChevronDownOutlineRegular, IconStopFillRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { dotState, formatDuration, isLive, isObservable, jobDetail, statusLabel, terminalLabels } from './jobs.js';
  import css from '../ported/packages/client/ui-jobs/src/client/JobsSection.module.css';
  let { job, view, expanded, now, onToggle, kill, renderFactorySlot, t } = $props();
  const live = $derived(isLive(job));
  const status = $derived(statusLabel(job.status, t));
  const detail = $derived(jobDetail(job));
  const observable = $derived(isObservable(job));
  const labels = $derived(terminalLabels(t));
  const elapsed = $derived(live ? now - job.startedAt : (job.finishedAt ?? job.startedAt) - job.startedAt);
  const duration = $derived(formatDuration(elapsed, t));
  const labelRef = { current: null };
  const marquee = useHoverMarquee(labelRef);
  const summaryId = $props.id();
  let onStop = $state(false);
  const state = $derived(detail ?? status);
  const details = $derived(renderFactorySlot('conversation.session.panel.details', {
    lines: [job.kind],
    status: { state: dotState(job), label: state },
    facts: [{ kind: 'duration', label: duration }],
  }));
  const killTitle = $derived(kill?.state === 'armed' ? t('kill.confirm') : kill?.state === 'failed' ? t('kill.failed') : t('kill.stop'));
  const killName = $derived(kill?.state === 'armed' || kill?.state === 'failed' ? killTitle : t('kill.stopAria', { label: job.label }));
  const stopClass = $derived(kill?.state === 'armed' ? `${css.stop} ${css.stopArmed}` : kill?.state === 'failed' ? `${css.stop} ${css.stopFailed}` : css.stop);
</script>
{#snippet body()}<span class={css.glyph}><StateDot state={dotState(job)} /></span><MarqueeText ref={labelRef} className={css.label} data-job-label="">{job.label}</MarqueeText><span
  id={summaryId} class={css.visuallyHidden}>{`${job.kind} · ${state}`}</span><span class={css.duration}>{duration}</span>{/snippet}
{#snippet content()}<FactoryOutlet request={details} />{/snippet}
{#snippet anchor()}<div class={observable ? `${css.rowLine} ${css.rowInteractive}` : css.rowLine} data-job-row="" {...nativeControlProps(marquee)}>{#if observable}<button
  type="button" class={css.row} aria-expanded={expanded} aria-label={t(expanded ? 'row.collapseAria' : 'row.expandAria', { label: job.label })}
  aria-describedby={summaryId} onclick={onToggle}>{@render body()}</button>{:else}<span class={css.row}>{@render body()}</span>{/if}{#if kill !== undefined}<Tooltip
  label={killTitle} side="bottom" align="end" delayMs={500} portal>{#snippet children(attach, events)}<button type="button" class={stopClass} data-kill-state={kill.state}
  disabled={kill.state === 'pending'} aria-label={killName} {@attach attach} {...events({
    onPointerEnter: () => { onStop = true; }, onPointerLeave: () => { onStop = false; }, onClick: kill.onPress,
  })}><IconStopFillRegular size={12} />{#if kill.state === 'armed'}<span class={css.stopLabel}>{t('kill.confirmAction')}</span>{/if}</button>{/snippet}</Tooltip>{/if}<span
  class={css.chevron} aria-hidden="true">{#if observable}<IconChevronDownOutlineRegular size={14} className={expanded ? css.chevronOpen : undefined} />{/if}</span></div>{/snippet}
<li class={css.item}><HoverCard grouped disabled={onStop && kill !== undefined} {content} {anchor} />{#if expanded && view !== undefined}<div class={css.panel}>{#if view.gapBefore}<div
  class={css.notice}>{t('output.gap')}</div>{/if}{#if view.error !== undefined}<div class={`${css.notice} ${css.noticeError}`}>{t('output.error', { error: view.error })}</div>{/if}<TerminalBlock
  command={job.label} output={view.text} running={live} copyText={job.label} runStateDot={false} maxLines={Number.POSITIVE_INFINITY} {labels} /></div>{/if}</li>
