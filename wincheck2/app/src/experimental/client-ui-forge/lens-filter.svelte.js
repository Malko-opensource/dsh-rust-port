// Port of client-ui-forge/src/client/lens-filter.ts: a changes view's filter lens, the request to the Host, its progress
// and result, and which hunks it folds. `useLensRun` becomes `createLensRun`, called during component initialization
// with a getter of its input.
import { untrack } from 'svelte';
import { remoteErrorOf } from '../../gateway/protocol/index.js';
import { rendered } from '../shared/rendered.svelte.js';

const IDLE = { kind: 'idle' };
const NO_RESULTS = new Map();

/** Names one lens at one registered version, so a lens registered again at another version is asked again. */
function lensKeyOf(lens) {
  return `${lens.id}\u0000${lens.version}`;
}

/**
 * Ask the Host for the chosen lens whenever the shown source or files, the lens or its version, or the attempt change,
 * keeping the results of every lens asked for the same source and files. A view that becomes hidden stops its request;
 * a result already known is not asked for again.
 * @param {() => {visible: boolean, lens: object | null, source: object | null, version: string | null, attempt: number,
 *   open: Function}} input - the view's lens, files, and stream opener.
 * @returns {{readonly current: {run: object, resultOf: Function}}} the run and the known results, as the last flush shows
 *   them (rendered.svelte.js).
 */
export function createLensRun(input) {
  let kept = $state.raw({ scope: null, files: new Map() });
  let run = $state.raw(null);
  // One derived per value the original effect lists: a new input object with equal values asks nothing again.
  const visible = $derived(input().visible);
  const lens = $derived(input().lens);
  const source = $derived(input().source);
  const version = $derived(input().version);
  const attempt = $derived(input().attempt);
  const open = $derived(input().open);
  // Results hold for one source at one version of its files: equal files of another scope have other old sides.
  const scope = $derived(source === null || version === null ? null : `${JSON.stringify(source)}\u0000${version}`);
  const results = $derived(kept.scope === scope ? kept.files : NO_RESULTS);
  const lensId = $derived(lens?.id ?? null);
  const lensKey = $derived(lens === null ? null : lensKeyOf(lens));
  const key = $derived(lensKey === null || scope === null ? null : `${scope}\u0000${lensKey}\u0000${attempt}`);
  const known = $derived(lensKey === null ? undefined : results.get(lensKey));
  $effect(() => {
    const shown = visible, asked = key, id = lensId, entry = lensKey, within = scope, from = source, at = version;
    const answered = known, opener = open;
    if (!shown || asked === null || id === null || entry === null || from === null || at === null) return;
    if (answered !== undefined) return;
    const controller = new AbortController();
    const stream = untrack(() => opener({ source: from, version: at, lens: id }, controller.signal));
    run = { key: asked, run: { kind: 'running', done: null, total: null } };
    void (async () => {
      try {
        for await (const frame of stream) {
          if (controller.signal.aborted) return;
          if (frame.kind === 'progress') {
            run = { key: asked, run: { kind: 'running', done: frame.done, total: frame.total } };
            continue;
          }
          const previous = untrack(() => kept);
          kept = { scope: within, files: new Map(previous.scope === within ? previous.files : []).set(entry, frame.files) };
          return;
        }
        if (!controller.signal.aborted) run = { key: asked, run: { kind: 'failed', code: 'forgePanel/lens-interrupted', message: '' } };
      } catch (error) {
        if (controller.signal.aborted) return;
        const failure = remoteErrorOf(error);
        run = { key: asked, run: {
          kind: 'failed', code: failure?.code ?? 'forgePanel/lens-failed',
          message: failure?.message ?? (error instanceof Error ? error.message : String(error)),
        } };
      }
    })();
    return () => {
      controller.abort();
      stream.dispose();
    };
  });
  return rendered(() => {
    const asked = key, answered = known, current = run, shownResults = results;
    const shown = asked === null ? IDLE : answered !== undefined ? { kind: 'ready', files: answered }
      : current?.key === asked ? current.run : IDLE;
    return { run: shown, resultOf: entry => shownResults.get(lensKeyOf(entry)) };
  });
}

/** Whether a hunk's lines on one side meet any of the ranges. */
function meets(start, count, ranges) {
  const end = start + count - 1;
  return count > 0 && ranges.some(range => range.start <= end && range.end >= start);
}

/**
 * The hunks of a kept file that touch none of the lens's lines on either side.
 * @param {object[]} hunks - the file's hunks.
 * @param {object} keep - what the lens keeps of the file.
 * @returns {Set<number>} the indexes of the hunks to fold, empty when the lens names no lines.
 */
export function foldedHunks(hunks, keep) {
  const ranges = keep.ranges;
  if (ranges === undefined) return new Set();
  const folded = new Set();
  for (const [index, hunk] of hunks.entries()) {
    if (!meets(hunk.oldStart, hunk.oldLines, ranges.old) && !meets(hunk.newStart, hunk.newLines, ranges.new)) folded.add(index);
  }
  return folded;
}
