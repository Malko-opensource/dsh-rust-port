<!-- Port of client-ui-forge/src/client/FileLabel.tsx: a changed file's name, then its directory, with the path in a tooltip. -->
<script module>
  /** Characters at the end of a name or directory that stay whole while its start shortens. */
  const KEPT_END = 12;
  /** Shortest start worth shortening. */
  const MIN_START = 4;
  /** Hover delay before the complete path shows. */
  const TOOLTIP_DELAY_MS = 500;
  function partsOf(text) {
    const characters = Array.from(text);
    if (characters.length <= KEPT_END + MIN_START) return { start: text, end: '' };
    return { start: characters.slice(0, -KEPT_END).join(''), end: characters.slice(-KEPT_END).join('') };
  }
</script>
<script>
  import clsx from 'clsx';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { pathPartsOf } from '../../ported/packages/util/workspace-path/src/index.ts';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/FileLabel.module.css';
  let { path, tooltip, className } = $props();
  const parts = $derived(pathPartsOf(path));
  const folder = $derived(parts.directory.replace(/[/\\]$/, ''));
  const name = $derived(partsOf(parts.name));
  const dir = $derived(partsOf(folder));
</script>
{#snippet shortened(text, className)}<span class={clsx(css.shortened, className)}><span class={css.head}>{text.start}</span>{#if text.end !== ''}<span class={css.tail}>{text.end}</span>{/if}</span>{/snippet}
<Tooltip label={tooltip ?? path} side="bottom" portal delayMs={TOOLTIP_DELAY_MS} maxWidth={360}>{#snippet children(attach, events)}<span class={clsx(css.label, className)} data-forge-file-label="" use:attach {...events({})}><span class={css.parts} aria-hidden="true">{@render shortened(name, css.name)}{#if folder !== ''}{@render shortened(dir, css.directory)}{/if}</span><span class={css.visuallyHidden}>{path}</span></span>{/snippet}</Tooltip>
