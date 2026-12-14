<script>
  import { IconCloseFillRegular, IconPlusOutlineRegular } from './ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { SplitGlyph } from './projected-ui/packages/client/ui-dockkit/src/client/components/TabPanel/mounted.js';
  import css from './ported/packages/client/ui-dockkit/src/client/components/dockkit.module.css';
  import {alignStrip,chipHandlers,keepStripOffset,observeStrip} from './dock-layout.js';

  let { pane,layout,intents,dock,labels,title,focusTab,canClose,canAdd,offsets } = $props();
  let box = $state();
  const placed = {current:undefined}, chips = new Map();
  const handlers = $derived(chipHandlers(layout,pane,{onFocusTab:focusTab},chips));
  const block = $derived(dock.splitBlock(pane.id));
  const target = $derived(dock.preview.dropTarget);
  const caret = $derived(target?.kind === 'strip' && target.paneId === pane.id ? target.index : undefined);

  function bindChip(node,id) { chips.set(id,node); return {destroy(){chips.delete(id);}}; }
  $effect(() => { pane.tabs; if (box) return observeStrip({current:box}); });
  $effect(() => { if (box) return keepStripOffset({current:box},pane.id,offsets); });
  $effect(() => { pane.tabs; if (box) alignStrip({current:box},pane.id,pane.activeTabId,offsets,placed,chips); });
</script>

<div class={css.tabStrip} role="tablist" data-dockkit-strip={pane.id} data-window-drag={layout.floats.length === 0 || undefined}>
  <div bind:this={box} class={css.stripTabs} role="presentation" data-dockkit-strip-tabs={pane.id} data-window-drag-exclude>
    {#each pane.tabs as id,i (id)}
      {@const tab = layout.tabs[id]}
      {@const closable = canClose(id)}
      {@const selected = id === pane.activeTabId}
      {@const quiet = !closable && pane.tabs.length === 1}
      {#if i > 0 || caret === i}<div class={[css.slot,caret === i && css.slotCaret]} data-dockkit-caret={caret === i ? i : undefined}></div>{/if}
      <div role="tab" aria-selected={selected} tabindex={selected ? 0 : -1} data-dockkit-tab={id}
        class={[css.tab,selected && css.tabActive,quiet && css.tabQuiet,dock.preview.draggingTabId === id && css.tabDragging]}
        data-dockkit-tab-quiet={quiet || undefined} use:bindChip={id}
        onpointerdown={e => { if (e.button === 0) dock.onTabPressed(id,e); }}
        onmousedown={e => { if (e.button === 1) e.preventDefault(); }}
        onauxclick={e => { if (e.button === 1) { e.preventDefault(); e.stopPropagation(); if (closable && e.buttons === 0) intents.closeTab(id); } }}
        onclick={e => { e.stopPropagation(); handlers.activate(id); }} onkeydown={handlers.key(id)}>
        {@render title(tab)}
        {#if closable}
          <button type="button" class={css.tabClose} aria-label={labels.closeTab} data-dockkit-tab-close={id}
            aria-keyshortcuts={labels.closeTabShortcut} onpointerdown={e => e.stopPropagation()}
            onclick={e => { e.stopPropagation(); intents.closeTab(id); }}><IconCloseFillRegular size={14}/></button>
        {/if}
      </div>
    {/each}
    {#if caret === pane.tabs.length}<div class={[css.slot,css.slotCaret]} data-dockkit-caret={caret}></div>{/if}
  </div>
  {#if canAdd(pane.id)}
    <button type="button" class={css.addTab} aria-label={labels.addTab} data-dockkit-add-tab={pane.id}
      onclick={e => { e.stopPropagation(); intents.addTab(pane.id); }}><IconPlusOutlineRegular size={14}/></button>
  {/if}
  <div class={css.stripFill} data-dockkit-strip-fill></div>
  <span data-dockkit-split-control title={block === 'width' ? labels.splitPaneNarrow : block ? labels.splitPaneDisabled : labels.splitPane}>
    <button type="button" class={css.iconButton} aria-label={labels.splitPane} aria-keyshortcuts={labels.splitPaneShortcut}
      disabled={block !== undefined} data-dockkit-split-button={pane.id} data-dockkit-split-blocked={block}
      onclick={e => { e.stopPropagation(); intents.splitPane(pane.id); }}><SplitGlyph/></button>
  </span>
</div>
