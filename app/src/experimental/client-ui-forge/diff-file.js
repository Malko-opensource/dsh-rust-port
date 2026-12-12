// Helpers of the DiffFile port (client-ui-forge/src/client/DiffFile.tsx), as the original defines them beside its
// components: comment ranges, annotation grouping, hunk membership, run highlighting, and React's pointer enter.
import { nativeControlProps } from '../../primitives/control-dom.js';
import { runKey } from './highlight-context.svelte.js';

/** Dictionary keys of a file write's tooltip and accessible name. */
export const WRITE_COPY = {
  stage: { tip: 'diff.stageFile', name: 'diff.stageFileAria' },
  unstage: { tip: 'diff.unstageFile', name: 'diff.unstageFileAria' },
  restore: { tip: 'diff.restoreFile', name: 'diff.restoreFileAria' },
};

/** The sign column of each row kind. */
export const SIGN = { add: '+', del: '-', context: '' };

/**
 * Highlight one side of a run of rows as one fragment, so tokens spanning lines keep their state. The tokens are kept by
 * the change and the run's lines in `kept`, which the caller replaces with the file or the highlighter.
 */
export function sideSpans(run, change, highlighter, kept) {
  if (run === undefined) return new Map();
  const key = runKey(change, run);
  const known = kept.get(key);
  if (known !== undefined) return known;
  const highlighted = highlighter(run.texts.join('\n'));
  if (highlighted === undefined) return undefined;
  // Shiki omits a final empty token row, so a final empty line gets no tokens.
  const spans = new Map(run.texts.map((_text, index) => [run.first + index, highlighted[index] ?? []]));
  kept.set(key, spans);
  return spans;
}

/** Whether two comments cover the same lines of the same side. */
export function sameRange(a, b) {
  return a.side === b.side && a.startLine === b.startLine && a.endLine === b.endLine;
}

/** Whether a selection covers one line of a side. */
export function covers(item, side, line) {
  return item.comment.side === side && line >= item.comment.startLine && line <= item.comment.endLine;
}

/** The editor key of a range, such as `R3-4`. */
export function rangeKey(item) {
  return `${item.comment.side}${item.comment.startLine}-${item.comment.endLine}`;
}

const NO_ANNOTATIONS = { lines: [], file: [], outdated: [], hidden: 0 };

/** Group the first `limit` annotations of a file by where they show; none show while the limit is unknown. */
export function groupAnnotations(file, items, limit) {
  if (items === undefined || items.length === 0 || limit === undefined) return NO_ANNOTATIONS;
  const lines = [];
  const whole = [];
  const outdated = [];
  for (const item of items.slice(0, limit)) {
    const { place, digest } = item.annotation;
    if (digest !== undefined && digest !== file.digest) outdated.push(item);
    else if (place === 'file') whole.push(item);
    else lines.push(item);
  }
  return { lines, file: whole, outdated, hidden: Math.max(0, items.length - limit) };
}

/** Whether a line of one side falls in one of the hunks. */
export function inHunks(file, hunks, side, line) {
  return hunks.some((index) => {
    const hunk = file.hunks[index];
    /* v8 ignore next -- folded indexes name hunks of the file */
    if (hunk === undefined) return false;
    const start = side === 'L' ? hunk.oldStart : hunk.newStart;
    return line >= start && line < start + (side === 'L' ? hunk.oldLines : hunk.newLines);
  });
}

/** Whether a line of one side falls in any hunk of the file, which gives it a line button. */
export function inAnyHunk(file, side, line) {
  return file.hunks.some((hunk) => {
    const start = side === 'L' ? hunk.oldStart : hunk.newStart;
    return line >= start && line < start + (side === 'L' ? hunk.oldLines : hunk.newLines);
  });
}

/** The line an annotation ends on; only line annotations reach the lines. */
export function lastLine(item) {
  const place = item.annotation.place;
  /* v8 ignore next -- only line annotations reach the lines */
  if (place === 'file') return { side: 'R', line: 0 };
  return { side: place.side, line: place.endLine };
}

/** Whether a side-by-side row repeats an unchanged line or shows a change. */
export function pairKind(pair) {
  return pair.left !== null && pair.left.kind === 'context' ? 'context' : 'change';
}

/** Whether a file's body draws its hunks line by line rather than a note or a collapsed strip. */
export function drawsLines(file, large, revealed) {
  return !file.binary && !file.oversized && file.hunks.length > 0 && (!large || revealed);
}

/** The inline style of a highlighted token (a React style object). */
export const spanStyle = style => nativeControlProps({ style }).style;

/**
 * React's onPointerEnter as a `pointerover` handler: React derives enter from the over and out events, entering every
 * element that holds the target and not the element the pointer came from (none for an over event without one), so a
 * dispatched pointerover enters as a browser's pointer does.
 * @param {(event: PointerEvent) => void} handler - the enter handler.
 */
export function pointerEnter(handler) {
  return function (event) {
    const related = event.relatedTarget;
    if (related instanceof Node && event.currentTarget.contains(related)) return;
    handler.call(this, event);
  };
}
