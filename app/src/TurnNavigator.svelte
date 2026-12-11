<script>
  import { untrack } from 'svelte';
  import css from './ported/packages/client/ui-chat/src/client/chat/TurnNavigator.module.css';

  let { items, activeTurn, busyTurn, navigate, words } = $props();
  const id = $props.id();
  const pitch = 10, inset = 6, fade = 24, overscan = 3;
  let scroller = $state();
  let height = $state(0), offset = $state(0);
  let focused = $state(null), previewTurn = $state(null);
  let inside = false;
  let previous;
  const total = $derived(items.length * pitch + 2 * inset - pitch);
  const indexes = $derived(new Map(items.map((item, i) => [item.turn, i])));
  const previewIndex = $derived(indexes.get(previewTurn));
  const visible = $derived.by(() => {
    const first = Math.max(0, Math.floor((offset - 1) / pitch) - overscan);
    const end = Math.min(items.length, Math.ceil((offset + height - 1) / pitch) + overscan);
    const result = new Set();
    for (let i = first; i < end; i++) result.add(i);
    const focus = indexes.get(focused);
    if (focus !== undefined) {
      for (let i = Math.max(0, focus - 1); i <= Math.min(items.length - 1, focus + 1); i++) result.add(i);
    }
    return [...result].sort((a, b) => a - b);
  });
  $effect(() => {
    const element = scroller;
    if (!element) { height = 0; offset = 0; return; }
    const resize = () => { height = element.clientHeight; };
    resize();
    if (typeof ResizeObserver !== 'function') return;
    const observer = new ResizeObserver(resize);
    observer.observe(element, {box:'border-box'});
    return () => observer.disconnect();
  });
  function center(index, force = false, instant = false) {
    if (!height || !scroller) return;
    const y = index * pitch + inset;
    const current = scroller.scrollTop;
    if (!force && y >= current + fade && y <= current + height - fade) return;
    const top = Math.max(0, Math.min(total - height, y - height / 2));
    if (instant || !scroller.scrollTo) scroller.scrollTop = top;
    else scroller.scrollTo({top, behavior: window.matchMedia?.('(prefers-reduced-motion: reduce)').matches ? 'auto' : 'smooth'});
  }
  export function scrollToTurn(turn) {
    const index = indexes.get(turn);
    if (index !== undefined) center(index, true);
  }
  export function activateTurn(turn) {
    const item = items[indexes.get(turn)];
    if (item) navigate(item);
  }
  $effect(() => {
    const index = indexes.get(activeTurn), count = items.length, size = height, element = scroller;
    if (!element || !size || count < 2) { previous = undefined; return; }
    if (inside || (previous && index === undefined)) return;
    if (previous && previous.index === index && previous.count === count && previous.size === size) return;
    untrack(() => center(index ?? 0, !previous, !previous || previous.count !== count || previous.size !== size));
    previous = {index, count, size};
  });
  function label(key, turn) { return words['chat.turnNavigation.' + key].replace('{turn}', String(turn)); }
</script>

{#if items.length >= 2}
  <div class={css.slot}>
    <nav class={css.frame} aria-label={words['chat.turnNavigation.label']}
      onpointerenter={() => inside = true} onpointerleave={() => { inside = false; previewTurn = null; }}>
      <div bind:this={scroller} onscroll={e => offset = e.currentTarget.scrollTop}
        class={[css.scroller, offset > 1 && css.fadeTop, offset < total - height - 1 && css.fadeBottom]}>
        <div class={css.marks} style:height={total + 'px'}>
          {#each visible as index (items[index].turn)}
            {@const item = items[index]}
            <button type="button" data-index={index} style:transform={'translateY(' + (1 + index * pitch) + 'px)'}
              class={[css.mark, item.anchor.kind === 'unloaded' && css.markUnloaded, activeTurn === item.turn ? css.markActive : previewTurn === item.turn && css.markPreview, busyTurn === item.turn && css.markBusy]}
              aria-label={label(item.anchor.kind === 'loaded' ? 'jump' : 'jumpLoad', item.turn)}
              aria-current={activeTurn === item.turn ? 'true' : undefined} aria-busy={busyTurn === item.turn ? 'true' : undefined}
              aria-describedby={previewTurn === item.turn ? id : undefined} onclick={() => navigate(item)}
              onpointermove={() => previewTurn = item.turn} onfocus={() => { focused = previewTurn = item.turn; }}
              onblur={() => { focused = previewTurn = null; }}></button>
          {/each}
        </div>
      </div>
      {#if previewIndex !== undefined && visible.includes(previewIndex)}
        {@const item = items[previewIndex]}
        <div {id} role="tooltip" class={css.preview} style:--turn-preview-center={previewIndex * pitch + inset - offset + 'px'}>
          <div class={css.previewPrompt}>{item.prompt || label('turn', item.turn)}</div>
          {#if item.response}<div class={css.previewResponse}>{item.response}</div>{/if}
        </div>
      {/if}
    </nav>
  </div>
{/if}
