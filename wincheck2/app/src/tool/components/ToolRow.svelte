<!-- Port of ToolRow (packages/client/ui-tool/src/client/tool/components/ToolRow.tsx): one localized tool summary and
     its lazily mounted result card. Preparation retains the icon, title, and optional tool-name summary without
     disclosure. Card props (askQuestion, terminal, diff, read, image, search, web, details) are mutually exclusive and
     replace the text sections; `image` renders through the Tool-owned `tool.call.images` slot (`renderSlot` and
     `loadImage` from the owning toolview). `useDisclosure` is a hook: one call per row, when the row is created. -->
<script module>
  /**
   * Name a row state for the visually hidden label beside color-only running and settlement cues.
   * @param state - row lifecycle state.
   * @param t - conversation-namespace translator.
   * @returns the localized state, or null for a successful call.
   */
  export function stateStatus(state, t) {
    switch (state) {
      case 'preparing': return t('row.preparing');
      case 'running': return t('row.running');
      case 'error': return t('row.failed');
      case 'stopped': return t('row.stopped');
      default: return null;
    }
  }
</script>
<script>
  import {untrack} from 'svelte';
  import clsx from 'clsx';
  import CodeBlock from '../../primitives/CodeBlock.svelte';
  import DiffBlock, {diffTotals} from '../../primitives/DiffBlock.svelte';
  import DisclosureRow from '../../primitives/DisclosureRow.svelte';
  import InspectButton from '../../primitives/InspectButton.svelte';
  import ReadBlock from '../../markdown/ReadBlock.svelte';
  import SearchBlock from '../../primitives/SearchBlock.svelte';
  import TerminalBlock from '../../primitives/TerminalBlock.svelte';
  import TextShimmer from '../../primitives/TextShimmer.svelte';
  import WebBlock from '../../primitives/WebBlock.svelte';
  import ForwardSlot from '../../ForwardSlot.svelte';
  import {nativeControlProps} from '../../primitives/control-dom.js';
  import {CHAT_DIFF_MAX_LINES} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/diff-card-model.js';
  import {CHAT_READ_MAX_LINES} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/read-card-model.js';
  import {CHAT_SEARCH_MAX_LINES} from '../../client-modules/packages/client/ui-tool/src/client/tool/models/search-card-model.js';
  import {localizeTerminalCardModel, terminalBlockLabels, terminalExitLabel}
    from '../../client-modules/packages/client/ui-tool/src/client/tool/models/terminal-card-model.js';
  import {codeToolbarLabels, diffBlockLabels, readBlockLabels, searchBlockLabels, webBlockLabels}
    from '../../client-modules/packages/client/ui-tool/src/client/tool/models/primitive-labels.js';
  import {FILE_TARGET_MOVE, FILE_TARGET_SEPARATOR, formatToolBody}
    from '../../client-modules/packages/client/ui-tool/src/client/tool/models/tool-call-model.js';
  import AskQuestionCard from './AskQuestionCard.svelte';
  import ToolDetails from './ToolDetails.svelte';
  import ExitCodeBadge from './ExitCodeBadge.svelte';
  import css from '../../ported/packages/client/ui-tool/src/client/tool/components/ToolRow.module.css';

  let {
    t, variant, toolName, icon, title, summary, summarySuffix, bodyRaw, output, askQuestion, errorSummary, terminal, diff, read,
    image, renderSlot, loadImage, search, web, details, state, filePath, filePathLine, onOpenFile,
    fileContextMenuProps, urlContextMenuProps, fileTargets, fileTargetContextMenuProps, href, inspect, useDisclosure,
  } = $props();
  const disclosure = untrack(() => useDisclosure());
  const expanded = $derived(disclosure.expanded);
  const toggleExpand = () => disclosure.toggle();
  const terminalLabels = $derived(terminalBlockLabels(t));
  const diffLabels = $derived(diffBlockLabels(t));
  const readLabels = $derived(readBlockLabels(t));
  const searchLabels = $derived(searchBlockLabels(t));
  const webLabels = $derived(webBlockLabels(t));
  const terminalBody = $derived(terminal === undefined || terminal === null ? null : localizeTerminalCardModel(terminal, t));
  const diffBody = $derived(diff ?? null);
  const readBody = $derived(read ?? null);
  const imageBody = $derived(image !== undefined && image !== null && renderSlot !== undefined && loadImage !== undefined
    ? image : null);
  const searchBody = $derived(search ?? null);
  const webBody = $derived(web ?? null);
  const askQuestionBody = $derived(askQuestion ?? null);
  const detailsBody = $derived(details ?? null);
  const inputRaw = $derived(bodyRaw ?? null);
  const outputText = $derived(output ?? null);
  const card = $derived(askQuestionBody ?? terminalBody ?? diffBody ?? readBody ?? imageBody ?? searchBody ?? webBody ?? detailsBody);
  const expandable = $derived(state !== 'preparing' && (inputRaw !== null || outputText !== null || card !== null));
  const open = $derived(expanded && expandable);
  const bodyText = $derived(open && card === null && inputRaw !== null ? formatToolBody(variant, inputRaw) : null);
  const status = $derived(stateStatus(state, t));
  const running = $derived(state === 'running' || state === 'preparing');
  const normalSummary = $derived(terminalBody?.description ?? (open ? detailsBody?.expandedSummary ?? summary : summary));
  const exitLabel = $derived(terminalExitLabel(terminal, t));
  // Generic failures retain their first result line; command exits keep their description.
  const failureLine = $derived(state === 'error' && exitLabel === null ? errorSummary ?? normalSummary : null);
  const summaryText = $derived(failureLine ?? normalSummary);
  // Diff totals remain visible after the optional summary suffix.
  const diffStat = $derived(diffBody === null ? null : diffTotals(diffBody.card.diffs));
  const settledWithCue = $derived(state === 'error' || state === 'stopped');
  const suffix = $derived(settledWithCue ? null : summarySuffix ?? null);
  const totals = $derived(settledWithCue ? null : diffStat);
  const openFile = $derived(filePath !== undefined && onOpenFile !== undefined && !settledWithCue
    ? event => {
      event.stopPropagation();
      if (filePathLine === undefined) onOpenFile(filePath);
      else onOpenFile(filePath, {line:filePathLine});
    }
    : undefined);
  const linkHref = $derived(settledWithCue ? undefined : href);
  // Per-file links appear only on a successful result: TextShimmer accepts no buttons, so running and failed rows
  // keep the plain summary text.
  const openTarget = $derived(state === 'ok' && fileTargets?.some(target => target.filePath !== undefined) === true
    ? onOpenFile : undefined);
  // Keep Enter/Space on the focused path or URL link from bubbling to the row's keydown handler, which would
  // preventDefault() the key and toggle expand instead of activating the link — the keyboard analogue of the click
  // handlers' stopPropagation. Enter activates both links and Space activates the path button; Space on a URL link
  // does nothing.
  const summaryLinkKeyDown = event => {
    if (event.key === 'Enter' || event.key === ' ') event.stopPropagation();
  };
  // The code variant's program renders through CodeBlock (shiki), so only its output joins the IN/OUT card; every
  // other variant's input does too.
  const cardBody = $derived(variant === 'code' ? null : bodyText);
  /** Keep a summary link click from toggling the row; the browser still follows the link. */
  const stopLinkClick = event => { event.stopPropagation(); };
  const menuProps = props => nativeControlProps(props ?? {});
