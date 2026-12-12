<script>
// Port of ValueTree (views/InspectorObjectTree.tsx): the root `$` branch with an empty ancestor map.
import css from '../../ported/packages/experimental/session-inspector/src/client/views/inspector.module.css';
import ObjectBranch from './ObjectBranch.svelte';
let { value, navigation, t } = $props();
const ancestors = new Map();
</script>
<ul class={css.objectTree}><ObjectBranch {value} {navigation} {t} name="$" path="$" {ancestors} root /></ul>
