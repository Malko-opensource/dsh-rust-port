<script>
// Port of InspectorJsonTree (views/InspectorObjectTree.tsx): serialized Inspector JSON with every container
// initially expanded and no reference navigation; empty text represents undefined.
import ValueTree from './ValueTree.svelte';
let { text, t } = $props();
const value = $derived(text === '' ? undefined : JSON.parse(text));
</script>
<ValueTree {value} {t} />
