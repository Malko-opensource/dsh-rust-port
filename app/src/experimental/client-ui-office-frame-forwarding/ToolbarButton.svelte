<!-- Port of client-ui-office-frame-forwarding/src/client/ToolbarButton.tsx: compact command buttons of the Office view. -->
<script module>
  import { IconChevronLeftOutlineRegular, IconChevronRightOutlineRegular, IconCloseOutlineRegular, IconPauseOutlineRegular, IconPlayOutlineRegular, IconRefreshOutlineRegular } from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  const icons = {
    play: IconPlayOutlineRegular, stop: IconCloseOutlineRegular, previous: IconChevronLeftOutlineRegular,
    next: IconChevronRightOutlineRegular, pause: IconPauseOutlineRegular, resume: IconPlayOutlineRegular,
    retry: IconRefreshOutlineRegular, reconnect: IconRefreshOutlineRegular,
  };
  const labeled = new Set(['play', 'stop', 'retry', 'reconnect']);
</script>
<script>
  import Button from '../../primitives/Button.svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import css from '../../ported/packages/experimental/client-ui-office-frame-forwarding/src/client/Editor.module.css';
  let { action, label, disabled, active, onClick } = $props();
  const Icon = $derived(icons[action]);
  const text = $derived(labeled.has(action));
  // React's onFocus/onBlur on the wrapper hear its button's focus (they bubble); Tooltip.svelte's anchor events use
  // focusin/focusout for the same reason, so the wrapper span takes them as they are.
</script>
{#snippet glyph()}<Icon size={16} />{/snippet}
<!-- React DOM does not call mouse handlers of a disabled button; the mousedown guard is attached only while enabled. -->
<Tooltip {label} side="bottom" portal>{#snippet children(attach, events)}<span class={css.toolAnchor} use:attach {...events({})}><Button size="sm" variant="ghost" className={text ? css.toolButton : css.toolButton + ' ' + css.iconButton} icon={glyph} {disabled} aria-label={label} aria-pressed={active} onMouseDown={disabled ? undefined : (event) => { event.preventDefault(); }} {onClick}>{text ? label : null}</Button></span>{/snippet}</Tooltip>
