<!-- Port of ConversationWidthControls (packages/client/ui-conversation/src/client/skeleton/
     ConversationWidthControls.tsx): the main Conversation's `widthControls` local slot. It publishes the column width
     and the persisted content-width preference on the Conversation body, and in the active phase renders the two
     pointer-captured width handles: a drag resizes the content (committed to localStorage only when the pointer
     moved), a cancel restores the saved width, and the wheel over a handle scrolls the transcript. -->
<script>
  import css from '../ported/packages/client/ui-conversation/src/client/skeleton/ConversationRoot.module.css';
  let {container, phase} = $props();

  const WIDTH_PREF_KEY = 'dsh.conversation.contentWidth';
  const CONTENT_MIN = 640;
  const CONTENT_EDGE_BUDGET = 176;
  const WHEEL_DELTA_LINE = 1;
  const WHEEL_DELTA_PAGE = 2;
  const FALLBACK_WHEEL_LINE_PX = 16;

  function readWidthPreference() {
    const raw = localStorage.getItem(WIDTH_PREF_KEY);
    if (raw === null) return null;
    const value = Number(raw);
    return Number.isFinite(value) && value > 0 ? value : null;
  }
  function resolveContentWidth(columnWidth, preference) {
    const max = Math.max(CONTENT_MIN, columnWidth - CONTENT_EDGE_BUDGET);
    if (preference !== null) return Math.min(Math.max(preference, CONTENT_MIN), max);
    return Math.max(680, Math.min(columnWidth * 0.64, 880));
  }
  function widthPerPixel(body) {
    const scrollport = body.querySelector('[data-conversation-scroll]');
    if (scrollport === null) return 2;
    return Number.parseFloat(getComputedStyle(scrollport).paddingInlineEnd) > 0 ? 1 : 2;
  }
  function wheelDeltaY(event, scrollport) {
    if (event.deltaMode === WHEEL_DELTA_LINE) {
      const lineHeight = Number.parseFloat(getComputedStyle(scrollport).lineHeight);
      return event.deltaY * (Number.isFinite(lineHeight) ? lineHeight : FALLBACK_WHEEL_LINE_PX);
    }
    if (event.deltaMode === WHEEL_DELTA_PAGE) return event.deltaY * scrollport.clientHeight;
    return event.deltaY;
  }
  function publishWidths(body, column) {
    body.style.setProperty('--dsh-conversation-column-width', `${column}px`);
    const preference = readWidthPreference();
    if (preference === null) body.style.removeProperty('--dsh-chat-user-width');
    else body.style.setProperty('--dsh-chat-user-width', `${resolveContentWidth(column, preference)}px`);
  }

  $effect.pre(() => {
    const body = container;
    if (body === null || body === undefined) return;
    const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(entries => {
      for (const entry of entries) {
        for (const size of entry.borderBoxSize ?? []) publishWidths(body, Math.round(size.inlineSize));
      }
    });
    observer?.observe(body, {box:'border-box'});
    publishWidths(body, body.offsetWidth);
    return () => { observer?.disconnect(); };
  });

  const onStart = () => container ? resolveContentWidth(container.offsetWidth, readWidthPreference()) : 680;
  const onDrag = width => { container?.style.setProperty('--dsh-chat-user-width', `${resolveContentWidth(container.offsetWidth, width)}px`); };
  const onCommit = width => { if (container) localStorage.setItem(WIDTH_PREF_KEY, `${resolveContentWidth(container.offsetWidth, width)}`); };
  const onEnd = () => { if (container) publishWidths(container, container.offsetWidth); };

  /** One pointer-captured width handle (ConversationWidthControls.tsx WidthHandle). */
  function handle(element, side) {
    let dragging = false, width = 0, origin = 0, latest = 0, applied = 0, frame = null;
    const outwardWidth = () => {
      const dx = latest - applied;
      applied = latest;
      width += (side === 'right' ? dx : -dx) * widthPerPixel(container);
      return width;
    };
    const cancelFrame = () => { if (frame !== null) { cancelAnimationFrame(frame); frame = null; } };
    const down = event => {
      if (event.button !== 0) return;
      event.preventDefault();
      element.setPointerCapture(event.pointerId);
      origin = latest = applied = event.clientX;
      width = onStart();
      dragging = true;
      element.toggleAttribute('data-dragging', true);
    };
    const move = event => {
      if (!dragging || !element.hasPointerCapture(event.pointerId)) return;
      const box = element.getBoundingClientRect();
      element.style.setProperty('--dsh-width-handle-pointer-y', `${event.clientY - box.top}px`);
      latest = event.clientX;
      frame ??= requestAnimationFrame(() => { frame = null; onDrag(outwardWidth()); });
    };
    const up = event => {
      if (!dragging || !element.hasPointerCapture(event.pointerId)) return;
      dragging = false;
      element.toggleAttribute('data-dragging', false);
      element.releasePointerCapture(event.pointerId);
      cancelFrame();
      latest = event.clientX;
      if (latest !== origin) onCommit(outwardWidth());
      onEnd();
    };
    const cancel = () => {
      if (!dragging) return;
      dragging = false;
      element.toggleAttribute('data-dragging', false);
      cancelFrame();
      onEnd();
    };
    const wheel = event => {
      const body = element.closest('[data-conversation-content]');
      const scrollport = body?.querySelector('[data-conversation-scroll]');
      if (!scrollport || event.ctrlKey || event.deltaY === 0) return;
      scrollport.scrollBy({top:wheelDeltaY(event, scrollport)});
    };
    const listeners = [['pointerdown', down], ['pointermove', move], ['pointerup', up], ['pointercancel', cancel],
      ['lostpointercapture', cancel], ['wheel', wheel]];
    for (const [name, listener] of listeners) element.addEventListener(name, listener);
    return {destroy() {
      cancelFrame();
      for (const [name, listener] of listeners) element.removeEventListener(name, listener);
    }};
  }
</script>
{#if container && phase === 'active'}{#each ['left', 'right'] as side (side)}<div class={css.widthHandle} data-side={side}
  data-width-handle={side} use:handle={side}></div>{/each}{/if}
