<!-- Port of ReasoningRow (packages/client/ui-chat/src/client/chat/ReasoningRow.tsx:47-111): one assistant reasoning
     block, collapsed until the reader opens it. The collapsed summary is the first line (the latest completed
     paragraph's first line while streaming) without double-asterisk markers; the expanded body is the
     `conversation.chat.reasoning.body` slot with the original and display-ready text. `usePresentation` and
     `useDisclosure` are optional here: without them the Standard presentation (settled preview on) and a row-local
     open state apply. Without `renderSlot` (no Chat node host) the body is ReasoningContent with `labels`. -->
<script module>
  function firstLine(text) {
    const newline = text.indexOf('\n');
    return newline === -1 ? text : text.slice(0, newline);
  }
  function latestCompletedParagraphFirstLine(text) {
    let summary = '';
    let paragraphStart = 0;
    const separator = /\r?\n(?:[\t ]*\r?\n)+/g;
    while (true) {
      const nextParagraph = separator.exec(text);
      const paragraphEnd = nextParagraph === null ? text.length : nextParagraph.index + nextParagraph[0].indexOf('\n');
      const newline = text.indexOf('\n', paragraphStart);
      if (newline !== -1 && newline <= paragraphEnd) {
        const candidate = text.slice(paragraphStart, newline).trim();
        if (candidate !== '') summary = candidate;
      }
      if (nextParagraph === null) return summary;
      paragraphStart = nextParagraph.index + nextParagraph[0].length;
    }
  }
  const STANDARD = {settledReasoningPreview:true};
</script>
<script>
  import {untrack} from 'svelte';
  import DisclosureRow from '../primitives/DisclosureRow.svelte';
  import {useDisclosure as localDisclosure} from './disclosure.svelte.js';
  import TextShimmer from '../primitives/TextShimmer.svelte';
  import ForwardSlot from '../ForwardSlot.svelte';
  import ReasoningContent from './ReasoningContent.svelte';
  import {IconThinkOutlineRegular} from '../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import {reasoningText} from '../ported/packages/client/ui-chat/src/client/reasoning-text.ts';
  import a11yCss from '../ported/packages/client/ui-chat/src/client/chat/accessibility.module.css';
  import css from '../ported/packages/client/ui-chat/src/client/chat/ReasoningRow.module.css';

  let {text: rawText, running, textInteractionSource = false, usePresentation, useDisclosure, renderSlot, t, labels} = $props();
  // useDisclosure is a hook: one call per row, when the row is created.
  const disclosure = untrack(() => (useDisclosure ?? localDisclosure)());
  const expanded = $derived(disclosure.expanded);
  const text = $derived(reasoningText(rawText));
  const hidden = $derived(text !== rawText && text.trim() === '');
  const summary = $derived((running ? latestCompletedParagraphFirstLine(text) : firstLine(text)).replaceAll('**', ''));
  const preview = $derived(usePresentation
    ? usePresentation(policy => !expanded && summary !== '' && (running || policy.settledReasoningPreview))
    : !expanded && summary !== '' && (running || STANDARD.settledReasoningPreview));
</script>
{#snippet icon()}<IconThinkOutlineRegular size={14} />{/snippet}
{#snippet collapsedContent()}<span class={css.separator} data-shimmer-decoration="true" aria-hidden="true"></span><span class={css.summary}
  data-streaming={running || undefined}><span class={css.summaryText}><TextShimmer children={summary} /></span></span>{/snippet}
{#snippet content()}<div class={css.thinkBody} data-text-interaction-source={textInteractionSource && !running ? '' : undefined}>{#if renderSlot}<ForwardSlot
  request={renderSlot('conversation.chat.reasoning.body', {rawText, text, running})} />{:else}<ReasoningContent {text} {running} {labels} {t}
  />{/if}</div>{/snippet}
{#if !hidden}<div class={css.root} data-variant="think" data-state={running ? 'running' : 'ok'} data-expanded={expanded || undefined}
  data-preview={preview || undefined}>{#if running}<span class={a11yCss.visuallyHidden}>{t('row.running')}</span>{/if}<DisclosureRow
  rowClassName={css.row} leadingClassName={css.leading} titleClassName={css.title} {icon} title={t('message.think')} {running}
  open={expanded} expandable expandOnRowClick onToggle={disclosure.toggle} {collapsedContent} children={expanded ? content : undefined}
  /></div>{/if}
