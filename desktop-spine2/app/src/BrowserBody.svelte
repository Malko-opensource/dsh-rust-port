<script>
  import { browserOpenDestination } from './sidebar-popup-destination.js';
  import { untrack } from 'svelte';
  import BrowserChrome from './BrowserChrome.svelte';
  import { emptyBrowserFrame } from './client-modules/packages/client/ui-sidebar-browser/src/client/browser/BrowserFrame.js';
  import { currentBrowserTarget } from './ported/packages/client/ui-sidebar-browser/src/client/browser/BrowserPersistence.ts';
  let props = $props();
  const tab = $derived(props.useTabInfo().tab);
  const tabId = $derived(tab.id), actions = $derived(tab.actions), signal = $derived(tab.signal);
  const viewportId = $props.id();
  const initial = untrack(() => props.useStore(state => state.byTab[tab.id]));
  const initialUrl = untrack(() => tab.navigation.params?.url);
  const empty = emptyBrowserFrame();
  let mountEpoch = $state(0), edit = $state.raw(undefined);
  // The keyed observable first exists after mount has created the controller.
  const state = $derived.by(() => { void mountEpoch; return props.useBrowserState(tabId); });
  const frame = $derived(state?.frame ?? empty);
  const restoreTarget = $derived(state === undefined ? currentBrowserTarget(initial) : state.restoreTarget);
  const target = $derived(frame.target ?? restoreTarget);
  const revision = $derived(state?.addressRevision ?? 0);
  const draft = $derived(edit?.revision === revision ? edit.value : target?.url ?? initialUrl ?? '');
  function setDraft(value) { edit = {revision, value}; }
  $effect(() => {
    const owner = actions, id = tabId, reload = props.reload;
    return untrack(() => owner.bindCommands({refresh() { reload(id); }}));
  });
  $effect(() => {
    const mount = props.mount, id = tabId, lifetime = signal, owner = actions;
    void props.actions;
    return untrack(() => {
      const detach = mount({tabId: id, signal: lifetime, viewportId, applicationOrigin: window.location.origin,
        initial, initialUrl, openTab:browserOpenDestination({actions:owner})});
      mountEpoch++;
      return detach;
    });
  });
</script>
<BrowserChrome {tab} {frame} {restoreTarget} {target} {draft} {setDraft} {mountEpoch} {viewportId}
  t={props.t} failure={state?.addressFailure} loadUrl={props.loadUrl} restore={props.restore} goBack={props.goBack}
  goForward={props.goForward} reload={props.reload} setSandbox={props.setSandbox}/>

