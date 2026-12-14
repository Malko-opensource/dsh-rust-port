<script>
  import { onMount } from 'svelte';
  import sidebarCss from './ported/packages/client/ui-sidebar-right/src/client/shell/SidebarRight.module.css';
  import { createSubscriber } from 'svelte/reactivity';
  import { snapshot } from './sidebar-snapshot.js';
  import { canSplit, dockPaneIds } from './client-modules/packages/client/ui-dockkit/src/client/index.js';
  import { canCloseTab } from './client-modules/packages/client/ui-sidebar-right/src/client/stores.js';
  import { dockLabels } from './client-modules/packages/client/ui-sidebar-right/src/client/labels.js';
  import { ZoneGlyph } from './projected-ui/packages/client/ui-dockkit/src/client/components/TabPanel/mounted.js';
  import { guideIn, intentsFor, retainsBody, selectTab, tabLayout } from './dock-layout.js';
  import { createDockGestures, createFloatGestures } from './dock-gestures.svelte.js';
  import css from './ported/packages/client/ui-dockkit/src/client/components/dockkit.module.css';
  import DockTabHost from './DockTabHost.svelte';
  import DockTabStrip from './DockTabStrip.svelte';
  import ChildOutlet from './ChildOutlet.svelte';
  import SidebarTab from './SidebarTab.svelte';

  let { record, selected, ctx, slotHost, sidebar, renderSlot } = $props();
  onMount(() => sidebar.mount(record));
  const surface = $derived(snapshot(record.store).bySession[record.id]);
  const layout = $derived(surface.layout);
  const t = $derived(ctx.locale.bind('sidebarRight'));
  const shortcuts = $derived(snapshot(ctx.shortcuts.catalog));
  const labels = $derived(dockLabels(t,shortcuts.find(s => s.id === 'pane.split'),shortcuts.find(s => s.id === 'page.close')));
  const watch = $derived.by(() => {
    const tabs = ctx.sidebarRightTabs;
    return createSubscriber(update => tabs.subscribe(update));
  });
  function definition(tab) { watch(); return ctx.sidebarRightTabs.get(tab.kind); }
  const intents = $derived(intentsFor(record.id,record.store.actions,
    (kind,opts) => ctx.sidebarRight.openTabIn(record.id,kind,opts),
    id => ctx.sidebarRight.closeIn(record.id,id), id => ctx.sidebarRight.split(id)));
  const focusRequest = {current:undefined};
  const offsets = new Map();
  let root = $state();
  const readDock = createDockGestures(() => root, () => layout, () => ({
    canSplit:canSplit(layout) && dockPaneIds(layout).length < 2,intents,minPaneFraction:0.2,dropZones:'horizontal'
  }));
  const readFloats = createFloatGestures(() => layout, () => intents);
  const dock = $derived(readDock()), floats = $derived(readFloats());
  const grid = $derived(tabLayout(layout,dock.preview.sizes));
  const focusTab = $derived(selectTab(layout,focusRequest,{onFocusTab:intents.focusTab}));
  const keepMounted = tab => retainsBody(tab,definition(tab));
  const canClose = tabId => canCloseTab(surface,tabId);
  const canAdd = paneId => guideIn(layout,paneId) === undefined;
  $effect(() => {
    const fits = dock.fits;
    if (selected && layout.expanded) sidebar.measure(record.id,paneId => fits.get(paneId)?.row !== false);
  });
</script>

