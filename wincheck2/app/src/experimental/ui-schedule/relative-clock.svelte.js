// Port of packages/client/ui-schedule/src/client/relative-clock.ts @ 841f76d: the reference clock of the relative
// "time remaining" text, as a rune module (the original's useRelativeClock hook). Each refresh also samples the
// device's time zone again (system-zone.svelte.js), which the original reads on the render the refresh causes.

import { resampleSystemTimeZone } from './system-zone.svelte.js';

/**
 * Refresh period for relative-time text. The text names whole seconds, minutes, hours, or days, so a half-minute
 * period keeps it correct to its own granularity without re-rendering a mounted page on every frame.
 */
export const RELATIVE_CLOCK_PERIOD_MS = 30_000;

/** Longest delay a timer holds, about 24.8 days; a longer delay fires at once. */
const TIMER_LIMIT_MS = 2 ** 31 - 1;

/**
 * Current epoch milliseconds, re-sampled on a fixed period: the shared clock of the mounted task page and its detail.
 * A state that ends between two periods, such as the delivery floor that holds Run now, passes its end as `wakeAt` so
 * the clock samples it then instead of up to one period late. Call it while a component initializes.
 * @param {() => number} [periodMs] - refresh period; defaults to RELATIVE_CLOCK_PERIOD_MS.
 * @param {() => number | undefined} [wakeAt] - epoch milliseconds of one extra sample; an instant already past samples
 *   at once, and an instant beyond the timer limit is left to the period.
 * @returns {{ readonly current: number }} epoch milliseconds, updated once per period and at `wakeAt`.
 */
export function createRelativeClock(periodMs = () => RELATIVE_CLOCK_PERIOD_MS, wakeAt = () => undefined) {
  let now = $state(Date.now());
  $effect(() => {
    const timer = setInterval(() => { now = Date.now(); resampleSystemTimeZone(); }, periodMs());
    return () => { clearInterval(timer); };
  });
  $effect(() => {
    const wake = wakeAt();
    if (wake === undefined || wake - Date.now() > TIMER_LIMIT_MS) return;
    // Date.now() can read slightly behind the timer's own clock, so the sample is never earlier than `wakeAt`.
    const timer = setTimeout(() => { now = Math.max(Date.now(), wake); resampleSystemTimeZone(); }, Math.max(0, wake - Date.now()));
    return () => { clearTimeout(timer); };
  });
  return { get current() { return now; } };
}
