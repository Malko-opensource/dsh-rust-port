<script module lang="ts">
/** Shared 24px process row: tertiary text and icons, secondary on hover. */
export interface DisclosureRowProps {
  /** Snippet or text. */
  icon: unknown
  title: string
  open: boolean
  expandable: boolean
  onToggle: () => void
  /** Animate the complete header while its owning operation is running. */
  running?: boolean | undefined
  /** Makes the title row the disclosure target; with an accessory, it shrinks to its content width. */
  expandOnRowClick?: boolean | undefined
  /** Replaces the collapsed icon with a chevron while the row is hovered. */
  previewChevron?: boolean | undefined
  /** Keeps `collapsedContent` inline while open. */
  keepContentWhenOpen?: boolean | undefined
  collapsedContent?: unknown
  /** Independent action beside the title, outside the disclosure target and shimmer. */
  headerAccessory?: unknown
  children?: unknown
  className?: string | undefined
  rowClassName?: string | undefined
  /** Sizing class for the header text area, beside the leading icon. */
  contentClassName?: string | undefined
  /** Layout class shared by the header text and its decorative copy. */
  contentLayoutClassName?: string | undefined
  leadingClassName?: string | undefined
  chevronClassName?: string | undefined
  titleClassName?: string | undefined
}
</script>
<script lang="ts">
import { primaryClick } from './control-dom.js';
import clsx from 'clsx';
import { IconChevronDownOutlineRegular, IconChevronUpOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/DisclosureRow.module.css";
import Content from './Content.svelte';
import TextShimmer from './TextShimmer.svelte';
let { icon, title, open, expandable, onToggle, running = false, expandOnRowClick = false, previewChevron, keepContentWhenOpen = false,
  collapsedContent, headerAccessory, children, className, rowClassName, contentClassName, contentLayoutClassName, leadingClassName,
  chevronClassName, titleClassName } = $props();
// React default: previewChevron = expandable.
let chevronPreview = $derived(previewChevron === undefined ? expandable : previewChevron);
let rowExpands = $derived(expandable && expandOnRowClick);
function toggleFromLeading(event) {
  event.stopPropagation();
  onToggle();
}
function toggleFromKeyboard(event) {
  if (!rowExpands || (event.key !== 'Enter' && event.key !== ' ')) return;
  event.preventDefault();
  onToggle();
}
// React passes `headerAccessory` through `!!`; an empty string is absent there too.
let hasAccessory = $derived(!!headerAccessory);
</script>
{#snippet leading()}{#if open}<IconChevronUpOutlineRegular className={chevronClassName} />{:else if chevronPreview}<span class={css.iconIdle}><Content node={icon} /></span><IconChevronDownOutlineRegular className={clsx(chevronClassName, css.chevronHover)} />{:else}<Content node={icon} />{/if}{/snippet}
{#snippet header()}<TextShimmer className={clsx(css.title, titleClassName)} children={title} />{#if keepContentWhenOpen || !open}<Content node={collapsedContent} />{/if}{/snippet}
<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
<div class={clsx(css.root, className)} data-open={open || undefined}><div class={css.header} data-disclosure-header="true" data-has-accessory={hasAccessory || undefined}><div class={clsx(css.row, rowClassName)} data-disclosure-row="true" data-expandable={rowExpands || undefined} role={rowExpands ? 'button' : undefined} tabindex={rowExpands ? 0 : undefined} aria-expanded={rowExpands ? open : undefined} onclick={primaryClick(rowExpands ? onToggle : undefined)} onkeydown={rowExpands ? toggleFromKeyboard : undefined}>{#if expandable && !rowExpands}<button type="button" class={clsx(css.leading, leadingClassName)} aria-label={title} aria-expanded={open} onclick={primaryClick(toggleFromLeading)}>{@render leading()}</button>{:else}<span class={clsx(css.leading, leadingClassName)}>{@render leading()}</span>{/if}<TextShimmer active={running} className={contentClassName} contentClassName={contentLayoutClassName} children={header} /></div><Content node={headerAccessory} /></div>{#if open}<Content node={children} />{/if}</div>
