<!-- Port of ChangesTab in client-ui-forge/src/client/ChangesTab.tsx: the changes tab of one Session, which reads its tab,
     the panel facts while visible, and the plugin annotations of its address, and draws the changes view. -->
<script>
  import { fileAddressFor } from '../../ported/packages/util/workspace-path/src/index.ts';
  import { parseChangesAddress } from '../../client-modules/packages/experimental/client-ui-forge/src/client/changes-address.js';
  import ChangesView from './ChangesView.svelte';
  let { useTabInfo, sessionId, usePanel, useAnnotations, ...rest } = $props();
  const tab = $derived(useTabInfo().tab);
  const contentId = $derived(tab.contentId);
  const target = $derived.by(() => {
    const parsed = parseChangesAddress(contentId);
    if (parsed === undefined) throw new Error(`forge-panel: not a changes address "${contentId}"`);
    return parsed;
  });
  const snapshot = $derived(usePanel(tab.visible ? 'visible' : 'inactive'));
  const annotations = $derived(useAnnotations(contentId));
  const tabActions = $derived(tab.actions);
  const openFile = $derived.by(() => {
    const open = tabActions, session = sessionId;
    return (path) => { open.openResource(fileAddressFor(session, undefined, path)); };
  });
</script>
<ChangesView {...rest} {tab} source={target.source} {target} {snapshot} {annotations} {openFile} />
