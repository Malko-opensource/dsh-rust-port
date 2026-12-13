// Port of packages/client/ui-schedule/src/client/DeleteToast.tsx createDeleteToastSource @ 841f76d (types erased): the one
// deletion-outcome store every schedule deletion reports into and the `shell.overlay` entry reads.
/**
 * Create the one deletion-outcome store the overlay entry shows.
 * @returns the observable notice with its report and dismiss actions.
 */
export function createDeleteToastSource() {
  let state = null
  let seq = 0
  const listeners = new Set()
  const publish = (next) => {
    state = next
    for (const listener of listeners) listener()
  }
  return {
    hooks: {
      toast: {
        getSnapshot: () => state,
        subscribe(listener) {
          listeners.add(listener)
          return () => { listeners.delete(listener) }
        },
      },
    },
    report: (outcome) => {
      if (outcome === 'pending') return
      publish({ kind: outcome === 'deleted' ? 'deleted' : 'deleteFailed', seq: ++seq })
    },
    reportClear: (outcome) => {
      publish(outcome.cleared
        ? { kind: 'cleared', count: outcome.count, seq: ++seq }
        : { kind: 'clearFailed', seq: ++seq })
    },
    dismiss: () => { publish(null) },
  }
}