{#snippet title(tab)}
  {@const occurrence = ctx.sidebarRight.tabDomain.occurrence(record.id,tab)}
  <span class={css.tabTitle} data-dockkit-tab-title>
    {#key occurrence.id}
      <span class={sidebarCss.tabTitle} data-sidebar-right-tab={tab.id} data-sidebar-right-occurrence={occurrence.id}>
        <ChildOutlet host={slotHost} scopeKey={record.id} slot={renderSlot('sidebar.right.pane.tab.title',{},{entryKey:definition(tab)?.id ?? tab.kind})}>
          {#snippet occupant(entry)}<SidebarTab {entry} {record} {slotHost} {ctx} {tab} {layout} {selected} title/>{/snippet}
          {#snippet fallback()}{tab.title}{/snippet}
        </ChildOutlet>
      </span>
    {/key}
  </span>
{/snippet}

{#snippet body(tab,held)}
  {#key held.id}
    <ChildOutlet host={slotHost} scopeKey={record.id} slot={renderSlot('sidebar.right.pane.tab',{},{entryKey:definition(tab)?.id ?? tab.kind})}>
      {#snippet occupant(entry)}<SidebarTab {entry} {record} {slotHost} {ctx} {tab} {layout} {selected}/>{/snippet}
      {#snippet fallback()}
        <p class={sidebarCss.unavailable} data-sidebar-right-unavailable>{t('tab.unavailable')}</p>
      {/snippet}
    </ChildOutlet>
  {/key}
{/snippet}

{#snippet hints(pane)}
  {@const target = dock.preview.dropTarget}
  {#if target?.kind === 'zone' && target.paneId === pane.id}
    <div class={css.dockScrim} data-dockkit-dock-scrim></div>
    {#each target.zone === 'center' ? ['center'] : ['left','right'] as zone (zone)}
      <div class={css.dockHint} data-dockkit-dock-zone={zone} data-dockkit-drop-active={target.zone === zone || undefined}>
        <div class={css.dockHintCard}>
          <ZoneGlyph {zone}/>
          <span class={css.dockHintLabel}>{labels.dropZone[zone]}</span>
        </div>
      </div>
    {/each}
  {/if}
{/snippet}

{#snippet strip(pane)}
  <DockTabStrip {pane} {layout} {intents} {dock} {labels} {title} {focusTab} {canClose} {canAdd} {offsets}/>
{/snippet}

<aside hidden={!selected} data-sidebar-right-session={record.id} data-sidebar-right-open={layout.expanded ? '' : undefined}>
  <button aria-label={t(layout.expanded ? 'chrome.collapseAria' : 'chrome.expandAria')}
    onclick={() => record.store.actions.setExpanded(record.id,!layout.expanded)}>
    {t(layout.expanded ? 'chrome.collapse' : 'chrome.expand')}
  </button>
  <div class="surface" class:expanded={layout.expanded} bind:this={root}>
    <div class={css.tabLayout} data-dockkit-split={grid.root.kind === 'split' ? grid.root.id : undefined}
      style:grid-template-columns={grid.columns}>
      {#each grid.hosts as host (host.tab.id)}
        <DockTabHost {...host} {layout} {record} {sidebar} {ctx} active={selected} {intents} {floats}
          {canClose} {keepMounted} {labels} {focusRequest} {strip} {body} {title} {hints}/>
      {/each}
      {#each grid.panes.filter(pane => pane.tabs.length === 0) as pane (pane.id)}
        <div class={css.emptyTabHost} data-dockkit-empty hidden={!layout.expanded}
          style:grid-column={grid.panes.indexOf(pane)*2+1} style:grid-row="1">
          <section class={css.pane} data-dockkit-pane={pane.id} tabindex="-1"
            data-dockkit-pane-active={layout.activePaneId === pane.id ? '' : undefined}
            onfocusin={() => { if (layout.activePaneId !== pane.id) intents.focusPane(pane.id); }}>
            {@render strip(pane)}
            <div class={css.paneBody} data-dockkit-pane-body=""><p class={css.empty}>{labels.emptyPane}</p>{@render hints(pane)}</div>
          </section>
        </div>
      {/each}
      {#if grid.root.kind === 'split' && layout.expanded}
        <div role="presentation" class={[css.divider,css.tabLayoutDivider]} data-dockkit-divider={grid.root.id+':0'}
          style:grid-column="2" style:grid-row="1" onpointerdown={e => dock.onDividerPressed(grid.root.id,0,e)}></div>
      {/if}
    </div>
  </div>
</aside>

<style>
  .surface { display: flex; min-height: 0; height: 0; }
  .surface.expanded { height: max(16rem, 40vh); }
  [hidden] { display: none !important; }
</style>