</script>
{#snippet fileTargetLink(label, path)}
  {@const contextMenuProps = fileTargetContextMenuProps?.(path)}
  <button type="button" class={css.fileTargetLink} {...menuProps(contextMenuProps)} onclick={event => {
    event.stopPropagation();
    openTarget(path);
  }} onkeydown={event => {
    summaryLinkKeyDown(event);
    contextMenuProps?.onKeyDown?.(event);
  }}>{label}</button>
{/snippet}
{#snippet diffStatText()}<span class={css.diffAdded}>{`+${totals.added}`}</span>{' '}<span class={css.diffRemoved}>{`-${totals.removed}`}</span>{/snippet}
{#snippet collapsedContent()}<span class={css.sep} data-shimmer-decoration="true" aria-hidden="true"></span>{#if exitLabel === null && fileTargets !== undefined && openTarget !== undefined}<span
  class={css.fileLinks}>{#each fileTargets as target, index (target.id)}{#if index > 0}{FILE_TARGET_SEPARATOR}{/if}{#if target.from !== undefined}{`${target.from}${FILE_TARGET_MOVE}`}{/if}{#if target.filePath === undefined}{target.label}{:else}{@render fileTargetLink(target.label, target.filePath)}{/if}{/each}</span>{:else if exitLabel === null && openFile !== undefined}<button
  type="button" class={css.fileLink} {...menuProps(fileContextMenuProps)} onclick={openFile} onkeydown={event => {
    summaryLinkKeyDown(event);
    fileContextMenuProps?.onKeyDown?.(event);
  }}><TextShimmer children={summaryText} /></button>{:else if exitLabel === null && linkHref !== undefined}<a class={css.fileLink} href={linkHref}
  {...menuProps(urlContextMenuProps)} target="_blank" rel="noopener noreferrer" onclick={stopLinkClick} onkeydown={event => {
    summaryLinkKeyDown(event);
    urlContextMenuProps?.onKeyDown?.(event);
  }}><TextShimmer children={summaryText} /></a>{:else}<span class={clsx(css.summary, exitLabel === null && state === 'error' && css.errorSummary,
  exitLabel === null && state === 'stopped' && css.stoppedSummary)}><TextShimmer children={summaryText} /></span>{/if}{#if exitLabel !== null}<ExitCodeBadge
  label={exitLabel} />{/if}{#if suffix !== null}<TextShimmer className={css.summarySuffix} children={suffix} />{/if}{#if totals !== null}<TextShimmer
  className={clsx(css.summarySuffix, css.diffStat)} children={diffStatText} />{/if}{/snippet}
{#snippet ioOutput(error)}<div class={css.ioSection}><span class={css.ioLabel}>{t('row.output')}</span><span class={css.ioText}
  data-error={error}>{outputText}</span></div>{/snippet}
{#snippet expandedContent()}<div class={clsx(css.bodyWrap, detailsBody !== null && css.detailsBodyWrap)}>{#if askQuestionBody !== null}<AskQuestionCard
  card={askQuestionBody} />{:else if terminalBody !== null}<TerminalBlock {...terminalBody.card} maxLines={Infinity} labels={terminalLabels}
  className={css.terminalBody} />{:else if diffBody !== null}<DiffBlock {...diffBody.card} labels={diffLabels} maxLines={CHAT_DIFF_MAX_LINES}
  className={css.diffBody} />{#if state === 'error' && outputText !== null}<div class={css.ioCard}>{@render ioOutput('true')}</div>{/if}{:else if readBody !== null}<ReadBlock
  {...readBody} labels={readLabels} maxLines={CHAT_READ_MAX_LINES} className={css.readBody} />{:else if imageBody !== null}<!--
  Gallery, then the full path and each attached image's size. These come from the image card model, never from the
  row's flattened output, which JSON.stringifies the image block. They stay visible when the attachment slot renders
  nothing. --><div class={css.imageBody}>{#if renderSlot !== undefined && loadImage !== undefined}<ForwardSlot request={renderSlot('tool.call.images',
  {images:imageBody.images, loadImage, align:'start'})} />{/if}<div class={css.imageMeta}><div>{imageBody.path}</div>{#each imageBody.images as {attachment}}<div>{attachment.originalDimensions === undefined
  ? t('row.imageSize', {width:attachment.width, height:attachment.height, bytes:attachment.bytes})
  : t('row.imageSizeDownscaled', {width:attachment.width, height:attachment.height, originalWidth:attachment.originalDimensions.width,
    originalHeight:attachment.originalDimensions.height, bytes:attachment.bytes})}</div>{/each}</div>{#if imageBody.extraText !== null}<div
  class={css.imageExtra}>{imageBody.extraText}</div>{/if}</div>{:else if searchBody !== null}<SearchBlock {...searchBody.card} labels={searchLabels}
  maxLines={CHAT_SEARCH_MAX_LINES} className={css.searchBody} />{#if searchBody.recovery !== undefined}<!-- A capped search's recovery locator
  lives only in the result text; show it below the card so the dropped rows survive. --><div class={css.searchRecovery}>{searchBody.recovery}</div>{/if}{:else if webBody !== null}<WebBlock
  {...webBody} labels={webLabels} className={css.webBody} />{:else if detailsBody !== null}<ToolDetails model={detailsBody} hasInspect={inspect !== undefined}
  {t} {onOpenFile} />{:else}{#if variant === 'code' && bodyText !== null}<div class={css.bodyScroll}><CodeBlock code={bodyText} lang="typescript"
  copyLabel={t('copy')} copiedLabel={t('copied')} toolbarLabels={codeToolbarLabels(t)} className={css.codeBody} /></div>{/if}{#if cardBody !== null || outputText !== null}<div
  class={css.ioCard}>{#if cardBody !== null}<div class={css.ioSection}><span class={css.ioLabel}>{t('row.input')}</span><span
  class={css.ioText}>{cardBody}</span></div>{/if}{#if cardBody !== null && outputText !== null}<span class={css.ioDivider}
  aria-hidden="true"></span>{/if}{#if outputText !== null}{@render ioOutput(state === 'error' ? 'true' : undefined)}{/if}</div>{/if}{/if}{#if inspect !== undefined}<InspectButton
  label={t('row.inspect')} onClick={inspect} className={detailsBody !== null ? css.detailsInspect : undefined} />{/if}</div>{/snippet}
<div class={css.root} data-inspect-scope="true" data-variant={variant} data-tool={toolName} data-state={state}>{#if status !== null}<span
  class={css.visuallyHidden}>{status}</span>{/if}<DisclosureRow rowClassName={css.row} leadingClassName={css.leading} titleClassName={css.title}
  {icon} {title} {running} {open} {expandable} expandOnRowClick keepContentWhenOpen onToggle={toggleExpand}
  collapsedContent={summaryText !== '' ? collapsedContent : false} children={open ? expandedContent : undefined} /></div>
