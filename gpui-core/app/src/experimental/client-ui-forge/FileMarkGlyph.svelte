<!-- Port of FileMarkGlyph in client-ui-forge/src/client/glyphs.tsx: a decorative mark of a file header. -->
<script>
  let { mark } = $props();
</script>
<svg width={16} height={16} viewBox="0 0 16 16" fill="none" stroke="currentColor" stroke-width={1} aria-hidden="true" data-forge-file-mark={mark}>{#if mark === 'unstage'}<path vector-effect="non-scaling-stroke" d="M2 8H14" />{:else if mark === 'restore'}<g stroke-linecap="round" stroke-linejoin="round"><path vector-effect="non-scaling-stroke" d="M5.5 2.5L2.5 5.5L5.5 8.5" /><path vector-effect="non-scaling-stroke" d="M2.5 5.5H9.5A4 4 0 0 1 9.5 13.5H6" /></g>{:else if mark === 'unviewed'}<circle vector-effect="non-scaling-stroke" cx="8" cy="8" r="6.5" />{/if}</svg>
