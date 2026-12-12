// Client copy of the display helpers in packages/experimental/timeline/src/periods.ts.
import { z } from 'zod';

const periodPolicy = z.array(z.number().positive().max(86400000)).min(1).max(5);

/** The period a saved report was generated for, from its recorded policy. */
export function savedPeriod(report) {
  try {
    const values = periodPolicy.parse(JSON.parse(report.policy));
    if (report.level >= values.length) return undefined;
    return values.slice(0, report.level + 1).reduce((period, factor) => Math.round(period * factor));
  } catch {
    return undefined;
  }
}

/** Each report level's period in milliseconds. */
export function reportPeriods(policy) {
  const periods = [policy.intervalMs];
  for (const factor of policy.rollupFactors) periods.push(Math.round((periods.at(-1) ?? policy.intervalMs) * factor));
  return periods;
}

export function formatPeriod(ms) {
  const [unit, size] = ms >= 86400000 ? ['d', 86400000] : ms >= 3600000 ? ['h', 3600000] : ms >= 60000 ? ['m', 60000] : ['s', 1000];
  return `${Number((ms / size).toFixed(2))}${unit}`;
}

export function formatDuration(ms) {
  const seconds = Math.max(0, Math.floor(ms / 1000));
  if (seconds < 60) return `${seconds}s`;
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m ${seconds % 60}s`;
  return `${Math.floor(seconds / 3600)}h ${Math.floor((seconds % 3600) / 60)}m`;
}

import { HISTORY_MS, MINUTE_MS } from '../../ported/packages/experimental/timeline/src/policy.ts';

/** Each report level must be reachable before its child reports expire. */
export function validReportPeriods(periods) {
  const base = periods[0];
  return base !== undefined && base <= 86400000 && periods.length <= 5 &&
    periods.every((period, index) => Number.isSafeInteger(period) && period >= MINUTE_MS && period <= HISTORY_MS && period > (periods[index - 1] ?? 0));
}
