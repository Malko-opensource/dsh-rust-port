<!-- Port of Lines in client-ui-forge/src/client/DiffFile.tsx: the hunks of one file with their collapsed and expanded
     unchanged lines, the line buttons and hover pluses that choose a range to comment on, the native text selection of
     one side, and the editors, saved comments, host threads and plugin annotations placed on the rows of their last
     line. -->
<script>
  import clsx from 'clsx';
  import { flushSync, untrack } from 'svelte';
  import Tooltip from '../../primitives/Tooltip.svelte';
  import { primaryClick } from '../../primitives/control-dom.js';
  import { languageForPath, useCodeHighlighter } from '../../primitives/code-highlighting.svelte.js';
  import { IconChevronDownOutlineRegular, IconChevronsUpDownOutlineRegular, IconChevronUpOutlineRegular, IconPlusOutlineRegular }
    from '../../ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { EXPAND_STEP, hidesLine, segmentsOf, splitRows } from '../../client-modules/packages/experimental/client-ui-forge/src/client/diff-rows.js';
  import { reviewMatches, selectReviewLines } from '../../client-modules/packages/experimental/client-ui-forge/src/client/review.js';
  import { codeSideAt, readCodeSelection } from './code-selection.js';
  import { createContextHighlight, oldSideLines, runKey, sideRun } from './highlight-context.svelte.js';
  import { covers, inAnyHunk, inHunks, lastLine, pairKind, pointerEnter, rangeKey, sameRange, SIGN, sideSpans, spanStyle } from './diff-file.js';
  import DiffAnnotation from './DiffAnnotation.svelte';
  import ReviewComposer from './ReviewComposer.svelte';
  import ReviewThread from './ReviewThread.svelte';
  import ThreadCard from './ThreadCard.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css';
  import reviewCss from '../../ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css';
  let { file, text, open, handlers, split, wrap, review, visible, comments, threads, folded, annotations, t } = $props();
  // The original's memos compare their inputs by identity; each input read through its own derived keeps a new object
  // around an unchanged value (a file with the same hunks) from recomputing what depends only on the value.
  const lines = $derived(typeof text === 'object' ? text : undefined);
  const hunks = $derived(file.hunks);
  const digest = $derived(file.digest);
  const language = $derived(languageForPath(file.path));
  const savedThreads = $derived(comments.threads);
  const columns = $derived(split && file.additions > 0 && file.deletions > 0);
  const singleSide = $derived(file.status === 'added' ? 'R' : file.status === 'deleted' ? 'L' : null);
  const numberWidth = $derived.by(() => {
    let maximum = Math.max(1, lines?.length ?? 0, (lines?.length ?? 0) + file.deletions - file.additions);
    for (const hunk of file.hunks) maximum = Math.max(maximum, hunk.oldStart + hunk.oldLines - 1, hunk.newStart + hunk.newLines - 1);
    return `calc(${Math.max(2, String(maximum).length)}ch + 12px)`;
  });
  const highlighting = useCodeHighlighter(() => language);
  const highlighter = $derived(highlighting.current);
  const foldLens = $derived(folded === undefined ? '' : folded.lens);
  let selection = $state.raw(null);
  // Mirrors `selection` for the release of a hover-plus drag, whose listener outlives the render that chose the range.
  let chosen = null;
  const select = (next) => {
    chosen = next;
    selection = next;
  };
  // Comments being written, in the order they opened; each keeps the range it opened with while new ranges are chosen.
  let editors = $state.raw([]);
  let root = null;
  let origin = null;
  // `add` is a gutter drag that began on a row's hover plus and opens the editor when the pointer is released.
  let dragging = null;
  let selecting = $state(false);
  let nativeSide = $state(null);
  function nativeSelection() {
    if (nativeSide === null || root === null || review === undefined) return;
    const selected = readCodeSelection(root, nativeSide);
    if (selected === undefined) {
      chosen = null;
      selection = null;
      nativeSide = null;
      return;
    }
    const comment = selectReviewLines(file, selected.side, selected.from, selected.to);
    const previous = chosen;
    const next = comment === undefined ? null
      : previous !== null && sameRange(previous.comment, comment) ? previous : { source: review.source, comment };
    chosen = next;
    selection = next;
  }
  // The original's listeners follow its `nativeSelection` callback, made again when the side, the review or the file changes.
  $effect(() => {
    if (nativeSide === null) return;
    void review;
    void file;
    const changed = () => { if (dragging === null) nativeSelection(); };
    document.addEventListener('selectionchange', changed);
    return () => { document.removeEventListener('selectionchange', changed); };
  });
  /** Open an editor for a range, or focus the one already open for it, and clear the selection for the next range. */
  function compose(target) {
    const opened = root?.querySelector(`[data-forge-comment="${rangeKey(target)}"] textarea`) ?? null;
    if (opened !== null) opened.focus();
    else editors = [...editors, target];
    const native = window.getSelection();
    if (root?.contains(native?.anchorNode ?? null) === true) native?.removeAllRanges();
    select(null);
    nativeSide = null;
    origin = null;
  }
  $effect(() => {
    if (nativeSide === null) return;
    const side = nativeSide;
    const copy = (event) => {
      if (root === null || event.clipboardData === null
        || event.target.closest?.('input, textarea, [contenteditable="true"]') != null) return;
      const selected = readCodeSelection(root, side);
      if (selected === undefined) return;
      event.preventDefault();
      event.clipboardData.setData('text/plain', selected.text);
    };
    document.addEventListener('copy', copy);
    return () => { document.removeEventListener('copy', copy); };
  });
  $effect(() => {
    if (!selecting) return;
    void review;
    void file;
    const finish = (event) => {
      if (dragging === 'text') nativeSelection();
      const release = dragging === 'add' && event.type === 'pointerup' ? chosen : null;
      dragging = null;
      selecting = false;
      if (release !== null) compose(release);
    };
    window.addEventListener('pointerup', finish);
    window.addEventListener('pointercancel', finish);
    return () => {
      window.removeEventListener('pointerup', finish);
      window.removeEventListener('pointercancel', finish);
    };
  });
  // A hunk that holds an open comment form or a comment saved in this browser stays drawn: folding it would move the form,
  // which loses its text, and show the saved comment as written on lines the diff no longer has.
  const foldHunks = $derived.by(() => {
    if (folded === undefined) return undefined;
    const holds = (index) => editors.some(item => inHunks(file, [index], item.comment.side, item.comment.endLine))
      || (review !== undefined && savedThreads.some(thread => reviewMatches(thread.selection, review.source, file)
        && inHunks(file, [index], thread.selection.comment.side, thread.selection.comment.endLine)));
    return new Set([...folded.hunks].filter(index => !holds(index)));
  });
  // Runs whose lines stay the same keep their tokens when the file's text arrives or another gap expands.
  const kept = $derived.by(() => {
    void file;
    void highlighter;
    return new Map();
  });
  const prepared = $derived(segmentsOf(file, lines, open, foldHunks).map((segment) => {
    if (segment.kind !== 'rows') return segment;
    const oldRun = sideRun(segment.rows, 'old');
    const newRun = sideRun(segment.rows, 'new');
    return {
      ...segment, oldRun, newRun,
      old: sideSpans(oldRun, file.digest, highlighter, kept), new: sideSpans(newRun, file.digest, highlighter, kept),
    };
  }));
  // Rows drawn after collapsed lines take the colors of the lines before them once the whole file is known, after they draw.
  const runs = $derived(prepared.flatMap(segment => segment.kind !== 'rows' ? []
    : [segment.oldRun, segment.newRun].filter(run => run !== undefined)));
  const sides = $derived(lines === undefined ? undefined : { new: lines, old: oldSideLines(lines, hunks) });
  const corrected = createContextHighlight(() => runs, () => sides, () => digest, () => highlighter, () => root, () => selecting);
  const spansOf = (spans, run) => run === undefined ? spans : corrected.current.get(runKey(file.digest, run)) ?? spans;
  const collapsed = $derived(prepared.some(segment => segment.kind === 'gap'));
  const grammar = $derived(language !== undefined);
  $effect(() => {
    if (text === undefined && collapsed && grammar) {
      const shown = file;
      const actions = handlers;
      untrack(() => { actions.readContext(shown); });
    }
  });
  // Returns whether the range was accepted; a range across hunks or outside them keeps the previous selection.
  function choose(side, line, extend) {
    /* v8 ignore next -- the line buttons and hover pluses that choose a range draw only with review actions */
    if (review === undefined) return false;
    const from = extend && origin?.side === side ? origin.line : line;
    const comment = selectReviewLines(file, side, from, line);
    if (comment === undefined) return false;
    if (!extend || origin?.side !== side) origin = { side, line };
    select({ source: review.source, comment });
    return true;
  }
  // A drag that began on a hover plus extends through every row with a line on its starting side, wherever the pointer crosses that row.
  function extendAdd(buttons, old, next) {
    const from = origin;
    if (dragging !== 'add' || buttons !== 1 || from === null) return;
    const line = from.side === 'L' ? old : next;
    if (line !== null) choose(from.side, line, true);
  }
  const selected = (side, line) => line !== null && selection !== null && covers(selection, side, line);
  // The browser paints a native text range itself; a gutter range and every open editor's range take the highlight.
  const marked = (side, line) => line !== null
    && ((selected(side, line) && nativeSide === null) || editors.some(item => covers(item, side, line)));
  const endsAt = (old, next) => selection !== null
    && (selection.comment.side === 'L' ? old : next) === selection.comment.endLine;
  const closeEditor = (item) => { editors = editors.filter(open => !sameRange(open.comment, item.comment)); };
  // The rows in order, as the original's render lists them: each a segment's row, a gap or fold, a row of side-by-side
  // comments, or an editor, saved comment, host thread or annotation placed by its last line. Keys are the original's.
  const rows = $derived.by(() => {
    const list = [];
    const unplacedEditors = new Set(editors);
    const remaining = new Set(savedThreads);
    // A host thread follows the row of its last line, or the collapsed unchanged lines that hold it.
    const unplaced = new Set(threads === undefined ? [] : threads.lines.map(item => ({ ...item, actions: threads.actions })));
    // Plugin annotations follow the host threads on the row of their last line, or the collapsed or folded lines that hold it.
    const unplacedNotes = new Set(annotations);
    const threadNode = item => ({ key: `thread-${item.thread.id}`, kind: 'thread', item });
    const annotationNode = item => ({ key: 'annotation-' + JSON.stringify([item.source, item.annotation.key]), kind: 'annotation', item });
    // The editors, the saved comments, then the host threads whose ranges end on this side's line.
    const commentsAt = (side, line) => {
      const nodes = [];
      if (line === null) return nodes;
      if (review !== undefined) {
        for (const item of unplacedEditors) {
          if (item.comment.side !== side || item.comment.endLine !== line) continue;
          nodes.push({ key: `comment-${rangeKey(item)}`, kind: 'editor', item });
          unplacedEditors.delete(item);
        }
        for (const thread of remaining) {
          const comment = thread.selection.comment;
          if (comment.side !== side || comment.endLine !== line || !reviewMatches(thread.selection, review.source, file)) continue;
          nodes.push({ key: `record-${thread.key}`, kind: 'record', thread, outdated: false });
          remaining.delete(thread);
        }
      }
      for (const item of unplaced) {
        if (item.place.side !== side || item.place.endLine !== line) continue;
        nodes.push(threadNode(item));
        unplaced.delete(item);
      }
      for (const item of unplacedNotes) {
        const at = lastLine(item);
        if (at.side !== side || at.line !== line) continue;
        nodes.push(annotationNode(item));
        unplacedNotes.delete(item);
      }
      return nodes;
    };
    for (const [at, segment] of prepared.entries()) {
      const oldSpans = segment.kind === 'rows' ? spansOf(segment.old, segment.oldRun) : undefined;
      const newSpans = segment.kind === 'rows' ? spansOf(segment.new, segment.newRun) : undefined;
      if (segment.kind === 'gap') {
        list.push({ key: `gap-${segment.index}`, kind: 'gap', segment });
        for (const item of unplaced) {
          if (!hidesLine(segment, item.place.side, item.place.endLine)) continue;
          list.push(threadNode(item));
          unplaced.delete(item);
        }
        for (const item of unplacedNotes) {
          const place = lastLine(item);
          if (!hidesLine(segment, place.side, place.line)) continue;
          list.push(annotationNode(item));
          unplacedNotes.delete(item);
        }
      } else if (segment.kind === 'folded') {
        list.push({ key: `folded-${segment.hunks.join(',')}`, kind: 'folded', segment });
        for (const item of unplaced) {
          if (!inHunks(file, segment.hunks, item.place.side, item.place.endLine)) continue;
          list.push(threadNode(item));
          unplaced.delete(item);
        }
        for (const item of unplacedNotes) {
          const place = lastLine(item);
          if (!inHunks(file, segment.hunks, place.side, place.line)) continue;
          list.push(annotationNode(item));
          unplacedNotes.delete(item);
        }
      } else if (columns) {
        for (const [index, pair] of splitRows(segment.rows).entries()) {
          list.push({ key: `${at}-${index}`, kind: 'pair', pair, oldSpans, newSpans });
          // Side by side, a row's comments sit in a row of two cells under its columns, each continuing its line's background.
          const left = commentsAt('L', pair.left?.no ?? null);
          const right = commentsAt('R', pair.right?.no ?? null);
          if (left.length > 0 || right.length > 0) list.push({ key: `notes-${at}-${index}`, kind: 'notes', pair, left, right });
        }
      } else {
        for (const [index, row] of segment.rows.entries()) {
          list.push({ key: `${at}-${index}`, kind: 'line', row, oldSpans, newSpans });
          list.push(...commentsAt('L', row.old), ...commentsAt('R', row.new));
        }
      }
    }
    if (review !== undefined) {
      // An editor whose last line no longer draws, after a refresh or a narrower choice of commits, follows the lines.
      for (const item of unplacedEditors) list.push({ key: `comment-${rangeKey(item)}`, kind: 'editor', item });
      for (const thread of remaining) list.push({ key: `record-${thread.key}`, kind: 'record', thread, outdated: true });
    }
    for (const item of unplaced) list.push(threadNode(item));
    for (const item of unplacedNotes) list.push(annotationNode(item));
    return list;
  });
  const capture = (event) => {
    if (event.button !== 0) return;
    const side = codeSideAt(event.currentTarget, event.target);
    if (side === undefined) return;
    if (!event.shiftKey || nativeSide !== side) window.getSelection()?.removeAllRanges();
    dragging = 'text';
    // The chosen column must allow selection before the browser starts its native text range.
    flushSync(() => {
      nativeSide = side;
      select(null);
      selecting = true;
    });
  };
  const attachRoot = (node) => {
    root = node;
    return () => { if (root === node) root = null; };
  };
