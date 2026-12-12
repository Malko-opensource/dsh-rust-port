<!-- Port of ContextMeter (packages/client/ui-conversation/src/client/skeleton/ContextMeter.tsx): the composer's
     context-occupancy meter — a ring and percentage below the card fed by the `contextPressure` projection, with a
     click-open panel of the heuristic `contextBreakdown` composition (system prompt, tools, conversation). Renders
     nothing until a provider reports both pressure and a route capacity. `Portal` is the owning bar's application-
     document portal (DocumentPortal), which holds the panel. -->
<script module>
  /** Ring geometry: 14px viewBox, 2px stroke. */
  const RADIUS = 5.5;
  const CIRCUMFERENCE = 2 * Math.PI * RADIUS;
  // Marker the localized occupancy sentence is split on, so each locale owns the word order.
  const READING_SLOT = '\u0000';
  /**
   * Format a token count for the compact context panel.
   * @returns a compact localized count using K or M when needed.
   */
  function formatTokens(value, t) {
    const scaled = candidate => candidate >= 100 ? String(Math.round(candidate)) : String(Math.round(candidate * 10) / 10);
    if (value < 1_000) return String(value);
    if (value < 1_000_000) return t('number.thousand', {value:scaled(value / 1_000)});
    return t('number.million', {value:scaled(value / 1_000_000)});
  }
</script>
<script>
  import Tooltip from '../primitives/Tooltip.svelte';
  import {useDismissOnOutsidePointer} from '../primitives/hooks.svelte.js';
  import {contextOccupancy} from '../client-modules/packages/client/ui-conversation/src/client/context-occupancy.js';
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/ContextMeter.module.css';

  let {useProjection, t, Portal} = $props();
  const ROWS = [
    {key:'systemTokens', label:'context.system', color:css.colorSystem},
    {key:'toolsTokens', label:'context.tools', color:css.colorTools},
    {key:'messageTokens', label:'context.messages', color:css.colorMessages},
  ];
  const pressure = $derived(useProjection('contextPressure'));
  const breakdown = $derived(useProjection('contextBreakdown'));
  let open = $state(false);
  let rootElement = $state(null);
  let panelElement = $state(null);
  const context = $derived(contextOccupancy(pressure));
  const available = $derived(context !== null);
  const uid = $props.id();
  const anchorName = `--dsh-context-${uid.replace(/[^\w-]/g, '')}`;
  useDismissOnOutsidePointer({get current() { return rootElement; }}, () => open && available, value => { open = value; },
    {get current() { return panelElement; }});
  // A model switch can remove capacity while this stays mounted: close the now-unavailable panel.
  $effect(() => { if (!available && open) open = false; });
  const closeOnEscape = event => { if (event.key === 'Escape') open = false; };
  const percent = $derived(context?.percent ?? 0);
  const reading = $derived(`${percent}%`);
  const head = $derived(t('context.aria', {percent:READING_SLOT}).split(READING_SLOT).map(part => part.trim()));
  // The bar's length is the provider-exact percent; the heuristic breakdown only proportions its parts. A zero-width
  // part is dropped (`.segment`'s min-width would draw a hairline over an empty context).
  const segments = $derived.by(() => {
    const total = breakdown === undefined ? 0 : breakdown.systemTokens + breakdown.toolsTokens + breakdown.messageTokens;
    const parts = breakdown === undefined || total === 0
      ? [{key:'total', color:undefined, width:percent}]
      : ROWS.map(row => ({key:row.key, color:row.color, width:percent * breakdown[row.key] / total}));
    return parts.filter(part => part.width > 0);
  });
</script>

{#if context !== null}<span bind:this={rootElement} style:anchor-name={anchorName} class={css.root}><Tooltip
  label={t('context.aria', {percent:reading})} side="top" delayMs={200} disabled={open} portal><button type="button"
  class={css.trigger} aria-label={t('context.aria', {percent:reading})} aria-haspopup="dialog" aria-expanded={open}
  onclick={() => { open = !open; }}><svg viewBox="0 0 14 14" width="14" height="14" aria-hidden="true"><circle class={css.track}
  cx="7" cy="7" r={RADIUS} /><circle class={css.fill} cx="7" cy="7" r={RADIUS}
  stroke-dasharray={`${CIRCUMFERENCE * percent / 100} ${CIRCUMFERENCE}`} transform="rotate(-90 7 7)" /></svg><span>{reading}</span></button></Tooltip><!--
  Escape anywhere closes the panel. -->{#if open}<Portal onKeyDown={closeOnEscape}><div bind:this={panelElement} class={css.panel}
  style:position-anchor={anchorName} role="dialog" aria-label={t('context.used')}><div class={css.header}><span
  class={css.headline}>{head[0] ?? ''}</span><span class={css.percent}>{reading}</span><span class={css.headline}>{head[1] ?? ''}</span><span
  class={css.figures}>{`~${formatTokens(context.usedTokens, t)} / ${formatTokens(context.contextWindow, t)}`}</span></div><div
  class={css.bar}>{#each segments as segment (segment.key)}<div class={segment.color === undefined ? css.segment
  : `${css.segment} ${segment.color}`} style:width={`${segment.width}%`}></div>{/each}</div>{#if breakdown !== undefined}<dl
  class={css.rows}>{#each ROWS as row (row.key)}<div class={css.row}><dt><span class={`${css.swatch} ${row.color}`}
  aria-hidden="true"></span>{t(row.label)}</dt><dd>{`~${formatTokens(breakdown[row.key], t)}`}</dd></div>{/each}</dl>{/if}</div></Portal>{/if}</span>{/if}
