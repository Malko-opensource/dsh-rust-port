<!-- Port of ChangedFiles in client-ui-forge/src/client/ChangedFiles.tsx: searchable changed-file navigation. -->
<script module>
  const NONE_VIEWED = new Set();
  /**
   * Scroll only the row container to show a row that is not wholly visible; a visible row stays where it is.
   * `center` places the row mid-view with its neighbors; `nearest` scrolls by the least distance.
   */
  function revealRow(container, row, align) {
    const top = container.getBoundingClientRect().top + container.clientTop;
    const bottom = top + container.clientHeight;
    const box = row.getBoundingClientRect();
    if (box.top >= top && box.bottom <= bottom) return;
    if (align === 'center') container.scrollTop += (box.top + box.bottom - top - bottom) / 2;
    else container.scrollTop += box.top < top ? box.top - top : box.bottom - bottom;
  }
</script>
<script>
  import clsx from 'clsx';
  import { flushSync, untrack } from 'svelte';
  import Input from '../../primitives/Input.svelte';
  import { changedFileTree, filesInTreeOrder, filterFileTree, viewedNodes } from '../../client-modules/packages/experimental/client-ui-forge/src/client/file-tree.js';
  import ChangedFileRow from './ChangedFileRow.svelte';
  import css from '../../ported/packages/experimental/client-ui-forge/src/client/ChangedFiles.module.css';
  import { textChange } from '../shared/text-change.js';
  let props = $props();
  // The filter field reports as React's onChange does, on input and on a scripted change event alike.
  const queryChange = textChange((event) => {
    props.filter(event.target.value);
    // A controlled field, as React's: after the owner answered, the field shows the query it holds.
    flushSync();
    if (event.target.value !== props.state.query) event.target.value = props.state.query;
  });
  const queryField = node => ({ destroy: queryChange(node) });
  const tree = $derived(changedFileTree(props.files));
  const nodes = $derived(filterFileTree(tree, props.state.query));
  const order = $derived(filesInTreeOrder(tree));
  const done = $derived(viewedNodes(tree, props.viewed ?? NONE_VIEWED));
  const selectedIndex = $derived(order.findIndex(file => file.path === props.state.selected));
  let rows;
  let query = untrack(() => props.state.query);
  // A changed filter shows its results from the top.
  $effect.pre(() => {
    const next = props.state.query;
    untrack(() => {
      if (query === next) return;
      query = next;
      if (rows) rows.scrollTop = 0;
    });
  });
  let mounted = false;
  // The toolbar menu mounts these rows at the top on every opening, so mounting centers the selected file. Later, a
  // file step in the diff, or files arriving or reordering around a selection, scrolls by the least distance; a
  // refresh that keeps the selected file's position leaves the reader's scroll alone.
  $effect(() => {
    void props.state.selected; void selectedIndex;
    untrack(() => {
      const align = mounted ? 'nearest' : 'center';
      mounted = true;
      const row = rows?.querySelector('[aria-current="true"]');
      if (rows == null || row == null) return;
      revealRow(rows, row, align);
    });
  });
</script>
<div class={css.root} data-forge-file-tree=""><div class={css.search}><Input className={clsx(css.searchInput)} aria-label={props.t('diff.filterFiles')} placeholder={props.t('diff.filterFiles')} value={props.state.query} attach={queryField} onkeydown={(event) => { if (['Home', 'End', 'ArrowLeft', 'ArrowRight'].includes(event.key)) event.stopPropagation(); }} /></div><div bind:this={rows} class={css.rows}>{#if nodes.length === 0}<div class={css.empty}>{props.t('diff.noMatchingFiles')}</div>{:else}{#each nodes as node (`${node.kind}:${node.path}`)}<ChangedFileRow {node} depth={0} {done} {props} />{/each}{/if}</div></div>
