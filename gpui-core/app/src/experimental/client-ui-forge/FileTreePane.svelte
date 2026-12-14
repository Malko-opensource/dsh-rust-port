<!-- Port of client-ui-forge/src/client/FileTreePane.tsx: resizable file navigation beside the diff. -->
<script module>
  const MIN_WIDTH = 200;
  const MAX_WIDTH = 600;
  const DIFF_MIN_WIDTH = 320;
</script>
<script>
  import clsx from 'clsx';
  import ChangedFiles from './ChangedFiles.svelte';
  import changesCss from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/FileTreePane.module.css';
  let { position, id, least = 0, onWidth, ...props } = $props();
  let pane;
  let drag = null;
  let width = $state(240);
  let maximum = $state(MAX_WIDTH);
  // Runs after mount, once bind:this has set the pane (the original's layout effect with no dependencies).
  $effect(() => {
    const parent = pane?.parentElement;
    if (parent === undefined || parent === null) return;
    const measure = () => {
      const available = parent.clientWidth;
      // A retained tab has no measurable width while its session or pane is hidden.
      if (available === 0) return;
      maximum = Math.max(MIN_WIDTH, Math.min(MAX_WIDTH, available - DIFF_MIN_WIDTH));
    };
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(parent);
    return () => { observer.disconnect(); };
  });
  const floor = $derived(Math.max(MIN_WIDTH, least));
  const top = $derived(Math.max(floor, maximum));
  const shown = $derived(Math.max(floor, Math.min(width, top)));
  $effect.pre(() => { onWidth(shown); });
  const direction = $derived(position === 'left' ? 1 : -1);
  const resize = (next) => { width = Math.round(Math.max(floor, Math.min(top, next))); };
</script>
<!-- A focusable separator is the resize widget (role=separator with aria-valuenow), as in the original. -->
<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<div bind:this={pane} class={clsx(css.pane, changesCss.treePane)} data-position={position} hidden={position === 'hidden'} style="width: {shown}px"><div class={css.resize} role="separator" tabindex="0" aria-label={props.t('diff.resizeFileTree')} aria-orientation="vertical" aria-controls={id} aria-valuemin={floor} aria-valuemax={top} aria-valuenow={shown} onpointerdown={(event) => {
  if (event.button !== 0) return;
  event.preventDefault();
  event.currentTarget.setPointerCapture(event.pointerId);
  drag = { pointer: event.pointerId, x: event.clientX, width: shown };
}} onpointermove={(event) => {
  const active = drag;
  if (active?.pointer === event.pointerId) resize(active.width + direction * (event.clientX - active.x));
}} onpointerup={(event) => {
  const active = drag;
  if (active?.pointer !== event.pointerId) return;
  resize(active.width + direction * (event.clientX - active.x));
  drag = null;
  event.currentTarget.releasePointerCapture(event.pointerId);
}} onpointercancel={() => { drag = null; }} onlostpointercapture={() => { drag = null; }} onkeydown={(event) => {
  if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
  event.preventDefault();
  resize(event.key === 'Home' ? floor : event.key === 'End' ? top : shown + direction * (event.key === 'ArrowRight' ? 20 : -20));
}}></div><nav {id} class={css.navigation} aria-label={props.t('diff.allFiles', { count: props.files.length })}><ChangedFiles {...props} /></nav></div>
