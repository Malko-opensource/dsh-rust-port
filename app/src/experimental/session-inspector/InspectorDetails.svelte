<script>
// Port of InspectorDetails (views/InspectorDetails.tsx): the locally resizable raw-data panel; pointer capture owns
// the drag lifetime. React children → the `children` snippet.
import css from '../../ported/packages/experimental/session-inspector/src/client/views/inspector.module.css';
let { text, failed, children, close, t } = $props();
const id = $props.id();
let panel = $state();
let drag = null;
let percent = $state(40);
function clampPercent(value) { return Math.max(15, Math.min(80, value)); }
function resize(event) {
  const current = drag;
  if (current === null || current.pointerId !== event.pointerId) return;
  percent = clampPercent((current.height + current.y - event.clientY) / current.available * 100);
}
function stop(event) {
  if (drag?.pointerId !== event.pointerId) return;
  drag = null;
  if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
}
function pointerdown(event) {
  if (event.button !== 0 || drag !== null) return;
  const element = panel;
  const available = element?.parentElement?.getBoundingClientRect().height ?? 0;
  if (element == null || available === 0) return;
  event.preventDefault();
  drag = { pointerId: event.pointerId, y: event.clientY, height: element.getBoundingClientRect().height, available };
  event.currentTarget.setPointerCapture(event.pointerId);
}
function keydown(event) {
  switch (event.key) {
    case 'ArrowUp': percent = clampPercent(percent + 5); break;
    case 'ArrowDown': percent = clampPercent(percent - 5); break;
    case 'Home': percent = 15; break;
    case 'End': percent = 80; break;
    default: return;
  }
  event.preventDefault();
}
</script>
<div bind:this={panel} {id} class={css.details} style:flex-basis="{percent}%"><!-- Same ARIA separator markup as the original. --><!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions --><div role="separator" tabindex="0" aria-orientation="horizontal" aria-controls={id}
  aria-label={t('table.resizeDetails')} aria-valuemin={15} aria-valuemax={80} aria-valuenow={Math.round(percent)}
  class={css.detailsResize}
  onpointerdown={pointerdown}
  onpointermove={resize}
  onpointerup={(event) => { resize(event); stop(event); }}
  onpointercancel={stop}
  onlostpointercapture={() => { drag = null; }}
  onkeydown={keydown}></div><div class={css.toolbar}><span>{t('table.raw')}</span><button type="button" onclick={close}>{t('table.close')}</button></div>{#if children === undefined}<pre role={failed ? 'alert' : undefined}>{text}</pre>{:else}<div class={css.objectDetails}>{@render children()}</div>{/if}</div>
