<!-- Svelte component form of the generated element-tree port of the original FenceMathBlock (app/src/markdown/generated/FenceBlocks.js). -->
<script>
import Nodes from '../markdown/Nodes.svelte';
import { FenceMathBlock as tree } from '../markdown/generated/FenceBlocks.js';
let props = $props();
let node = $derived(tree({ ...props }));
</script>
<Nodes {node} />
