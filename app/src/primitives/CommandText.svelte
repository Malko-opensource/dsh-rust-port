<script module lang="ts">
/** Display text and owner-localized identification for a command scrollport. */
export interface CommandTextProps {
  /** Original command or formatted command arguments, without truncation. */
  text: string
  /** Accessible name while the text can scroll horizontally. */
  label: string
  /** Owner typography and positioning. */
  className?: string | undefined
}
</script>
<script lang="ts">
// Port of packages/client/ui-primitives/src/client/CommandText.tsx (pinned 841f76d).
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/CommandText.module.css";
let { text, label, className } = $props();
let element = $state(null);
let overflow = $state(false);
// React: useLayoutEffect keyed on [text], which runs after the new text is committed. $effect runs after this
// component's DOM update (before the browser paints), so the measurement sees the new text.
$effect(() => {
  void text;
  const node = element;
  if (node === null) return undefined;
  const measure = () => { overflow = node.scrollWidth > node.clientWidth; };
  measure();
  const observer = typeof ResizeObserver === 'undefined' ? undefined : new ResizeObserver(measure);
  observer?.observe(node);
  const fonts = 'fonts' in node.ownerDocument ? node.ownerDocument.fonts : undefined;
  fonts?.addEventListener('loadingdone', measure);
  return () => {
    observer?.disconnect();
    fonts?.removeEventListener('loadingdone', measure);
  };
});
</script>
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<span bind:this={element} class={clsx(css.text, className)} data-command-text="true" tabindex={overflow ? 0 : undefined} role={overflow ? 'group' : undefined} aria-label={overflow ? label : undefined}>{text}</span>
