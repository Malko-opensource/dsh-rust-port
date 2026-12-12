// Port of useAnnotationDraft (Annotations.tsx): the session-owned draft when mounted in the Timeline panel, else a
// local one. `control` is a getter because the panel passes a fresh control on every store change.
import { emptyDraft } from '../../client-modules/packages/experimental/timeline/src/client/store.js';

export function useAnnotationDraft(control = () => undefined) {
  let draft = $state.raw(emptyDraft);
  const local = { get draft() { return draft; }, update: (patch) => { draft = { ...draft, ...patch }; } };
  return {
    get draft() { return (control() ?? local).draft; },
    get update() { return (control() ?? local).update; },
  };
}
