<script module lang="ts">
/** Optional whole-quote removal control supplied by an editable owner. */
export interface QuotePreviewRemoval {
  /** Localized accessible name for the removal button. */
  readonly label: string
  /** Remove the complete owning quote node. */
  readonly onRemove: () => void
}
/** Owner-supplied readable form of a quote whose exact text is long structured content. */
export interface QuoteSummary {
  readonly label: string
  readonly title: string
  readonly detail?: string | undefined
  readonly body: string
}
/** Presentation inputs for one compact quote excerpt. */
export interface QuotePreviewProps {
  readonly text: string
  readonly summary?: QuoteSummary | undefined
  readonly removal?: QuotePreviewRemoval | undefined
}
</script>
<script lang="ts">
import { primaryClick } from './control-dom.js';
import { IconCloseOutlineRegular } from "../ported/packages/client/ui-primitives/src/client/icons/index.ts";
import css from "../ported/packages/client/ui-primitives/src/client/QuotePreview.module.css";
import QuoteMarkIcon from "../projected-ui/packages/client/ui-primitives/src/client/QuotePreview/QuoteMarkIcon.svelte";
import HoverCard from './HoverCard.svelte';
/** One width-capped quote preview shared by editable drafts and sent messages, with a full-text or summary popover. */
let { text, summary, removal } = $props();
function remove(event) {
  event.preventDefault();
  event.stopPropagation();
  removal?.onRemove();
}
</script>
{#snippet preview()}<span class={css.quote} data-quote-preview="" data-removable={removal === undefined ? undefined : ''}>{#if removal === undefined}<span class={css.marker} aria-hidden="true"><QuoteMarkIcon className={css.quoteMark} /></span>{:else}<button type="button" class={css.remove} aria-label={removal.label} onpointerdown={event => { event.preventDefault(); event.stopPropagation(); }} onkeydown={event => { event.stopPropagation(); }} onclick={primaryClick(remove)}><QuoteMarkIcon className={css.quoteMark} /><IconCloseOutlineRegular size={12} className={css.closeMark} /></button>{/if}<span class={css.source} data-quote-preview-text="">{#if summary === undefined}{text}{:else}<span aria-hidden="true">{summary.label}</span><span class={css.visuallyHidden}>{summary.detail === undefined ? summary.title : `${summary.title} ${summary.detail}`}</span>{' '}<span class={css.inlineBody}>{summary.body}</span>{/if}</span></span>{/snippet}
{#snippet popover()}{#if summary === undefined}<span class={css.popoverText} data-quote-popover="" aria-hidden="true">{text}</span>{:else}<span class={css.summary} data-quote-popover="" aria-hidden="true"><span class={css.summaryTitle}>{summary.title}</span>{#if summary.detail !== undefined}<span class={css.summaryDetail}>{summary.detail}</span>{/if}<span class={css.summaryBody}>{summary.body}</span></span>{/if}{/snippet}
<HoverCard inline grouped fitContent openDelayMs={0} anchor={preview} content={popover} />
