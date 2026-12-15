<!-- Port of SessionPanel (packages/client/ui-session-panel/src/client/SessionPanel.tsx @ 841f76d): the floating Session
     panel in the Chat View's aside. It renders the panel while it docks or shows as an overlay, and always its dock
     probe. Each section keeps its title row and body; CSS hides a section whose body rendered nothing. The overlay
     closes on Escape and on an outside pointerdown. The plugin observes the probe, which CSS makes 1px wide while the
     panel has room to dock. While the docking preference is on, the probe carries the mark that has the Conversation
     body keep the panel's room free. A press that shows or hides the panel plays its entrance or exit, and the probe
     then carries the moving mark; a leaving panel stays until its exit ends. A panel that shows or hides for its room
     does so at once. The title row of every section but Environment is draggable and reorders the sections.
     React's focus and blur handlers bubble, as focusin and focusout do here. -->
<script>
  import { untrack } from 'svelte';
  import ForwardSlot from '../ForwardSlot.svelte';
  import { useRowDragPreview } from '../primitives/hooks.svelte.js';
  import { isBehindModal } from '../primitives/modal-layer.ts';
  import { observeComposition } from '../ported/packages/client/ui-primitives/src/client/keyboard-composition.ts';
  import { IconDragHandleOutlineRegular } from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { panelElementId, toggleElementId } from '../client-modules/packages/client/ui-session-panel/src/client/element-ids.js';
  import { presentationOf } from '../client-modules/packages/client/ui-session-panel/src/client/visibility.js';
  import { ENVIRONMENT_SECTION_ID } from './sections.js';
  import { motionAfter, sectionHalf, canReorder } from './panel-motion.js';
  import css from '../ported/packages/client/ui-session-panel/src/client/SessionPanel.module.css';

  let { sessionId, useVisibility, useSections, useProbes, createProbeRef, closeOverlay, moveSection, renderSlot, useMediaQuery, t } = $props();
  const probe = $props.id();
  // One ref lifecycle for this mounted panel: the entry remounts with its Session, so the Session is fixed.
  const probeRef = untrack(() => createProbeRef(sessionId, probe));
  const fits = $derived(useProbes(probes => probes.get(probe) === true));
  const presentation = $derived(useVisibility(visibility => presentationOf(fits, visibility, sessionId)));
  const docks = $derived(useVisibility(visibility => visibility.pinned));
  const sections = $derived(useSections(entries => entries));
  const reducedMotion = $derived(useMediaQuery('(prefers-reduced-motion: reduce)'));
  let panel = $state(null);
  const dismissOverlay = $derived.by(() => {
    const close = closeOverlay, id = sessionId;
    return () => { close(id); };
  });
  let motion = $state.raw(untrack(() => ({ presentation, fits })));
  // React sets this state during its render; here it is set before the DOM updates, in the same flush.
  $effect.pre(() => {
    const current = untrack(() => motion);
    if (current.presentation !== presentation || current.fits !== fits) motion = motionAfter(current, presentation, fits, reducedMotion);
  });
  const rendered = $derived(presentation === 'hidden' && motion.leaving !== undefined ? motion.leaving : presentation);
  const owner = $derived(rendered === 'hidden' ? undefined : { presentation: rendered, dismissOverlay });
  const toggleId = $derived(toggleElementId(sessionId));

  // Overlay dismissal: Escape and a pointerdown outside the panel. The toggle and open menus count as inside; a modal
  // above the page and an input method composing text keep Escape, as does a handler that already took it. Escape
  // returns focus to the toggle when focus was inside the panel.
  $effect(() => {
    if (presentation !== 'overlay') return;
    const id = toggleId, close = dismissOverlay;
    const composition = observeComposition(document);
    const inside = target => panel?.contains(target) === true
      || document.getElementById(id)?.contains(target) === true
      || target.closest?.('[role="menu"]') != null;
    const onPointerDown = (event) => {
      if (!inside(event.target)) close();
    };
    const onKeyDown = (event) => {
      if (event.key !== 'Escape' || composition.guards(event) || event.defaultPrevented || isBehindModal(panel)) return;
      event.preventDefault();
      const focused = panel?.contains(document.activeElement) === true;
      close();
      if (focused) document.getElementById(id)?.focus();
    };
    document.addEventListener('pointerdown', onPointerDown);
    document.addEventListener('keydown', onKeyDown);
    return () => {
      document.removeEventListener('pointerdown', onPointerDown);
      document.removeEventListener('keydown', onKeyDown);
      composition.dispose();
    };
  });

  // Focus return: when the panel hides with the keyboard inside it, focus goes to the toggle.
  let focusInside = false;
  $effect(() => {
    if (presentation !== 'hidden' || !focusInside) return;
    focusInside = false;
    document.getElementById(toggleId)?.focus({ preventScroll: true });
  });
  const onFocusIn = () => { focusInside = true; };
  const onFocusOut = (event) => {
    // Removal can report no next target; only a move to another element leaves the panel.
    if (event.relatedTarget !== null && !event.currentTarget.contains(event.relatedTarget)) focusInside = false;
  };

  // Section reorder by dragging a title row onto another section.
  const preview = useRowDragPreview(css.dragPreview);
  let dragged = $state(undefined);
  let dropTarget = $state.raw(undefined);
  const endDrag = () => {
    dragged = undefined;
    dropTarget = undefined;
  };
  const placementOver = (id, event) => id === ENVIRONMENT_SECTION_ID ? 'after' : sectionHalf(event);
  const onDragOver = (id, event) => {
    if (dragged === undefined) return;
    event.preventDefault();
    event.dataTransfer.dropEffect = 'move';
    const placement = placementOver(id, event);
    const current = dropTarget;
    dropTarget = dragged === id ? undefined : current?.id === id && current.placement === placement ? current : { id, placement };
  };
  const onDragLeave = (id, event) => {
    // Leaving a child for another part of the section also reports a leave, and browsers name no next target for it;
    // the pointer's position says whether the drag left the section.
    const rect = event.currentTarget.getBoundingClientRect();
    const inside = event.clientX >= rect.left && event.clientX < rect.right && event.clientY >= rect.top && event.clientY < rect.bottom;
    if (!inside && dropTarget?.id === id) dropTarget = undefined;
  };
  const onDrop = (id, event) => {
    if (dragged === undefined) return;
    event.preventDefault();
    moveSection(dragged, id, placementOver(id, event));
    endDrag();
  };
  const onDragStart = (id, event) => {
    if (!canReorder(event.currentTarget)) {
      event.preventDefault();
      return;
    }
    event.dataTransfer.effectAllowed = 'move';
    event.dataTransfer.setData('application/x-dsh-session-panel-section', id);
    dragged = id;
    preview.start(event);
  };
  const onDragEnd = () => {
    if (preview.clear()) endDrag();
  };
  const endMotion = (event) => {
    // Rows animate too, and their events bubble; only the panel's own animation ends its entrance or exit.
    if (event.target === event.currentTarget) motion = { presentation: motion.presentation, fits: motion.fits };
  };
  function attachProbe(element) {
    probeRef(element);
    return () => { probeRef(null); };
  }
