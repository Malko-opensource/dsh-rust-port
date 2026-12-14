<script>
// Port of InspectorObjectTree (views/InspectorObjectTree.tsx): root and nested Node data inline, other registered
// objects as navigation links. `useSyncExternalStore(objects.updates)` → a subscribed revision.
import ValueTree from './ValueTree.svelte';
let { value, objects, navigate, t } = $props();
// The effect below re-reads the snapshot whenever `objects` changes.
// svelte-ignore state_referenced_locally
let revision = $state.raw(objects.updates.getSnapshot());
$effect(() => {
  const updates = objects.updates;
  revision = updates.getSnapshot();
  return updates.subscribe(() => { revision = updates.getSnapshot(); });
});
const navigation = $derived({ objects, navigate, revision });
</script>
<ValueTree {value} {t} {navigation} />
