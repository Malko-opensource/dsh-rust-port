<script>
import {levelsOf} from "./tree.js";
import {EmptyAccessory} from "./tree.js";
import {untrack} from "svelte";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FileTree.module.css";
import Level from "./TreeLevel.svelte";
let { t, useFactorySlot, ...input }=$props();
let Accessory = $derived(useFactorySlot('accessory', EmptyAccessory));
let levels = $derived.by(() => { void (input.entries); void (input.root); return untrack(() => (((input) => () => levelsOf(input.entries, input.root))(input))()); });
let expanded = $derived.by(() => { void (input.expanded); return untrack(() => (((input) => () => new Set(input.expanded))(input))()); });
let tree = $derived({ levels, expanded, input, t, Accessory });
</script>
<ul class={css.level}><Level path={input.root} tree={tree}></Level></ul>
