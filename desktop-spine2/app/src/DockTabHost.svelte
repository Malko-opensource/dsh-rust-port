<script>
  import { untrack } from 'svelte';
  import { bodyMounted, floatPlacement, hostState, syncTabFocus } from './dock-layout.js';
  import { IconCloseOutlineRegular, IconPanelLeftOutlineRegular } from './ported/packages/client/ui-primitives/src/client/icons/index.ts';
  import { floatStyle } from './dock-gestures.svelte.js';
  import { nativeBrowserFocusEvent } from './native-browser-focus.js';
  import css from './ported/packages/client/ui-dockkit/src/client/components/dockkit.module.css';
  import sidebarCss from './ported/packages/client/ui-sidebar-right/src/client/shell/SidebarRight.module.css';

  let { tab,pane,column,layout,record,sidebar,ctx,active,intents,floats,canClose,keepMounted,
    labels,focusRequest,strip,body,title,hints } = $props();
  const host = $derived(hostState(layout,pane,tab,active,keepMounted));
  let visited = $state(false);
  $effect(() => { if (host.visible) visited = true; });
  const mounted = $derived(bodyMounted(visited || host.visible,host.retained,active,host.selected));
  // A visibility change may recompute host without changing ownership.
  // Subscribe the hold to scalar identity so effect cleanup cannot retire a retained background session.
  const holdsBody = $derived(mounted && host.retained);
  const tabId = $derived(tab.id);
  const held = $derived(ctx.sidebarRight.tabDomain.occurrence(record.id,tab));
  const placement = $derived(floatPlacement(layout,pane,host.floating,floats));
  const style = $derived(placement.rect && Object.entries(floatStyle(placement.rect,placement.lifted !== undefined))
    .map(([key,value]) => key+':'+(typeof value === 'number' ? value+'px' : value)).join(';'));
  let section = $state(), region = $state();
  $effect(() => { if (section) syncTabFocus({current:section},host.visible,tab,focusRequest); });
  function focusPane() {
    if (!host.visible) return;
    if (host.floating) floats.raise(pane.id);
    else if (layout.activePaneId !== pane.id) intents.focusPane(pane.id);
  }
  $effect(() => {
    const element = region;
    if (!element) return;
    element.addEventListener('focus',focusPane,true);
    element.addEventListener(nativeBrowserFocusEvent,focusPane,true);
    return () => {
      element.removeEventListener('focus',focusPane,true);
      element.removeEventListener(nativeBrowserFocusEvent,focusPane,true);
    };
  });
  $effect(() => {
    if (holdsBody) {
      const owner = record, id = tabId, signal = held.signal;
      return untrack(() => sidebar.retain(owner,id,signal));
    }
  });
</script>

<div class={[css.tabCell, host.floating && css.floatingCell]} hidden={!host.selected || (!host.floating && !layout.expanded)}
  data-dockkit-host={host.floating ? 'float' : 'dock'} data-dockkit-column={host.floating ? undefined : column}
  style:grid-column={host.floating ? 1 : column*2+1} style:grid-row="1" style:order={host.floating ? placement.depth : 0}>
  <!-- svelte-ignore a11y_click_events_have_key_events a11y_no_noninteractive_element_interactions -->
  <section bind:this={section} tabindex="-1" class={[css.tabHost,host.floating ? css.float : css.pane]}
    aria-hidden={!host.visible || undefined} inert={!host.visible} data-dockkit-content={tab.id}
    data-dockkit-pane={!host.floating && host.selected ? pane.id : undefined}
    data-dockkit-float={host.floating ? pane.id : undefined}
    data-dockkit-pane-active={!host.floating && layout.activePaneId === pane.id ? '' : undefined}
    data-dockkit-float-active={host.floating && layout.activePaneId === pane.id ? '' : undefined}
    data-dockkit-column={host.floating ? undefined : column} {style}
    onpointerdown={() => { if (host.floating) floats.raise(pane.id); }}
    onclick={() => { if (!host.floating) focusPane(); }}>
    <div class={css.tabHostHeader}>
      {#if host.selected}
        {#if host.floating}
          <header role="group" aria-label={tab.title} class={[css.tabStrip,css.floatHeader]} data-dockkit-float-grip={pane.id}
            onpointerdown={e => floats.drag('move',pane.id,e)}>
            <div class={[css.tab,css.floatTitle]} data-dockkit-float-title>{@render title(tab)}</div>
            <div class={css.stripFill}></div>
            <button type="button" class={css.iconButton} aria-label={labels.dockFloat} data-dockkit-float-dock={pane.id}
              onpointerdown={e => e.stopPropagation()} onclick={() => intents.unfloatPane(pane.id)}><IconPanelLeftOutlineRegular class={css.dockGlyph}/></button>
            {#if canClose(tab.id)}<button type="button" class={css.iconButton} aria-label={labels.closeTab}
              data-dockkit-float-close={pane.id} onpointerdown={e => e.stopPropagation()} onclick={() => intents.closeTab(tab.id)}><IconCloseOutlineRegular/></button>{/if}
          </header>
        {:else}{@render strip(pane)}{/if}
      {/if}
    </div>
    <div bind:this={region} class={[css.tabHostBody,host.floating ? css.floatBody : css.paneBody]}
      data-dockkit-pane-body={host.floating ? undefined : ''}>
      {#if mounted}
        <div class={sidebarCss.tabBody} data-sidebar-right-tab={tab.id} data-sidebar-right-occurrence={held.id}>
          {@render body(tab,held)}
        </div>
      {/if}
      {#if !host.floating}{@render hints(pane)}{/if}
    </div>
    {#if host.floating}
      <div role="presentation" class={css.floatResize} data-dockkit-float-resize={pane.id} onpointerdown={e => floats.drag('resize',pane.id,e)}></div>
    {/if}
  </section>
</div>