</script>
<span {@attach attachProbe} class={css.dockProbe} data-session-panel-probe="" data-session-panel-reserve={docks ? '' : undefined}
  data-session-panel-moving={motion.phase === undefined ? undefined : ''}></span>{#if owner !== undefined}<aside id={panelElementId(sessionId)}
  class={css.panel} aria-label={t('panel.name')} bind:this={panel} onfocusin={onFocusIn} onfocusout={onFocusOut} onanimationend={endMotion}
  data-session-panel={owner.presentation} data-session-panel-motion={motion.phase}>{#each sections as section (section.id)}{@const titleId = `${panelElementId(sessionId)}-${section.id}`}<section
  class={css.section} aria-labelledby={titleId} data-session-panel-section={section.id} data-dragging={dragged === section.id ? '' : undefined}
  data-drop-target={dropTarget?.id === section.id ? dropTarget.placement : undefined} ondragover={event => { onDragOver(section.id, event); }}
  ondragleave={event => { onDragLeave(section.id, event); }} ondrop={event => { onDrop(section.id, event); }}>{#if section.id === ENVIRONMENT_SECTION_ID}<div
  class={css.head}>{@render head(section, titleId)}</div>{:else}<div class={css.head} draggable="true" ondragstart={event => { onDragStart(section.id, event); }}
  ondragend={onDragEnd}>{@render head(section, titleId)}</div>{/if}<div class={css.body}><ForwardSlot request={renderSlot('conversation.session.panel.section',
  owner, { only: section.id })} /></div></section>{/each}</aside>{/if}
{#snippet head(section, titleId)}<h2 id={titleId} class={css.title}>{section.label}</h2><div class={css.actions}><ForwardSlot
  request={renderSlot('conversation.session.panel.section.actions', {}, { entryKey: section.id })} /></div>{#if section.id !== ENVIRONMENT_SECTION_ID}<span
  class={css.grip} aria-hidden="true" data-session-panel-grip=""><IconDragHandleOutlineRegular size={14} /></span>{/if}{/snippet}
