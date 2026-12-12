<script module lang="ts">
/** Result rows shown before the height cap collapses the middle. */
export const DEFAULT_SEARCH_MAX_LINES = 16

export interface SearchBlockLineMatch { lineNumber: number; line: string }
export interface SearchFileGroup { path: string; matches: SearchBlockLineMatch[] }
export interface SearchBlockLabels {
  pathsSummary: (shown: number, total: number, truncated: boolean) => string
  matchesSummary: (shown: number, total: number, files: number, truncated: boolean) => string
  copy: string
  copied: string
  noResults: string
  collapseAria: string
  expandAria: (hidden: number) => string
  collapse: string
  expand: (hidden: number) => string
}
interface SearchBlockCommon {
  labels: SearchBlockLabels
  truncated: boolean
  total: number
  maxLines?: number | undefined
  className?: string | undefined
}
export interface SearchMatchesBlockProps extends SearchBlockCommon { kind: 'matches'; files: SearchFileGroup[] }
export interface SearchPathsBlockProps extends SearchBlockCommon { kind: 'paths'; paths: string[] }
export type SearchBlockProps = SearchMatchesBlockProps | SearchPathsBlockProps

function copyText(props: SearchBlockProps): string {
  if (props.kind === 'paths') return props.paths.join('\n')
  return props.files
    .map(file => [file.path, ...file.matches.map(m => `${m.lineNumber}: ${m.line}`)].join('\n'))
    .join('\n\n')
}

function shownCount(props: SearchBlockProps): number {
  return props.kind === 'paths' ? props.paths.length : props.files.reduce((sum, file) => sum + file.matches.length, 0)
}

function summaryText(props: SearchBlockProps, shown: number, truncated: boolean, total: number): string {
  return props.kind === 'paths'
    ? props.labels.pathsSummary(shown, total, truncated)
    : props.labels.matchesSummary(shown, total, props.files.length, truncated)
}

function toRows(props: SearchBlockProps, collapsed: ReadonlySet<number>) {
  if (props.kind === 'paths') return props.paths.map(path => ({ type: 'path', path }))
  const rows = []
  props.files.forEach((file, index) => {
    const isCollapsed = collapsed.has(index)
    rows.push({ type: 'file', path: file.path, count: file.matches.length, index, collapsed: isCollapsed })
    if (isCollapsed) return
    for (const match of file.matches) {
      rows.push({ type: 'match', lineNumber: match.lineNumber, line: match.line, key: `${index}:${match.lineNumber}`, fileIndex: index })
    }
  })
  return rows
}
</script>
<script lang="ts">
import { primaryClick } from './control-dom.js';
// Port of packages/client/ui-primitives/src/client/SearchBlock.tsx (pinned 841f76d). The props object stays whole
// (kind-discriminated), as in the original.
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/SearchBlock.module.css";
import { headTailCap } from "../ported/packages/client/ui-primitives/src/client/head-tail-cap.ts";
import { useClipboardCopy } from "../transcript-actions/use-clipboard-copy.svelte.js";
let props = $props();
let maxLines = $derived(props.maxLines ?? DEFAULT_SEARCH_MAX_LINES);
let expanded = $state(false);
let collapsed = $state.raw(new Set());
let rows = $derived(toRows(props, collapsed));
let shown = $derived(shownCount(props));
let empty = $derived(rows.length === 0);
const clipboard = useClipboardCopy(() => copyText(props));
const onToggle = () => { expanded = !expanded; };
function toggleFile(index) {
  const next = new Set(collapsed);
  if (next.has(index)) next.delete(index);
  else next.add(index);
  collapsed = next;
}
let cap = $derived(headTailCap(rows.length, maxLines, expanded));
let head = $derived(cap.capped ? rows.slice(0, cap.headLines) : rows);
let naturalTail = $derived(cap.capped ? rows.slice(rows.length - cap.tailLines) : []);
// Restore the owning file header at the top of a tail that starts inside a file's matches.
let tailHeader = $derived.by(() => {
  const tailLead = naturalTail[0];
  return tailLead?.type === 'match' && !head.some(row => row.type === 'file' && row.index === tailLead.fileIndex)
    ? rows.find(row => row.type === 'file' && row.index === tailLead.fileIndex)
    : undefined;
});
let tail = $derived(tailHeader === undefined ? naturalTail : naturalTail.slice(1));
</script>
{#snippet renderRow(row)}<div>{#if row.type === 'path'}<div class={css.line}>{row.path}</div>{:else if row.type === 'match'}<div class={css.line}><span class={css.lineNumber}>{`${row.lineNumber}: `}</span>{row.line}</div>{:else}<button type="button" class={css.fileHeader} aria-expanded={!row.collapsed} onclick={primaryClick(() => { toggleFile(row.index); })}><span class={css.filePath}>{row.path}</span><span class={css.fileCount}>{row.count}</span></button>{/if}</div>{/snippet}
<div class={clsx(css.block, props.className)} data-search={props.kind}><div class={css.header}><span class={css.summary}>{summaryText(props, shown, props.truncated, props.total)}</span>{#if !empty}<button type="button" class={css.copyButton} onclick={primaryClick(clipboard.onCopy)}>{clipboard.copied ? props.labels.copied : props.labels.copy}</button>{/if}</div>{#if empty}<div class={css.empty}>{props.labels.noResults}</div>{:else}<div class={css.body}>{#each head as row}{@render renderRow(row)}{/each}{#if cap.hidden > 0}<button type="button" class={css.expand} aria-expanded={expanded} aria-label={expanded ? props.labels.collapseAria : props.labels.expandAria(cap.hidden)} onclick={primaryClick(onToggle)}>{expanded ? props.labels.collapse : props.labels.expand(cap.hidden)}</button>{/if}{#if tailHeader !== undefined}{@render renderRow(tailHeader)}{/if}{#each tail as row}{@render renderRow(row)}{/each}</div>{/if}</div>
