<script>
  import {tick, untrack} from 'svelte';
  import {createWorkbook} from './workbook.js';

  let {data, lang, showFormulaBar = true, showSheetTabs = true, cellContextMenu = ['copy']} = $props();
  let root, viewport, canvas, surface, scrollX, scrollY;
  let fx = $state.raw(), tabs = $state.raw(), leftButton = $state.raw(), rightButton = $state.raw();
  let zoomMenu = $state.raw(), copyMenu = $state.raw();
  let workbook;
  let view = $state.raw(null);
  let showTabArrows = $state(false);
  let menu = $state.raw(null);
  let query = $state(''), searchField = $state.raw();
  let checks = $state({regCheck: false, wordCheck: false, caseCheck: false});
  let found = $state.raw(null);
  let gesture;
  const presets = [0.1, 0.3, 0.5, 0.7, 1, 1.5, 2, 3, 4];

  function render(draw = true) {
    if (!workbook) return;
    view = workbook.snapshot();
    if (draw) workbook.draw();
  }

  function measureTabs() {
    if (!tabs) return;
    // Width gained by hiding the arrows must count towards available tab space.
    const available = tabs.clientWidth + (leftButton?.offsetWidth || 0) + (rightButton?.offsetWidth || 0);
    showTabArrows = tabs.scrollWidth - 2 > available;
  }

  function resize() {
    workbook?.resize();
    render();
    measureTabs();
  }

  $effect(() => {
    const sheets = data, language = lang;
    return untrack(() => {
      const target = surface;
      const session = createWorkbook(sheets, language, {root, viewport, canvas, surface, fx, scrollX, scrollY});
      workbook = session;
      render();
      tick().then(measureTabs);
      window.addEventListener('resize', resize);
      function wheel(event) {
        workbook.wheel(event);
        render();
      }
      target.addEventListener('wheel', wheel, {passive: false});
      return () => {
        target.removeEventListener('wheel', wheel);
        window.removeEventListener('resize', resize);
        session.dispose();
        workbook = undefined;
        gesture = undefined;
      };
    });
  });

  function scroll() {
    workbook?.readScroll();
    render();
  }
  function activate(id) {
    menu = null;
    workbook.activate(id);
    render();
    surface.focus({preventScroll: true});
  }
  function zoom(value) {
    menu = null;
    workbook.zoom(value);
    render();
  }

  function pointerDown(event) {
    if (!view?.sheet || event.button !== 0 || !event.isPrimary) return;
    menu = null;
    surface.focus({preventScroll: true});
    surface.setPointerCapture?.(event.pointerId);
    const point = workbook.hit(event);
    if (event.pointerType === 'touch') {
      gesture = {id: event.pointerId, touch: true, x: event.clientX, y: event.clientY,
        left: scrollX.scrollLeft, top: scrollY.scrollTop, point};
    } else {
      gesture = {id: event.pointerId, extend: workbook.startSelection(point, event.shiftKey, event.ctrlKey || event.metaKey)};
      render(false);
    }
    event.preventDefault();
  }

  function pointerMove(event) {
    if (!gesture || gesture.id !== event.pointerId) return;
    if (gesture.touch) {
      const dx = event.clientX - gesture.x, dy = event.clientY - gesture.y;
      if (!gesture.panned && Math.hypot(dx, dy) < 4) return;
      gesture.panned = true;
      scrollX.scrollLeft = gesture.left - dx;
      scrollY.scrollTop = gesture.top - dy;
      scroll();
    } else {
      gesture.extend(workbook.hit(event));
      render(false);
    }
  }

  function pointerUp(event) {
    if (!gesture || gesture.id !== event.pointerId) return;
    if (gesture.touch && !gesture.panned && event.type === 'pointerup') {
      workbook.startSelection(gesture.point, false, false);
      render(false);
    }
    gesture = undefined;
  }

  function keydown(event) {
    if ((event.ctrlKey || event.metaKey) && !event.shiftKey && event.key.toLowerCase() === 'f') {
      event.preventDefault();
      menu = {type: 'find'};
      found = null;
      tick().then(() => searchField?.focus());
    } else if (workbook?.navigate(event)) {
      event.preventDefault();
      render();
    }
  }
  function find(all) {
    found = workbook.find(query, checks, all);
    render();
  }
  function openCopyMenu(event) {
    event.preventDefault();
    if (!view?.sheet || !cellContextMenu.includes('copy')) return;
    const point = workbook.hit(event);
    if (point.header) return;
    if (!workbook.contains(point)) workbook.startSelection(point, false, false);
    render(false);
    surface.focus({preventScroll: true});
    const rect = root.getBoundingClientRect();
    menu = {type: 'copy', left: Math.max(0, Math.min(event.clientX - rect.left, rect.width - 100)),
      top: Math.max(0, Math.min(event.clientY - rect.top, rect.height - 40))};
  }

  function copy(event) {
    const payload = workbook?.copyPayload();
    if (!event.clipboardData || !payload) return;
    event.clipboardData.setData('text/plain', payload.text);
    event.clipboardData.setData('text/html', payload.html);
    event.preventDefault();
  }

  async function copyFromMenu() {
    menu = null;
    surface.focus({preventScroll: true});
    const payload = workbook.copyPayload();
    if (!payload) return;
    try {
      if (navigator.clipboard?.write && typeof ClipboardItem !== 'undefined') {
        await navigator.clipboard.write([new ClipboardItem({
          'text/html': new Blob([payload.html], {type: 'text/html'}),
          'text/plain': new Blob([payload.text], {type: 'text/plain'}),
        })]);
        return;
      }
    } catch { /* Fall through to the WebView's native copy event. */ }
    if (document.execCommand?.('copy')) return;
    await navigator.clipboard?.writeText?.(payload.text).catch(() => {});
  }

  function dismiss(event) {
    if (menu?.type === 'find') return;
    if (!copyMenu?.contains(event.target) && !zoomMenu?.contains(event.target)) menu = null;
  }
  function escape(event) {
    if (!root?.contains(event.target)) return;
    if (event.key === 'Escape' && menu) { menu = null; surface.focus(); }
    else if (event.ctrlKey && event.shiftKey && event.key.toUpperCase() === 'F') {
      event.preventDefault();
      const externalControl = fx ?? tabs?.querySelector('[aria-selected=true]');
      (event.target === surface ? externalControl : surface)?.focus();
    }
  }
  function arrowTabs(event, index) {
    if (!['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(event.key)) return;
    const count = view.sheets.length;
    const target = event.key === 'Home' ? 0 : event.key === 'End' ? count - 1
      : (index + (event.key === 'ArrowRight' ? 1 : -1) + count) % count;
    event.preventDefault();
    activate(view.sheets[target].id);
    tabs.children[target].focus();
  }
</script>

<svelte:window onpointerdown={dismiss} onkeydown={escape}/>
<div bind:this={root} class="fortune-container">
  {#if showFormulaBar}
    <aside class="fortune-fx-editor">
      <div class="fortune-name-box-container">
        <div class="fortune-name-box" dir="ltr">{view?.address ?? ''}</div>
      </div>
      <div class="fortune-fx-icon" aria-hidden="true"><svg aria-hidden="true" width="18" height="18" viewBox="0 0 1024 1024"><path d="M841 370c3-3.3 2.7-8.3-0.6-11.3-1.5-1.3-3.4-2.1-5.3-2.1h-72.6c-2.4 0-4.6 1-6.1 2.8L633.5 504.6c-2.9 3.4-7.9 3.8-11.3 0.9-0.9-0.8-1.6-1.7-2.1-2.8l-63.5-141.3c-1.3-2.9-4.1-4.7-7.3-4.7H380.7l0.9-4.7 8-42.3c10.5-55.4 38-81.4 85.8-81.4 18.6 0 35.5 1.7 48.8 4.7l14.1-66.8c-22.6-4.7-35.2-6.1-54.9-6.1-103.3 0-156.4 44.3-175.9 147.3l-9.4 49.4h-97.6c-3.8 0-7.1 2.7-7.8 6.4L181.9 415c-0.9 4.3 1.9 8.6 6.2 9.5 0.5 0.1 1.1 0.2 1.6 0.2H284l-89 429.9c-0.9 4.3 1.9 8.6 6.2 9.5 0.5 0.1 1.1 0.2 1.6 0.2H269c3.8 0 7.1-2.7 7.8-6.4l89.7-433.1h135.8l68.2 139.1c1.4 2.9 1 6.4-1.2 8.8l-180.6 203c-2.9 3.3-2.6 8.4 0.7 11.3 1.5 1.3 3.4 2 5.3 2h72.7c2.4 0 4.6-1 6.1-2.8l123.7-146.7c2.8-3.4 7.9-3.8 11.3-1 0.9 0.8 1.6 1.7 2.1 2.8L676.4 784c1.3 2.8 4.1 4.7 7.3 4.7h64.6c4.4 0 8-3.6 8-8 0-1.2-0.3-2.4-0.8-3.5l-95.2-198.9c-1.4-2.9-0.9-6.4 1.3-8.8L841 370z"/></svg></div>
      <div class="fortune-fx-input-container">
        <div bind:this={fx} class="fortune-fx-input" role="textbox" aria-label={view?.info.currentCellInput}
          aria-readonly="true" tabindex="0">{view?.formula ?? ''}</div>
      </div>
    </aside>
  {/if}
  <div class="fortune-sheet-container grid-frame">
    <div class="grid-viewport" bind:this={viewport}>
      <canvas bind:this={canvas} class="fortune-sheet-canvas" aria-hidden="true"></canvas>
      <div bind:this={surface} class="fortune-sheet-overlay" role="grid" tabindex="0"
        aria-label={view?.sheet?.name} aria-readonly="true" aria-rowcount={view?.rows} aria-colcount={view?.columns}
        onpointerdown={pointerDown} onpointermove={pointerMove} onpointerup={pointerUp} onpointercancel={pointerUp}
        onlostpointercapture={pointerUp} onkeydown={keydown} oncopy={copy} oncontextmenu={openCopyMenu}>
        {#if view?.sheet}
          <div class="grid-column-header" style:left={view.headerWidth + 'px'} style:height={view.headerHeight + 'px'}>
            {#each view.boxes as box}
              <div class="fortune-col-header-selected" style:display={box.display ?? 'block'}
                style:left={box.left + 'px'} style:width={box.width + 'px'}></div>
            {/each}
          </div>
          <div class="grid-row-header" style:top={view.headerHeight + 'px'} style:width={view.headerWidth + 'px'}>
            {#each view.boxes as box}
              <div class="fortune-row-header-selected" style:display={box.display ?? 'block'}
                style:top={box.top + 'px'} style:height={box.height + 'px'}></div>
            {/each}
          </div>
          <div class="selection-layer" style:left={view.headerWidth + 'px'} style:top={view.headerHeight + 'px'}>
            {#each view.boxes as box}
              <div class="luckysheet-cell-selected" style:display={box.display ?? 'block'}
                style:left={box.left + 'px'} style:top={box.top + 'px'} style:width={box.width + 'px'} style:height={box.height + 'px'}>
                <div class="luckysheet-cs-inner-border"></div>
              </div>
            {/each}
          </div>
          <div role="row" class="sr-only"><span role="gridcell" aria-selected="true" aria-live="polite">{view.address} {view.text}</span></div>
        {/if}
      </div>
    </div>
    <div class="grid-scroll-x" bind:this={scrollX} onscroll={scroll}><div></div></div>
    <div class="grid-scroll-y" bind:this={scrollY} onscroll={scroll}><div></div></div>
  </div>
  {#if showSheetTabs}
    <div class="luckysheet-sheet-area">
      <div id="luckysheet-sheet-content">
        <div class="fortune-sheettab-container">
          <div bind:this={tabs} class="fortune-sheettab-container-c" role="tablist" aria-label={view?.info.sheetOptions}>
            {#each view?.sheets ?? [] as sheet, index (sheet.id)}
              <div class="luckysheet-sheets-item" class:luckysheet-sheets-item-active={sheet.id === view.id}
                role="tab" aria-selected={sheet.id === view.id} tabindex={sheet.id === view.id ? 0 : -1}
                onclick={() => activate(sheet.id)} onkeydown={event => {
                  if (event.key === 'Enter' || event.key === ' ') { event.preventDefault(); activate(sheet.id); }
                  else arrowTabs(event, index);
                }}>
                <span class="luckysheet-sheets-item-name">{sheet.name}</span>
              </div>
            {/each}
          </div>
        </div>
        {#if showTabArrows}
          <button bind:this={leftButton} type="button" class="fortune-sheettab-scroll" aria-label={view?.buttons.prevPage}
            onclick={() => tabs.scrollBy({left: -150})}><svg aria-hidden="true" width="12" height="12" viewBox="0 0 1024 1024"><path d="M272.9 512l265.4-339.1c4.1-5.2 0.4-12.9-6.3-12.9h-77.3c-4.9 0-9.6 2.3-12.6 6.1L186.8 492.3c-9.1 11.6-9.1 27.9 0 39.5l255.3 326.1c3 3.9 7.7 6.1 12.6 6.1H532c6.7 0 10.4-7.7 6.3-12.9L272.9 512z"/><path d="M576.9 512l265.4-339.1c4.1-5.2 0.4-12.9-6.3-12.9h-77.3c-4.9 0-9.6 2.3-12.6 6.1L490.8 492.3c-9.1 11.6-9.1 27.9 0 39.5l255.3 326.1c3 3.9 7.7 6.1 12.6 6.1H836c6.7 0 10.4-7.7 6.3-12.9L576.9 512z"/></svg></button>
          <button bind:this={rightButton} type="button" class="fortune-sheettab-scroll" aria-label={view?.buttons.nextPage}
            onclick={() => tabs.scrollBy({left: 150})}><svg aria-hidden="true" width="12" height="12" viewBox="0 0 1024 1024"><path d="M533.2 492.3L277.9 166.1c-3-3.9-7.7-6.1-12.6-6.1H188c-6.7 0-10.4 7.7-6.3 12.9L447.1 512 181.7 851.1c-4.1 5.2-0.4 12.9 6.3 12.9h77.3c4.9 0 9.6-2.3 12.6-6.1l255.3-326.1c9.1-11.7 9.1-27.9 0-39.5z"/><path d="M837.2 492.3L581.9 166.1c-3-3.9-7.7-6.1-12.6-6.1H492c-6.7 0-10.4 7.7-6.3 12.9L751.1 512 485.7 851.1c-4.1 5.2-0.4 12.9 6.3 12.9h77.3c4.9 0 9.6-2.3 12.6-6.1l255.3-326.1c9.1-11.7 9.1-27.9 0-39.5z"/></svg></button>
        {/if}
      </div>
      <div class="fortune-sheet-area-right">
        <aside class="fortune-zoom-container">
          <button type="button" class="fortune-zoom-button" aria-label={view?.info.zoomOut} onclick={() => zoom(view.zoom - 0.1)}><svg aria-hidden="true" width="16" height="16" viewBox="0 0 1024 1024"><path d="M801.895 542.105h-579.79C205.479 542.105 192 528.627 192 512c0-16.627 13.479-30.105 30.105-30.105h579.789C818.521 481.895 832 495.373 832 512c0 16.627-13.479 30.105-30.105 30.105z"/></svg></button>
          <div bind:this={zoomMenu} class="fortune-zoom-ratio">
            <button type="button" class="fortune-zoom-ratio-current fortune-zoom-button" aria-haspopup="menu"
              aria-expanded={menu?.type === 'zoom'} onclick={() => menu = menu?.type === 'zoom' ? null : {type: 'zoom'}}>
              {Math.round((view?.zoom ?? 1) * 100)}%
            </button>
            {#if menu?.type === 'zoom'}
              <div class="fortune-zoom-ratio-menu" role="menu">
                {#each presets as scale}
                  <button type="button" role="menuitem" class="fortune-zoom-ratio-item" onclick={() => zoom(scale)}>
                    <span class="fortune-zoom-ratio-text">{scale * 100}%</span>
                  </button>
                {/each}
              </div>
            {/if}
          </div>
          <button type="button" class="fortune-zoom-button" aria-label={view?.info.zoomIn} onclick={() => zoom(view.zoom + 0.1)}><svg aria-hidden="true" width="16" height="16" viewBox="0 0 16 16"><path d="M8 1.715v12.571M1.714 8h12.572" stroke="#666" stroke-width="1.714"/></svg></button>
        </aside>
      </div>
    </div>
  {/if}
  {#if menu?.type === 'find'}
    <div role="dialog" aria-label={view.findLabels.find} id="fortune-search-replace" class="fortune-dialog">
      <div class="tabBox"><span class="on">{view.findLabels.find}</span></div>
      <form class="ctBox" onsubmit={event => { event.preventDefault(); find(false); }}>
        <div class="row">
          <div class="inputBox"><label class="textboxs">{view.findLabels.findTextbox}
            <input bind:this={searchField} bind:value={query} spellcheck="false"/>
          </label></div>
          <div class="checkboxs">
            {#each [['regCheck','regexTextbox'], ['wordCheck','wholeTextbox'], ['caseCheck','distinguishTextbox']] as [key, label]}
              <div><label><input type="checkbox" bind:checked={checks[key]}/>{view.findLabels[label]}</label></div>
            {/each}
          </div>
        </div>
        <div class="btnBox">
          <button type="button" class="fortune-message-box-button button-default" onclick={() => find(true)}>{view.findLabels.allFindBtn}</button>
          <button type="submit" class="fortune-message-box-button button-default">{view.findLabels.findBtn}</button>
          <button type="button" class="fortune-message-box-button button-default" onclick={() => { menu = null; surface.focus(); }}>{view.buttons.close}</button>
        </div>
      </form>
      {#if found?.message}<p role="status">{found.message}</p>{/if}
      {#if found?.hits.length}
        <div id="searchAllbox"><div class="boxMain">
          {#each found.hits as hit (hit.cellPosition)}
            <button type="button" class="boxItem" onclick={() => { workbook.goTo(hit); render(); }}>
              <span>{hit.sheetName}</span><span>{hit.cellPosition}</span><span>{hit.value}</span>
            </button>
          {/each}
        </div></div>
      {/if}
    </div>
  {:else if menu?.type === 'copy'}
    <div bind:this={copyMenu} class="fortune-context-menu" role="menu" style:left={menu.left + 'px'} style:top={menu.top + 'px'}>
      <button type="button" role="menuitem" onclick={copyFromMenu}>{view.info.copy}</button>
    </div>
  {/if}
</div>

<style>
  .grid-frame {
    position: relative;
    display: grid;
    grid-template: minmax(0, 1fr) 12px / minmax(0, 1fr) 12px;
    min-height: 0;
    min-width: 0;
  }
  .grid-viewport { position: relative; min-width: 0; min-height: 0; overflow: hidden; }
  .fortune-sheet-overlay { inset: 0; touch-action: none; user-select: none; }
  .selection-layer { position: absolute; right: 0; bottom: 0; overflow: hidden; pointer-events: none; }
  .grid-column-header, .grid-row-header { position: absolute; overflow: hidden; pointer-events: none; }
  .grid-column-header { top: 0; right: 0; }
  .grid-row-header { left: 0; bottom: 0; }
  #fortune-search-replace { top: 30px; left: 50%; transform: translateX(-50%); }
  .grid-scroll-x { grid-row: 2; grid-column: 1; overflow: auto hidden; }
  .grid-scroll-y { grid-row: 1; grid-column: 2; overflow: hidden auto; }
  .grid-scroll-x > div { height: 1px; }
  .grid-scroll-y > div { width: 1px; }
  .grid-scroll-x::-webkit-scrollbar { height: 12px; }
  .grid-scroll-y::-webkit-scrollbar { width: 12px; }
  .fortune-container button { color: inherit; font: inherit; border: 0; background: transparent; cursor: pointer; padding: 0; }
  .fortune-container .fortune-zoom-ratio-item { display: block; width: 100%; text-align: left; }
  .fortune-container .fortune-context-menu button { padding: 4px 18px; min-width: 84px; text-align: left; }
  .luckysheet-sheets-item-name { pointer-events: none; }
  .fortune-zoom-container button:focus-visible, [role=tab]:focus-visible { outline: 2px solid #0188fb; outline-offset: -2px; }
</style>
