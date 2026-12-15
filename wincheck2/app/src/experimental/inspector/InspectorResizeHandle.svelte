<script>
// Port of InspectorResizeHandle (bottom/resize.tsx): the panel's top divider; height is a percentage of the viewport,
// retained by its panel. Pointer capture keeps the drag; arrows and Home/End resize by keyboard.
import css from '../../ported/packages/experimental/inspector/src/client/bottom/page.module.css';
let { height, onResize, label, panelId } = $props();
const MIN_HEIGHT = 20;
const MAX_HEIGHT = 80;
let drag;
function resize(value) { onResize(Math.min(MAX_HEIGHT, Math.max(MIN_HEIGHT, value))); }
function move(event) {
  const start = drag;
  if (start?.pointerId !== event.pointerId) return;
  resize(start.height + (start.y - event.clientY) / window.innerHeight * 100);
}
function end(event) {
  if (drag?.pointerId !== event.pointerId) return;
  drag = undefined;
  if (event.currentTarget.hasPointerCapture(event.pointerId)) event.currentTarget.releasePointerCapture(event.pointerId);
}
</script>
<!-- Same ARIA separator markup as the original. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div class={css.resize} role="separator" tabindex="0" aria-label={label} aria-orientation="horizontal"
  aria-controls={panelId} aria-valuemin={MIN_HEIGHT} aria-valuemax={MAX_HEIGHT} aria-valuenow={Math.round(height)}
  onpointerdown={(event) => {
    if (event.button !== 0 || drag !== undefined) return;
    event.preventDefault();
    event.currentTarget.setPointerCapture(event.pointerId);
    drag = { pointerId: event.pointerId, y: event.clientY, height };
  }}
  onpointermove={move}
  onpointerup={(event) => { move(event); end(event); }}
  onpointercancel={end}
  onlostpointercapture={end}
  onkeydown={(event) => {
    const next = { ArrowUp: height + 5, ArrowDown: height - 5, Home: MIN_HEIGHT, End: MAX_HEIGHT }[event.key];
    if (next === undefined) return;
    event.preventDefault();
    resize(next);
  }}></div>
