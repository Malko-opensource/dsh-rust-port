<!--
  Svelte component form of the generated element-tree port of the original LinkIconMedium (app/src/markdown/generated/LinkIcon.js),
  serialized with svgMarkup so its SVG children carry no xmlns attribute (markdown/Nodes.svelte adds one).
-->
<script>
import { LinkIconMedium as tree } from '../markdown/generated/LinkIcon.js';
import { svgMarkup } from './svg-markup.js';
let props = $props();
let markup = $derived(svgMarkup(tree({ ...props })));
</script>
{@html markup}
