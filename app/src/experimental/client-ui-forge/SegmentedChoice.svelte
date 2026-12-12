<!-- Port of SegmentedChoice in client-ui-forge/src/client/ReviewControls.tsx: a radio group whose segments share its width. -->
<script>
  import Tooltip from '../../primitives/Tooltip.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewControls.module.css';
  let { segments, value, choose, label, sizing = 'equal', counted = true } = $props();
  let group;
  const enabled = $derived(segments.filter(segment => segment.disabledTip === null).map(segment => segment.value));
  const move = (event) => {
    const at = enabled.indexOf(value);
    let next;
    switch (event.key) {
      case 'ArrowLeft': case 'ArrowUp': next = enabled[(at + enabled.length - 1) % enabled.length]; break;
      case 'ArrowRight': case 'ArrowDown': next = enabled[(at + 1) % enabled.length]; break;
      case 'Home': next = enabled[0]; break;
      case 'End': next = enabled.at(-1); break;
      default: return;
    }
    event.preventDefault();
    event.stopPropagation();
    if (next === undefined) return;
    choose(next);
    group?.querySelector(`[data-segment="${next}"]`)?.focus();
  };
  const tipOf = (segment) => segment.disabledTip ?? (counted || segment.count === null ? null : `${segment.label} ${String(segment.count)}`);
</script>
<!-- Every segment keeps its Tooltip, disabled without hover text, so showing or hiding the counts keeps the button mounted and the focus on it. -->
<div bind:this={group} role="radiogroup" aria-label={label} class={css.segmented} data-sizing={sizing}>{#each segments as segment (segment.value)}{@const tip = tipOf(segment)}<Tooltip label={tip ?? segment.label} side="bottom" delayMs={500} disabled={tip === null}>{#snippet children(attach, events)}<button type="button" role="radio" class={css.segment} aria-checked={value === segment.value} disabled={segment.disabledTip !== null} tabindex={value === segment.value ? 0 : -1} data-segment={segment.value} onkeydown={move} use:attach {...events({ onclick: () => { choose(segment.value); } })}><span class={css.segmentLabel}>{segment.label}</span><span class={counted ? css.count : css.hiddenCount}>{segment.count ?? ''}</span></button>{/snippet}</Tooltip>{/each}</div>
