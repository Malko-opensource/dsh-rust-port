// Port of packages/experimental/timeline/src/client/TimeScale.ts: one linear wall-clock axis shared by every report
// column. d3-time is the original's dependency (3.1.0); the integrator adds it to the product at integration.
import { timeTicks } from 'd3-time';
import { HISTORY_MS, MINUTE_MS } from '../../ported/packages/experimental/timeline/src/policy.ts';

export class TimeScale {
  #anchor;
  #start;
  /** Full pixel height of the visible history window. */
  height;

  constructor(anchor, pixelsPerHour) {
    this.#anchor = anchor;
    this.#start = anchor - HISTORY_MS;
    this.height = (HISTORY_MS / 3600000) * pixelsPerHour;
  }

  #clampTime(time) {
    return Math.max(this.#start, Math.min(this.#anchor, time));
  }

  /** Map a wall clock timestamp to the shared vertical axis. */
  position(time) {
    return this.height * (1 - (this.#clampTime(time) - this.#start) / HISTORY_MS);
  }

  /** Map a vertical offset back to wall clock time. */
  time(position) {
    const fraction = position / this.height;
    // Keep the interpolation order so rounding at calendar tick boundaries stays stable.
    return this.#clampTime(this.#anchor * (1 - fraction) + this.#start * fraction);
  }

  /** Visible calendar ticks at minute resolution, at least `spacing * 0.65` pixels apart, newest first. */
  ticks(top, height, spacing) {
    let previous = -Infinity;
    return timeTicks(new Date(this.time(top)), new Date(this.time(top + height)), Math.max(1, height / spacing))
      .filter(value => Number(value) % MINUTE_MS === 0)
      .sort((a, b) => Number(b) - Number(a))
      .filter((value) => {
        const position = this.position(Number(value));
        if (position - previous < spacing * 0.65) return false;
        previous = position;
        return true;
      });
  }
}
