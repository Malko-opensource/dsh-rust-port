<!-- session-panel-mount.test.js: a section body, row, or section action that renders what its registration says, as
     the original spec's React stand-ins return null, text, 0, or an element. With `rows`, an Environment section that
     renders its rows with a text fallback. -->
<script>
  import ForwardSlot from '../../../app/src/ForwardSlot.svelte';
  let { content, rows, renderSlot, presentation, dismissOverlay } = $props();
</script>
{#if rows}<ForwardSlot request={renderSlot(rows, { presentation, dismissOverlay }, { fallback: 'No configured rows' })} />{:else if content === 'text'}Text only{:else if content === 'zero'}{0}{:else if content === 'element'}<span></span>{:else if content === 'count'}<b>Count</b>{/if}
