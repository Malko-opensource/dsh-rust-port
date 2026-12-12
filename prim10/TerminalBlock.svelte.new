<script module lang="ts">
/** Output lines shown before the height cap collapses the middle. */
export const DEFAULT_TERMINAL_MAX_LINES = 16

/** Localized display copy for the terminal surface (see the original TerminalBlock.tsx for each field). */
export interface TerminalBlockLabels {
  commandLine: (line: number) => string
  signal: (signal: string) => string
  exitCode: (exitCode: number) => string
  noExitCode: string
  running: string
  failed: string
  done: string
  copy: string
  copied: string
  noOutput: string
  collapseAria: string
  collapse: string
  expandAria: (hidden: number) => string
  expand: (hidden: number) => string
}

export interface TerminalBlockProps {
  command: string
  cwd?: string | undefined
  home?: string | undefined
  output?: string | undefined
  exitCode?: number | null | undefined
  signal?: string | undefined
  running?: boolean | undefined
  background?: boolean | undefined
  maxLines?: number | undefined
  copyText?: string | undefined
  runStateDot?: boolean | undefined
  className?: string | undefined
  labels: TerminalBlockLabels
}

function promptLabel(cwd: string, home: string | undefined): string {
  const trimmed = cwd.replace(/[/\\]+$/, '')
  if (home !== undefined && trimmed === home.replace(/[/\\]+$/, '')) return '~'
  const segment = trimmed.split(/[/\\]/).pop()
  return segment === undefined || segment === '' ? cwd : segment
}

function statusText(exitCode: number | null | undefined, signal: string | undefined, labels: TerminalBlockLabels): string | undefined {
  if (signal !== undefined) return labels.signal(signal)
  if (exitCode === null) return labels.noExitCode
  if (exitCode !== undefined && exitCode !== 0) return labels.exitCode(exitCode)
  return undefined
}

function runState(running: boolean, exitCode: number | null | undefined, signal: string | undefined, labels: TerminalBlockLabels) {
  if (running) return { state: 'ongoing', label: labels.running }
  if (statusText(exitCode, signal, labels) !== undefined) return { state: 'error', label: labels.failed }
  return { state: 'done', label: labels.done }
}
</script>
<script lang="ts">
// Port of packages/client/ui-primitives/src/client/TerminalBlock.tsx (pinned 841f76d).
import clsx from 'clsx';
import css from "../ported/packages/client/ui-primitives/src/client/TerminalBlock.module.css";
import { headTailCap } from "../ported/packages/client/ui-primitives/src/client/head-tail-cap.ts";
import { useClipboardCopy } from "../transcript-actions/use-clipboard-copy.svelte.js";
import { nativeControlProps, primaryClick } from "./control-dom.js";
import { parseAnsiLines } from './ansi.js';
import CommandText from './CommandText.svelte';
import Pill from './Pill.svelte';
import StateDot from './StateDot.svelte';
let { command, cwd, home, output, exitCode, signal, running = false, background = false, maxLines = DEFAULT_TERMINAL_MAX_LINES,
  copyText, runStateDot = true, className, labels } = $props();
let text = $derived(output ?? '');
// A trailing newline (judged on parsed lines) terminates output; it is not an extra blank line.
let lines = $derived.by(() => {
  const parsed = parseAnsiLines(text);
  const last = parsed[parsed.length - 1];
  const terminated = parsed.length > 1 && last !== undefined && last.every(span => span.text === '');
  return terminated ? parsed.slice(0, -1) : parsed;
});
let expanded = $state(false);
const clipboard = useClipboardCopy(() => copyText ?? text);
const onToggle = () => { expanded = !expanded; };
let status = $derived(background ? undefined : statusText(exitCode, signal, labels));
let run = $derived(runState(running, exitCode, signal, labels));
let showState = $derived(runStateDot && (!background || running));
let commandLines = $derived((command.endsWith('\n') ? command.slice(0, -1) : command).split('\n'));
let empty = $derived(lines.every(line => line.every(span => span.text.trim() === '')));
let cap = $derived(headTailCap(lines.length, maxLines, expanded));
let body = $derived(!background && (!running || !empty));
const spanStyle = style => nativeControlProps({ style }).style;
</script>
{#snippet renderLine(line)}<div class={css.line}>{#each line as span}{#if span.style === undefined}{span.text}{:else}<span style={spanStyle(span.style)}>{span.text}</span>{/if}{/each}</div>{/snippet}
<div class={clsx(css.block, className)} data-terminal="" data-running={running ? '' : undefined} data-body={body ? '' : undefined}><div class={css.header} data-terminal-banner=""><div class={css.prompt}>{#if showState}<span class={css.runStateLabel} data-terminal-state-label="">{run.label}</span>{/if}{#each commandLines as line, index}<div class={css.promptLine}>{#if index === 0 && showState}<StateDot state={run.state} className={css.runState} />{/if}<span class={css.cwd} data-terminal-prompt="">{index > 0 || cwd === undefined ? '$' : promptLabel(cwd, home)}</span><CommandText className={css.command} text={line} label={labels.commandLine(index + 1)} /></div>{/each}</div>{#if status !== undefined}<Pill className={css.status} children={status} />{/if}{#if copyText !== undefined || (!background && !running && !empty)}<button type="button" class={css.copyButton} onclick={primaryClick(clipboard.onCopy)}>{clipboard.copied ? labels.copied : labels.copy}</button>{/if}</div>{#if body}{#if empty}<div class={css.empty}>{labels.noOutput}</div>{:else}<div class={css.output} data-terminal-output="">{#each (cap.capped ? lines.slice(0, cap.headLines) : lines) as line}{@render renderLine(line)}{/each}{#if cap.hidden > 0}<button type="button" class={css.expand} aria-expanded={expanded} aria-label={expanded ? labels.collapseAria : labels.expandAria(cap.hidden)} onclick={primaryClick(onToggle)}>{expanded ? labels.collapse : labels.expand(cap.hidden)}</button>{/if}{#if cap.capped}{#each lines.slice(lines.length - cap.tailLines) as line}{@render renderLine(line)}{/each}{/if}</div>{/if}{/if}</div>
