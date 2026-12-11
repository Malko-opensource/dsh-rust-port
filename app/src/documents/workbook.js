// Read-only binding for FortuneSheet 1.0.4. Workbook.css contains its MIT license.
import {
  api, Canvas, defaultContext, defaultSettings, ensureSheetIndex, initSheetIndex,
  getSheetIndex, initFreeze, updateContextWithCanvas, updateContextWithSheetData,
  normalizeSelection, mergeBorder, mergeMoveMain, colLocation, rowLocation, fixPositionOnFrozenCells,
  fixColumnStyleOverflowInFreeze, fixRowStyleOverflowInFreeze, getRangetxt, isInlineStringCell,
  getInlineStringNoStyle, valueShowEs, locale, selectAll, moveHighlightRange, handleArrowKey,
  hideCRCount, moveHighlightCell, handleWithCtrlOrMetaKey, handleKeydownForZoom, handleGlobalWheel,
  rangeValueToHtml, searchNext, searchAll, scrollToHighlightCell, MAX_ZOOM_RATIO, MIN_ZOOM_RATIO,
} from '@fortune-sheet/core';

const range = (a, b) => [Math.min(a, b), Math.max(a, b)];

// Each axis has one scrollable section plus an optional frozen section to overpaint.
function paneAxis(scroll, header, frozen) {
  if (!frozen) return [{scroll, offset: header}];
  const [edge, , origin] = frozen;
  return [{scroll: scroll + edge - origin, offset: header + edge - origin},
    {scroll: origin, offset: header, size: edge}];
}

