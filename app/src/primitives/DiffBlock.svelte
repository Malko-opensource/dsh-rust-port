<script module lang="ts">
import { structuredLinePatch } from './line-patch.js';
import type { CodeToolbarLabels } from '../markdown/generated/CodeToolbarLabels.d.ts';

/** Output lines shown before the height cap collapses the middle. */
export const DEFAULT_DIFF_MAX_LINES = 16

/** One file change in the form DiffBlock renders. */
export interface DiffHunk {
  path: string
  oldText: string | null
  newText: string
}

export interface DiffBlockLabels extends CodeToolbarLabels {
  copy: string
  copied: string
  collapseAria: string
  expandAria: (hidden: number) => string
  collapse: string
  expand: (hidden: number) => string
}

export interface DiffBlockProps {
  diffs: DiffHunk[]
  labels: DiffBlockLabels
  maxLines?: number | undefined
  className?: string | undefined
}

interface DiffRow { kind: 'path' | 'del' | 'add' | 'context' | 'gap'; text: string }

/** Bound synchronous edit-graph search; one replacement consumes two edits. */
const MAX_DIFF_EDIT_LENGTH = 256

function contentLines(text: string): string[] {
  if (text === '') return []
  const body = text.endsWith('\n') ? text.slice(0, -1) : text
  return body.split('\n')
}

function localHunks(diff: DiffHunk): { lines: string[] }[] {
  const oldLines = contentLines(diff.oldText ?? '')
  const newLines = contentLines(diff.newText)
  const normalize = (lines: string[]): string => lines.map(line => `${line}\n`).join('')
  return structuredLinePatch(normalize(oldLines), normalize(newLines), { context: 3, maxEditLength: MAX_DIFF_EDIT_LENGTH })?.hunks
    ?? [{ lines: [...oldLines.map(line => `-${line}`), ...newLines.map(line => `+${line}`)] }]
}

/** Count displayed additions and deletions (same rule as the original diffTotals). */
export function diffTotals(diffs: DiffHunk[]): { added: number; removed: number } {
  let added = 0
  let removed = 0
  for (const diff of diffs) {
    for (const hunk of localHunks(diff)) {
      for (const line of hunk.lines) {
        if (line.startsWith('+')) added++
        if (line.startsWith('-')) removed++
      }
    }
  }
  return { added, removed }
}

function buildRows(diffs: DiffHunk[]): DiffRow[] {
  const rows: DiffRow[] = []
  let prevPath: string | undefined
  for (const diff of diffs) {
    if (diff.path !== prevPath) rows.push({ kind: 'path', text: diff.path })
    else rows.push({ kind: 'gap', text: '⋯' })
    prevPath = diff.path
    for (const [index, hunk] of localHunks(diff).entries()) {
      if (index > 0) rows.push({ kind: 'gap', text: '⋯' })
      for (const line of hunk.lines) {
        const kind = line.startsWith('-') ? 'del' : line.startsWith('+') ? 'add' : 'context'
        rows.push({ kind, text: line.slice(1) })
      }
    }
  }
  return rows
}

function copyText(rows: DiffRow[]): string {
  return rows.map((row) => {
    switch (row.kind) {
      case 'del': return `- ${row.text}`
      case 'add': return `+ ${row.text}`
      case 'context': return `  ${row.text}`
      default: return row.text
    }
  }).join('\n')
}
</script>
<script lang="ts">
// Port of packages/client/ui-primitives/src/client/DiffBlock.tsx (pinned 841f76d).
import clsx from 'clsx';
import cardCss from "../ported/packages/client/ui-primitives/src/client/CodeCard.module.css";
import css from "../ported/packages/client/ui-primitives/src/client/DiffBlock.module.css";
import { writeClipboard } from "../ported/packages/client/ui-primitives/src/client/clipboard.ts";
import FoldToggle from "../ported/packages/client/ui-primitives/src/client/FoldToggle.svelte";
import { languageForPath } from "../markdown/generated/code-language.js";
import { CodeToolbar } from "../markdown/generated/CodeToolbar.js";
import { element } from "../markdown/elements.svelte.js";
import Nodes from "../markdown/Nodes.svelte";
let { diffs, labels, maxLines = DEFAULT_DIFF_MAX_LINES, className } = $props();
const ROW_CLASS = { path: css.path, del: css.del, add: css.add, context: css.context, gap: css.gap };
let rows = $derived(buildRows(diffs));
let expanded = $state(false);
let copied = $state(false);
let wrapped = $state(false);
let language = $derived.by(() => {
  const first = diffs[0] === undefined ? undefined : languageForPath(diffs[0].path);
  return diffs.every(diff => languageForPath(diff.path) === first) ? first : undefined;
});
function onCopy() {
  if (copied) return;
  void writeClipboard(copyText(rows)).then((ok) => {
    if (!ok) return;
    copied = true;
    window.setTimeout(() => { copied = false; }, 1000);
  });
}
const onToggle = () => { expanded = !expanded; };
const onWrap = () => { wrapped = !wrapped; };
let hidden = $derived(rows.length - maxLines);
let capped = $derived(hidden > 0 && !expanded);
let headLines = $derived(Math.ceil(maxLines / 2));
let tailLines = $derived(maxLines - headLines);
let head = $derived(capped ? rows.slice(0, headLines) : rows);
let tail = $derived(capped ? rows.slice(rows.length - tailLines) : []);
let toolbar = $derived(element(CodeToolbar, { lang: language, labels, copyLabel: labels.copy, copiedLabel: labels.copied, copied, wrapped, onCopy, onWrap }));
</script>
{#if rows.length !== 0}<div class={clsx(cardCss.card, css.block, className)} data-diff="" data-code-wrap={String(wrapped)}><Nodes node={toolbar} /><div class={css.body}>{#each head as row}<div class={clsx(css.line, ROW_CLASS[row.kind])}>{row.text}</div>{/each}{#if hidden > 0}<FoldToggle className={css.expand} {expanded} {hidden} {labels} {onToggle} />{/if}{#each tail as row}<div class={clsx(css.line, ROW_CLASS[row.kind])}>{row.text}</div>{/each}</div></div>{/if}
