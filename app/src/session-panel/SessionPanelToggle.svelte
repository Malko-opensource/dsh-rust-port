<!-- Port of SessionPanelToggle (packages/client/ui-session-panel/src/client/SessionPanelToggle.tsx @ 841f76d): the Session
     header entry that shows or hides the Session panel. Its accessible name is the panel name followed by the text of
     any indicator; the expanded state says whether the panel shows. While no Chat View shows the Session, the panel has
     no place to show: the toggle is unavailable and its tooltip says so. -->
<script>
  import ForwardSlot from '../ForwardSlot.svelte';
  import Button from '../primitives/Button.svelte';
  import Tooltip from '../primitives/Tooltip.svelte';
  import { IconFlatListOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { panelElementId, toggleElementId } from '../client-modules/packages/client/ui-session-panel/src/client/element-ids.js';
  import { presentationOf } from '../client-modules/packages/client/ui-session-panel/src/client/visibility.js';
  import css from '../ported/packages/client/ui-session-panel/src/client/SessionPanelToggle.module.css';
  let { sessionId, useDockable, useVisibility, toggle, renderSlot, t } = $props();
  const dockable = $derived(useDockable(entries => entries.get(sessionId)));
  const shown = $derived(useVisibility(visibility => presentationOf(dockable === true, visibility, sessionId) !== 'hidden'));
  const available = $derived(dockable !== undefined);
  const open = $derived(available && shown);
  const label = $derived(available ? t(open ? 'toggle.hide' : 'toggle.show') : t('toggle.unavailable'));
  // React mints one useId each; Svelte derives both from the component's one id.
  const id = $props.id();
  const nameId = `${id}x1`;
  const indicatorsId = `${id}x2`;
</script>
<Tooltip {label} side="bottom" delayMs={500}>{#snippet children(attach, events)}<Button size="sm" id={toggleElementId(sessionId)} className={css.trigger}
  aria-expanded={open} aria-controls={open ? panelElementId(sessionId) : undefined} aria-disabled={available ? undefined : true}
  aria-labelledby={`${nameId} ${indicatorsId}`} data-session-panel-toggle="" {attach} {...events({ onClick: () => { toggle(sessionId); } })}><IconFlatListOutlineRegular
  size={16} /><span id={nameId} class={css.name}>{t('panel.name')}</span><span id={indicatorsId} class={css.indicators}><ForwardSlot
  request={renderSlot('conversation.session.panel.indicator', { panelShown: open })} /></span></Button>{/snippet}</Tooltip>
