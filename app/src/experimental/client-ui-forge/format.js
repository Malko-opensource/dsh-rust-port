// Port of client-ui-forge/src/client/format.ts: localized durations and relative times shown on change request cards.
import { relativeTime } from '../../ported/packages/client/ui-primitives/src/client/relative-time.ts';

/** Format an elapsed time as hours and minutes, minutes and seconds, or seconds. */
export function formatDuration(ms, t) {
  const total = Math.round(ms / 1000);
  const hours = Math.floor(total / 3600);
  const minutes = Math.floor(total % 3600 / 60);
  const seconds = total % 60;
  if (hours > 0) return t('duration.hours', { hours, minutes });
  if (minutes > 0) return t('duration.minutes', { minutes, seconds });
  return t('duration.seconds', { seconds });
}

/** Format how long ago an ISO 8601 time was, or undefined when it does not parse. */
export function formatAgo(iso, now, t) {
  const at = Date.parse(iso);
  if (!Number.isFinite(at)) return undefined;
  const { unit, n } = relativeTime(at, now);
  return t(`time.${unit}`, { n });
}

/** Format how long ago an ISO time was in the compact form a one-line list row shows, or undefined. */
export function formatShortAgo(iso, now, t) {
  const at = Date.parse(iso);
  if (!Number.isFinite(at)) return undefined;
  const { unit, n } = relativeTime(at, now);
  return t(`time.short.${unit}`, { n });
}