export function createWorkbook(data, lang, elements) {
  const {canvas, viewport, scrollX, scrollY, surface} = elements;
  const cache = {undoList: [], redoList: []};
  const ctx = defaultContext({globalCache: cache, canvas: {current: canvas}, cellArea: {current: surface},
    cellInput: {current: null}, fxInput: {current: elements.fx}, workbookContainer: {current: elements.root},
    scrollbarX: {current: scrollX}, scrollbarY: {current: scrollY}});
  Object.assign(ctx, {allowEdit: false, lang, defaultrowNum: defaultSettings.row,
    defaultcolumnNum: defaultSettings.column, defaultFontSize: defaultSettings.defaultFontSize});
  ctx.luckysheetfile = data.map(sheet => ({...sheet}));
  ensureSheetIndex(ctx.luckysheetfile, defaultSettings.generateSheetId);
  const sheets = ctx.luckysheetfile.filter(sheet => sheet.hide !== 1).sort((a, b) => a.order - b.order);
  const {info, button: buttons, findAndReplace: findLabels} = locale(ctx);
  let sheet, painter;
  const records = new Map();

  function resize() {
    ctx.devicePixelRatio = window.devicePixelRatio || 1;
    updateContextWithCanvas(ctx, canvas, viewport);
    if (!sheet) return;
    scrollX.firstElementChild.style.width = ctx.ch_width + 'px';
    scrollY.firstElementChild.style.height = ctx.rh_height + 'px';
    syncScroll();
  }

  function layout() {
    ctx.zoomRatio = sheet.zoomRatio ?? 1;
    updateContextWithSheetData(ctx, sheet.data);
    initFreeze(ctx, cache, sheet.id);
    resize();
  }

  function activate(id) {
    if (id === sheet?.id) return;
    if (sheet) records.set(sheet.id, {selection: ctx.luckysheet_select_save, left: ctx.scrollLeft, top: ctx.scrollTop});
    const index = getSheetIndex(ctx, id);
    sheet = ctx.luckysheetfile[index];
    ctx.currentSheetId = id;
    ctx.rowHeaderWidth = defaultSettings.rowHeaderWidth * (sheet.zoomRatio ?? 1);
    ctx.columnHeaderHeight = defaultSettings.columnHeaderHeight * (sheet.zoomRatio ?? 1);
    if (!sheet.data?.length) api.initSheetData(ctx, index, sheet);
    ctx.config = sheet.config ?? {};
    ctx.defaultrowlen = sheet.defaultRowHeight ?? defaultSettings.defaultRowHeight;
    ctx.defaultcollen = sheet.defaultColWidth ?? defaultSettings.defaultColWidth;
    ctx.showGridLines = sheet.showGridLines !== false && sheet.showGridLines !== 0;
    const previous = records.get(id);
    // normalizeSelection writes pixel geometry into the owned selection.
    ctx.luckysheet_select_save = previous?.selection ?? (sheet.luckysheet_select_save ?? [
      {row: [0, 0], column: [0, 0], row_focus: 0, column_focus: 0}
    ]).map(item => ({...item, row: [...item.row], column: [...item.column]}));
    ctx.scrollLeft = previous?.left ?? 0;
    ctx.scrollTop = previous?.top ?? 0;
    delete cache.visibleRowsUnique;
    delete cache.visibleColumnsUnique;
    clearTimeout(painter?.measureTextCacheTimeOut);
    painter = new Canvas(canvas, ctx);
    layout();
  }

  function syncScroll() {
    scrollX.scrollLeft = ctx.scrollLeft;
    scrollY.scrollTop = ctx.scrollTop;
    readScroll();
  }

  function readScroll() {
    ctx.scrollLeft = scrollX.scrollLeft;
    ctx.scrollTop = scrollY.scrollTop;
  }

  function wheel(event) {
    if (!sheet) return;
    handleGlobalWheel(ctx, event, cache, scrollX, scrollY);
    readScroll();
  }

  function zoom(value) {
    value = Number(value.toFixed(1));
    if (!sheet || value < MIN_ZOOM_RATIO || value > MAX_ZOOM_RATIO) return;
    sheet.zoomRatio = value;
    layout();
  }

  if (sheets.length) {
    initSheetIndex(ctx);
    activate(ctx.currentSheetId);
  }
  const freeze = () => cache.freezen?.[ctx.currentSheetId];

  function draw() {
    if (!sheet || !canvas.width || !canvas.height) return;
    const x = paneAxis(ctx.scrollLeft, ctx.rowHeaderWidth, freeze()?.vertical?.freezenverticaldata);
    const y = paneAxis(ctx.scrollTop, ctx.columnHeaderHeight, freeze()?.horizontal?.freezenhorizontaldata);
    for (const column of x) {
      for (const row of y) painter.drawMain({scrollWidth: column.scroll, scrollHeight: row.scroll,
        offsetLeft: column.offset, offsetTop: row.offset, drawWidth: column.size, drawHeight: row.size,
        clear: column === x[0] && row === y[0]});
    }
    for (const part of x) painter.drawColumnHeader(part.scroll, part.size, part.offset);
    for (const part of y) painter.drawRowHeader(part.scroll, part.size, part.offset);
  }

  function hit(event) {
    const rect = surface.getBoundingClientRect();
    const x = event.clientX - rect.left - ctx.rowHeaderWidth;
    const y = event.clientY - rect.top - ctx.columnHeaderHeight;
    const pos = fixPositionOnFrozenCells(freeze(), x + ctx.scrollLeft, y + ctx.scrollTop, x, y);
    return {r: rowLocation(Math.max(1, pos.y), ctx.visibledatarow)[2],
      c: colLocation(Math.max(1, pos.x), ctx.visibledatacolumn)[2],
      header: x < 0 && y < 0 ? 'all' : x < 0 ? 'row' : y < 0 ? 'column' : null};
  }

  function select(anchor, end, previous = []) {
    if (anchor.header === 'all') { selectAll(ctx); return; }
    const anchorMerge = mergeBorder(ctx, sheet.data, anchor.r, anchor.c);
    const rf = anchorMerge?.row[2] ?? anchor.r;
    const cf = anchorMerge?.column[2] ?? anchor.c;
    let rows = anchor.header === 'column' ? [0, sheet.data.length - 1] : range(rf, end.r);
    let cols = anchor.header === 'row' ? [0, sheet.data[0].length - 1] : range(cf, end.c);
    const expanded = mergeMoveMain(ctx, cols, rows, {row_focus: rf, column_focus: cf}, 0, 0, 0, 0);
    if (expanded) [cols, rows] = expanded;
    ctx.luckysheet_select_save = [...previous, {row: rows, column: cols, row_focus: rf, column_focus: cf}];
    normalizeSelection(ctx, ctx.luckysheet_select_save);
  }

  function startSelection(point, extend, append) {
    const saved = ctx.luckysheet_select_save;
    const last = saved.at(-1);
    const anchor = extend && last ? {r: last.row_focus, c: last.column_focus, header: point.header} : point;
    const previous = append ? [...saved] : extend ? saved.slice(0, -1) : [];
    select(anchor, point, previous);
    return end => select(anchor, end, previous);
  }

  function contains(point) {
    return (ctx.luckysheet_select_save ?? []).some(({row, column}) =>
      point.r >= row[0] && point.r <= row[1] && point.c >= column[0] && point.c <= column[1]);
  }

  function navigate(event) {
    if (!sheet) return false;
    const nextZoom = handleKeydownForZoom(event, ctx.zoomRatio);
    if (nextZoom !== ctx.zoomRatio) { zoom(nextZoom); return true; }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'a') selectAll(ctx);
    else if (/^Arrow(Left|Right|Up|Down)$/.test(event.key)) {
      if (event.ctrlKey || event.metaKey) handleWithCtrlOrMetaKey(ctx, cache, event);
      else if (event.shiftKey) {
        const horizontal = event.key === 'ArrowLeft' || event.key === 'ArrowRight';
        const step = (event.key === 'ArrowLeft' || event.key === 'ArrowUp' ? -1 : 1) * hideCRCount(ctx, event.key);
        moveHighlightRange(ctx, horizontal ? 'right' : 'down', step, 'rangeOfSelect');
      } else handleArrowKey(ctx, event);
    } else if (event.key === 'Tab') moveHighlightCell(ctx, 'right', event.shiftKey ? -1 : 1, 'rangeOfSelect');
    else return false;
    syncScroll();
    return true;
  }

  function find(text, options, all) {
    if (!text) return {message: findLabels.searchInputTip, hits: []};
    let message, hits = [];
    if (all) {
      hits = searchAll(ctx, text, options);
      if (!hits.length) message = findLabels.noFindTip;
    } else message = searchNext(ctx, text, options);
    normalizeSelection(ctx, ctx.luckysheet_select_save);
    syncScroll();
    return {message, hits};
  }

  function goTo(hit) {
    select(hit, hit);
    scrollToHighlightCell(ctx, hit.r, hit.c);
    syncScroll();
  }

  function copyPayload() {
    const ranges = ctx.luckysheet_select_save;
    if (!sheet || !ranges?.length) return;
    const html = rangeValueToHtml(ctx, ctx.currentSheetId, ranges);
    if (!html) return;
    // Match FortuneSheet's rectangular HTML layout, including merged cells.
    // A template keeps workbook text and any markup out of the live document.
    const template = document.createElement('template');
    template.innerHTML = html;
    const text = Array.from(template.content.querySelectorAll('tr'), row =>
      Array.from(row.cells, cell => cell.textContent).join('\t')).join('\n');
    return {text, html};
  }

  function snapshot() {
    const selection = ctx.luckysheet_select_save ?? [];
    const last = selection.at(-1), first = selection[0];
    const r = first?.row_focus, c = first?.column_focus;
    const cell = sheet?.data?.[r]?.[c];
    const formula = !cell ? '' : isInlineStringCell(cell) ? getInlineStringNoStyle(r, c, sheet.data)
      : cell.f || valueShowEs(r, c, sheet.data);
    const merged = last && ctx.config.merge?.[last.row_focus + '_' + last.column_focus];
    const address = last ? getRangetxt(ctx, ctx.currentSheetId, merged
      ? {row: [last.row_focus, last.row_focus], column: [last.column_focus, last.column_focus]} : last) : '';
    const boxes = selection.map(s => {
      const box = {left: s.left_move, top: s.top_move, width: s.width_move, height: s.height_move,
        ...fixColumnStyleOverflowInFreeze(ctx, ...s.column, freeze()), ...fixRowStyleOverflowInFreeze(ctx, ...s.row, freeze())};
      return {...box, left: box.left - ctx.scrollLeft, top: box.top - ctx.scrollTop};
    });
    return {sheets, info, buttons, findLabels, sheet, id: sheet?.id, zoom: ctx.zoomRatio, address, formula: String(formula ?? ''),
      text: String(cell?.m ?? cell?.v ?? ''), boxes, headerWidth: ctx.rowHeaderWidth, headerHeight: ctx.columnHeaderHeight,
      rows: ctx.visibledatarow.length, columns: ctx.visibledatacolumn.length};
  }

  return {activate, zoom, resize, draw, readScroll, wheel, hit, contains, startSelection, navigate, find, goTo, copyPayload, snapshot,
    dispose() { clearTimeout(painter?.measureTextCacheTimeOut); }};
}
