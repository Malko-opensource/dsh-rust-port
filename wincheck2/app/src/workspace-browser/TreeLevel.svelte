<script>
import {orderOf} from "./tree.js";
import {NO_ENTRIES} from "./tree.js";
import {untrack} from "svelte";
import css from "../ported/packages/client/ui-sidebar-files/src/client/FileTree.module.css";
import Entry from "./TreeEntry.svelte";
let { path, tree }=$props();
let { t } = $derived(tree);
let state = $derived(tree.input.directories?.[path]);
let level = $derived(tree.levels.get(path) ?? NO_ENTRIES);
let sortKey = $derived(JSON.stringify(level.map(node => [node.kind === 'directory', node.entry.name])));
let order = $derived.by(() => { void (sortKey); return untrack(() => (((level) => () => orderOf(level))(level))()); });
</script>
{#if state?.loading === true}<li class={css.note} data-files-row={"loading"}>{t('loading')}</li>{:else}{#if state?.failure !== undefined}<li class={css.note} data-files-row={"failed"}>{state.failure}</li>{/if}{#if level.length === 0 && state?.failure === undefined && state?.omitted !== 'unmatched'}{#if state?.omitted === 'hidden'}<li class={css.note} data-files-row={"hidden-only"}>{t('emptyHidden')}</li>{:else}<li class={css.note} data-files-row={"empty"}>{t('empty')}</li>{/if}{/if}{#each order.map(index => level[index]).filter(node => node !== undefined) as node (node.entry.path)}<Entry node={node} tree={tree}></Entry>{/each}{#if state?.truncated === true}<li class={css.note} data-files-row={"truncated"}>{t('truncated')}</li>{/if}{/if}