</script>
{#snippet code(value, spans, old, next)}<span class={css.text} data-review-code="" data-old-line={old ?? undefined} data-new-line={next ?? undefined} data-diff-code={spans === undefined ? undefined : ''}>{#if spans === undefined}{#if value !== ''}{value}{/if}{:else}{#each spans as span}<span style={spanStyle(span.style)}>{span.text}</span>{/each}{/if}</span>{/snippet}
<!-- `hover` adds the mouse shortcut: a plus shown while a hovering pointer is over this side of the row. -->
{#snippet number(side, line, hover)}{#if line === null || review === undefined || !inAnyHunk(file, side, line)}<span class={css.number}>{#if line !== null}{line}{/if}</span>{:else}{@const plus = !selecting && selection !== null && selection.comment.side === side && selection.comment.endLine === line ? selection : null}<!-- svelte-ignore a11y_no_static_element_interactions --><span class={clsx(css.number, reviewCss.gutter)} data-review-side={side} onpointerover={pointerEnter((event) => { if (dragging === 'gutter' && origin?.side === side && event.buttons === 1) choose(side, line, true); })}><button type="button" class={reviewCss.line} aria-label={t('review.selectLine', { line: `${side}${line}` })} aria-pressed={selected(side, line)} onpointerdown={(event) => {
  if (event.button !== 0) return;
  event.preventDefault();
  window.getSelection()?.removeAllRanges();
  nativeSide = null;
  dragging = 'gutter';
  selecting = true;
  choose(side, line, event.shiftKey);
}} onclick={primaryClick((event) => {
  if (event.detail !== 0) return;
  window.getSelection()?.removeAllRanges();
  nativeSide = null;
  choose(side, line, event.shiftKey);
})}>{line}</button>{#if plus !== null}<Tooltip label={t('review.addComment')} portal delayMs={500}>{#snippet children(attach, events)}<button type="button" class={reviewCss.add} aria-label={t('review.addComment')} use:attach {...events({ onpointerdown: (event) => { event.preventDefault(); }, onclick: () => { compose(plus); } })}><IconPlusOutlineRegular size={14} /></button>{/snippet}</Tooltip>{/if}<!-- Keyboard and assistive technology reach the same editor through the line button and the labeled plus above. -->{#if hover && plus === null}<span class={reviewCss.hoverAdd} aria-hidden="true" data-review-add={`${side}${line}`} onpointerdown={(event) => {
  if (event.button !== 0) return;
  event.preventDefault();
  // A refused range keeps the previous selection, which the release must not open.
  if (!choose(side, line, event.shiftKey)) return;
  window.getSelection()?.removeAllRanges();
  nativeSide = null;
  dragging = 'add';
  selecting = true;
}}><IconPlusOutlineRegular size={14} /></span>{/if}</span>{/if}{/snippet}
{#snippet cell(value, spans, side)}{#if value === null}<span class={clsx(css.cell, css.empty)} data-diff-side={side}></span>{:else}<span class={clsx(css.cell, css[value.kind], marked(side, value.no) && reviewCss.selected)} data-diff-side={side}>{@render number(side, value.no, true)}{@render code(value.text, spans?.get(value.no), side === 'L' ? value.no : null, side === 'R' ? value.no : null)}</span>{/if}{/snippet}
{#snippet note(node)}{#if node.kind === 'editor'}<ReviewComposer selection={node.item} {visible} actions={review} close={() => { closeEditor(node.item); }} {t} />{:else if node.kind === 'record'}<ReviewThread thread={node.thread} actions={review} locked={comments.locked} outdated={node.outdated} {t} />{:else if node.kind === 'thread'}<ThreadCard thread={node.item.thread} place={node.item.place} actions={node.item.actions} {t} />{:else}<DiffAnnotation path={file.path} item={node.item} {handlers} />{/if}{/snippet}
{#snippet noteCell(value, nodes)}<div class={clsx(css.noteCell, css[value?.kind ?? 'empty'])}><span class={css.number}></span><div class={css.noteStack} data-forge-comments="">{#each nodes as node (node.key)}{@render note(node)}{/each}</div></div>{/snippet}
{#snippet step(segment, expansion, loading)}{@const name = t(expansion === 'down' ? 'diff.expandDown' : 'diff.expandUp', { count: String(EXPAND_STEP) })}<Tooltip label={name} side="bottom">{#snippet children(attach, events)}<button type="button" class={css.gapStep} aria-label={name} disabled={loading} data-forge-gap-step={expansion} use:attach {...events({ onclick: () => { handlers.expand(file, segment.index, expansion); } })}>{#if expansion === 'down'}<IconChevronDownOutlineRegular size={12} />{:else}<IconChevronUpOutlineRegular size={12} />{/if}</button>{/snippet}</Tooltip>{/snippet}
<!-- A gap of at most one step shows wholly on one click; a longer one shows a step down from the hunk above it or up from
     the hunk below it. The unknown lines after the last hunk show their first step once read. -->
{#snippet gapRow(segment)}{@const loading = text === 'loading'}{@const label = segment.count === null ? t('diff.unchangedRest') : t('diff.unchanged', { count: segment.count.toLocaleString('en-US') })}{#if segment.count === null || segment.count <= EXPAND_STEP}<button type="button" class={css.gap} disabled={loading} data-forge-diff-gap={segment.index} onclick={primaryClick(() => { handlers.expand(file, segment.index, segment.count === null ? 'down' : 'all'); })}><IconChevronsUpDownOutlineRegular size={12} />{label}</button>{:else}<div class={css.gapSteps} role="group" aria-label={label} data-forge-diff-gap={segment.index}>{#if segment.edge !== 'leading'}{@render step(segment, 'down', loading)}{/if}{#if segment.edge !== 'trailing'}{@render step(segment, 'up', loading)}{/if}<span>{label}</span></div>{/if}{/snippet}
{#snippet rowOf(row)}{#if row.kind === 'gap'}{@render gapRow(row.segment)}{:else if row.kind === 'folded'}<button type="button" class={clsx(css.gap, css.lensFold)} data-forge-lens-fold={row.segment.hunks.join(',')} onclick={primaryClick(() => { handlers.unfold(file.path); })}><IconChevronsUpDownOutlineRegular size={12} /><span class={css.lensFoldText}>{t('filterLens.folded', { count: String(row.segment.hunks.length), lens: foldLens })}</span><span class={css.lensFoldAction}>{t('filterLens.unfold')}</span></button>{:else if row.kind === 'pair'}<!-- svelte-ignore a11y_no_static_element_interactions --><div class={css.pair} data-diff-pair={pairKind(row.pair)} onpointerover={pointerEnter((event) => { extendAdd(event.buttons, row.pair.left?.no ?? null, row.pair.right?.no ?? null); })}>{@render cell(row.pair.left, row.oldSpans, 'L')}{@render cell(row.pair.right, row.newSpans, 'R')}</div>{:else if row.kind === 'notes'}<div class={css.notes} data-forge-notes="">{@render noteCell(row.pair.left, row.left)}{@render noteCell(row.pair.right, row.right)}</div>{:else if row.kind === 'line'}{@const line = row.row}{@const labeled = !selecting && endsAt(line.old, line.new)}<!-- svelte-ignore a11y_no_static_element_interactions --><div class={clsx(css.line, css[line.kind], (marked('L', line.old) || marked('R', line.new)) && reviewCss.selected)} data-diff-line={line.kind} onpointerover={pointerEnter((event) => { extendAdd(event.buttons, line.old, line.new); })}>{#if singleSide !== 'R'}{@render number('L', line.old, line.kind === 'del' && !labeled)}{/if}{#if singleSide !== 'L'}{@render number('R', line.new, line.kind !== 'del' && !labeled)}{/if}<span class={css.sign}>{SIGN[line.kind]}</span>{@render code(line.text, line.kind === 'del' ? row.oldSpans?.get(line.old) : row.newSpans?.get(line.new), line.old, line.new)}</div>{:else}{@render note(row)}{/if}{/snippet}
<div {@attach attachRoot} class={css.code} style:--forge-number-width={numberWidth} data-single-side={singleSide ?? undefined} data-split={columns ? '' : undefined} data-wrap={wrap ? '' : undefined} data-review={review === undefined ? undefined : ''} data-native-side={nativeSide ?? undefined} onpointerdowncapture={capture}>{#each rows as row (row.key)}{@render rowOf(row)}{/each}</div>
