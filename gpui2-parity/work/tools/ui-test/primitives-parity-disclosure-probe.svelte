<!--
  Parity probe: the markdown element-tree renderer (app/src/markdown/Nodes.svelte) draws a DisclosureRow widget node
  in its whole-header toggle mode (the settled transcript rows: SystemPromptRow, ContextInjectionRow). Props are plain
  strings so the same values work as React children and as Nodes nodes.
-->
<script>
import Nodes from '../../app/src/markdown/Nodes.svelte';
import {element,widgetNames} from '../../app/src/markdown/elements.svelte.js';
let {children,...props} = $props();
const node = $derived(element(widgetNames.DisclosureRow, props, children));
</script>
<Nodes {node}/>
