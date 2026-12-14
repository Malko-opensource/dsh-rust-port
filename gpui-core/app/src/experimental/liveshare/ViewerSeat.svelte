<script module>
/** Rank at which the viewer's seats register into the composer's single slots (viewer-seat.tsx). */
export const VIEWER_SEAT_PRIORITY = -10;
</script>
<script>
// Port of ViewerSeat (viewer-seat.tsx): one fact about the shared Session, as a label or, when not
// read-only, as the control the same fact would be chosen with.
import css from '../../ported/packages/experimental/liveshare/src/client/viewer-seat.module.css';
let { kind, value, title, note, readOnly, select } = $props();
</script>
{#if readOnly}
<span class={css.seat} aria-disabled="true" {title} data-liveshare-viewer-seat={kind}><span class={css.value}>{value}</span><span class={css.note}>{note}</span></span>
{:else}
<button type="button" class={css.seat} {title} onclick={select} data-liveshare-viewer-seat={kind}><span class={css.value}>{value}</span><span class={css.note}>{note}</span></button>
{/if}
