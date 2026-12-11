// Primitive components the liveshare port uses that app/src/primitives/ does not (yet) provide.
// SegmentedControl: the Svelte port of ui-primitives' SegmentedControl that app/src/statistics already carries
// (same props: id, value, options, onChange, label, disabled, className). Swap this line once a shared
// primitives/SegmentedControl.svelte exists.
export { default as SegmentedControl } from '../../statistics/SegmentedControl.svelte';
