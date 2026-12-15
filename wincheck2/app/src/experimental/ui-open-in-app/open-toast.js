// Port of createOpenInAppToastSource (open-toast.tsx): the one outcome store the shell overlay entry shows.
import { createSnapshotStore } from '../../ported/packages/client/store/src/index.ts';
import { isMobileDevice } from '../../ported/packages/client/ui-primitives/src/client/focus.ts';

/**
 * Create the one outcome store the overlay entry shows. Failures are announced on every device, acknowledged opens
 * and reveals on mobile only; desktop successes and skipped gestures leave the current notice unchanged.
 * @returns { hooks: { toast }, report(outcome), dismiss() }.
 */
export function createOpenInAppToastSource() {
  const store = createSnapshotStore(null);
  let seq = 0;
  return {
    hooks: { toast: store },
    report: (outcome) => {
      if (outcome.kind === 'skipped') return;
      if (outcome.kind !== 'failed' && !isMobileDevice()) return;
      seq += 1;
      store.set({ ...outcome, seq });
    },
    dismiss: () => { store.set(null); },
  };
}
