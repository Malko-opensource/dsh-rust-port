// The device's time zone for the schedule UI. The original reads it on every render (TaskManagerPage, TaskEditorFields,
// RuleZoneRow), so a zone change shows at the next render, which the relative clock's refresh guarantees on a mounted
// Tasks page or task detail. The port reads one shared sample instead, taken when a reader initializes and again on each
// relative-clock refresh, so its derivations recompute only when the zone has changed.

/** @returns {string} the runtime's current IANA time zone. */
const sample = () => Intl.DateTimeFormat().resolvedOptions().timeZone;

let zone = $state(sample());

/** @returns {string} the device's time zone as last sampled; reading it in a derivation tracks later samples. */
export function systemTimeZone() {
  return zone;
}

/** Sample the device's time zone again (a component initializing, a relative-clock refresh). */
export function resampleSystemTimeZone() {
  zone = sample();
}
