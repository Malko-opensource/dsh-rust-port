// Port of packages/client/ui-schedule/src/client/task-tab-target.ts @ 841f76d, as a rune module: resolve the task one
// task tab shows. The Sidebar persists a tab's layout record but not the navigation parameters its opener passed, so a
// restored tab falls back to the binding this page kind last wrote for that layout id. The tab's body and its chip
// resolve the shown task the same way; the body additionally needs to know whether the current layout still carries
// parameters, because only a navigated tab reports a missing task. Call it while a component initializes.
import { untrack } from 'svelte';
import { scheduleTaskParams } from '../../client-modules/packages/client/ui-schedule/src/client/definition.js';

const sameDependencies = (left, right) => left !== undefined && left.length === right.length
  && left.every((value, index) => Object.is(value, right[index]));

/**
 * Resolve the task one task tab shows from its navigation or its stored binding.
 * @param {() => string} sessionId - the Session holding the tab.
 * @param {() => object} tab - the tab's layout fields and its last navigation.
 * @param {() => object} taskBindings - provider-owned binding store for restored task tabs.
 * @returns {{ readonly navigated: boolean, readonly navigation: object | undefined, readonly recovered: object | undefined,
 *   readonly params: object | undefined }} the navigation, the recovered binding, and the task to show.
 */
export function createTaskTabTarget(sessionId, tab, taskBindings) {
  const navigation = $derived(scheduleTaskParams(tab().navigation.params));
  const navigated = $derived(tab().navigation.params !== undefined);
  const dependencies = $derived.by(() => {
    const { id, kind, contentId, navigation: { revision } } = tab();
    return [taskBindings(), sessionId(), id, kind, contentId, navigated, revision];
  });
  // The original memoizes the read on these dependencies only, so a binding written later reaches it with the next
  // change of one of them.
  let memo, memoDependencies;
  const recovered = $derived.by(() => {
    const current = dependencies;
    if (!sameDependencies(memoDependencies, current)) {
      memoDependencies = current;
      const [bindings, session, id, kind, contentId, isNavigated] = current;
      memo = isNavigated ? undefined : untrack(() => bindings.read(session, { id, kind, contentId }));
    }
    return memo;
  });
  // A read is pure, so the drop of an entry that records another kind or contentId happens here, after the render that
  // read it committed.
  let dropped;
  $effect(() => {
    const current = dependencies;
    if (sameDependencies(dropped, current)) return;
    dropped = current;
    const [bindings, session, id, kind, contentId, isNavigated] = current;
    if (!isNavigated) untrack(() => { bindings.dropMismatched(session, { id, kind, contentId }); });
  });
  return {
    get navigated() { return navigated; },
    get navigation() { return navigation; },
    get recovered() { return recovered; },
    get params() { return navigation ?? recovered; },
  };
}
