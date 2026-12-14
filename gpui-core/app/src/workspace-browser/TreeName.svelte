<script>
import {matchRanges} from "../client-modules/packages/client/ui-sidebar-files/src/client/search-tree.js";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FileTree.module.css";
let { name, highlight }=$props();
let ranges = $derived(highlight === undefined ? [] : matchRanges(name, highlight));
</script>
<span class={css.name}>{#each ranges as [start,end], index (start)}{name.slice(index ? ranges[index-1][1] : 0,start)}<mark class={css.match}>{name.slice(start,end)}</mark>{/each}{name.slice(ranges.at(-1)?.[1] ?? 0)}</span>
