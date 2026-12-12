// Port of client-ui-forge/src/client/local-writes.ts: the writes the changes view makes to local changes, their requests,
// their one confirmation, and their notices. `useLocalWrites` becomes `createLocalWrites`, called during component
// initialization with a getter of its dependencies.
//
// Known difference (identity): a React hook returns a new result (with its `write` and confirmation) on every render of its owner, even one whose input is
// unchanged. Svelte has no owner render to key that on, so this port makes a new one exactly when an input changes. The
// only consumer in the original, ChangesTab.tsx (:843, :994, :1296), reads these values in render and through its `live`
// ref, with no effect, memo or callback depending on their identity, so the difference is not observable (ui1h/ui1i
// review).

import { rendered } from '../shared/rendered.svelte.js';

/** Notices of refusals the Host reports by code; any other failure shows its message. */
const REFUSED = {
  'forgePanel/local-stale': 'toast.writeStale',
  'forgePanel/local-path-replaced': 'toast.writeReplaced',
};

/** Every path a file's change names: a rename also names the path it left. */
function pathsOf(files) {
  return files.flatMap((file) => file.previousPath === null ? [file.path] : [file.previousPath, file.path]);
}

/**
 * Build the request for one kind of write.
 * @param kind - the write: 'stage', 'unstage' or 'restore'.
 * @param files - files of the shown scope: `unstaged` for staging and restoring, `staged` for unstaging.
 * @returns the request, which names each staged or restored file with the digest of the change shown.
 */
export function writeRequest(kind, files) {
  if (kind === 'unstage') return { kind, paths: pathsOf(files) };
  return { kind, files: files.map((file) => ({ path: file.path, digest: file.digest })) };
}

/** The last segment of a path, which notices name a file by. */
function nameOf(path) {
  return path.slice(path.lastIndexOf('/') + 1);
}

/**
 * Hold the writes of one changes view. Every settled write reads the scope again, since even a failed one can have
 * changed some of its paths. A staged or unstaged set reports with an undo that returns the index entries of those
 * paths to their state before the write; a restoration cannot be undone, so it waits for a confirmation.
 * @param {() => {localWrite: Function, report: Function, reread: Function, rereading: boolean}} deps - the Remote write,
 *   the notice reporter, the reread of the shown scope, and whether it is read again.
 * @returns {{readonly current: {writing: boolean, restoring: object | null, write(kind: string, files: object[]): void}}}
 *   the state and actions of the writes, as the last flush shows them (rendered.svelte.js).
 */
export function createLocalWrites(deps) {
  // The dependencies of the last render, as the original's `latest.current`, which it sets while rendering.
  const latest = rendered(() => deps());
  let writing = $state(false);
  let asked = $state.raw(null);
  // Set at once, before the state above shows it, so a second press within the same frame is refused.
  let busy = false;

  const send = (request, settled) => {
    busy = true;
    writing = true;
    void latest.current.localWrite(request).then((result) => {
      busy = false;
      writing = false;
      latest.current.reread();
      settled(result);
    });
  };
  const undo = (tree, paths) => {
    if (busy) {
      latest.current.report('toast.undoFailed');
      return;
    }
    send({ kind: 'reindex', tree, paths }, (result) => { if (!result.ok) latest.current.report('toast.undoFailed'); });
  };
  const start = (kind, files, first) => {
    send(writeRequest(kind, files), (result) => {
      const { report } = latest.current;
      if (!result.ok) {
        report(REFUSED[result.error.code] ?? 'toast.writeFailed', { params: { message: result.error.message } });
        return;
      }
      const name = nameOf(first.path);
      if (kind === 'restore') {
        report(first.untracked ? 'toast.fileDeleted' : 'toast.fileRestored', { tone: 'success', params: { name } });
        return;
      }
      const one = files.length === 1;
      const key = kind === 'stage' ? one ? 'toast.staged' : 'toast.stagedMany' : one ? 'toast.unstaged' : 'toast.unstagedMany';
      const tree = result.value.undo;
      const paths = pathsOf(files);
      report(key, { tone: 'success', params: { name, count: files.length }, ...tree === null ? {} : { undo: () => { undo(tree, paths); } } });
    });
  };
  // A result per render, with its own answers and write, as the original returns; its answers close over the file asked
  // about, as the original's do over its render. Reading the dependencies makes each render of the owner a new result.
  return rendered(() => {
    const file = asked, { rereading } = deps();
    return {
      writing: writing || rereading,
      restoring: file === null ? null : {
        file,
        confirm: () => {
          asked = null;
          start('restore', [file], file);
        },
        cancel: () => { asked = null; },
      },
      write: (kind, files) => {
        const [first] = files;
        // The busy guard is immediate; the rereading flag is the last render's.
        if (busy || latest.current.rereading || first === undefined) return;
        if (kind === 'restore') asked = first;
        else start(kind, files, first);
      },
    };
  });
}
