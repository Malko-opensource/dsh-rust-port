import {Canvas} from '@fortune-sheet/core';
import {createRawSnippet, flushSync, tick} from 'svelte';
import {afterEach, expect, it, vi} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import ExcelBody from '../../app/src/documents/ExcelBody.svelte';
import LazyExcelBody from '../../app/src/documents/LazyExcelBody.svelte';
import Workbook from '../../app/src/documents/Workbook.svelte';

const parser = vi.hoisted(() => vi.fn());
vi.mock('../../app/src/documents/excel/parse.js', () => ({parseExcel: parser}));
const windows = it.runIf(process.platform === 'win32');
const bytes = n => ({kind: 'bytes', data: Uint8Array.of(n)});
const limits = {maxBytes: 1024, maxCells: 200, timeoutMs: 1000};
const translate = language => (key, args) => ({language, featureSeparator: ', ', unsupportedNotice: args?.features}[key] ?? key);
const t = translate('en');
const loading = createRawSnippet(() => ({render: () => '<span role="status">loading</span>'}));
const bodyProps = {content: bytes(1), format: 'xlsx', limits, t, loading};
const result = sheets => ({sheets, missingResults: 0, unsupportedFeatures: []});
const cell = (r, c, value) => ({r, c, v: value});
function sheets() {
  return [
    {name: 'First', id: 'first', row: 10, column: 10, order: 0, status: 1, config: {}, celldata: [
      cell(0, 0, {f: '=2+3', v: 8, m: '8', ct: {t: 'n', fa: 'General'}}),
      cell(0, 1, {v: '<img> &amp;', m: '<img> &amp;', ct: {t: 's', fa: 'General'}}),
    ]},
    {name: 'Hidden', id: 'hidden', hide: 1, row: 2, column: 2, order: 1, celldata: []},
    {name: 'Merged', id: 'second', order: 2, row: 4, column: 4,
      luckysheet_select_save: [{row: [0, 0], column: [0, 1], row_focus: 0, column_focus: 0}],
      frozen: {type: 'rangeBoth', range: {row_focus: 0, column_focus: 0}},
      config: {merge: {'0_0': {r: 0, c: 0, rs: 1, cs: 2}}, rowlen: {0: 30}, columnlen: {0: 80}},
      celldata: [cell(0, 0, {v: 'Combined', m: 'Combined', mc: {r: 0, c: 0, rs: 1, cs: 2}}),
        cell(0, 1, {mc: {r: 0, c: 0}})]},
  ];
}
const mounted = [];
function attach(Component, props) {
  const host = document.body.appendChild(document.createElement('div'));
  const view = mountComponent(Component, host, props);
  let destroyed = false;
  const destroy = async () => {
    if (destroyed) return;
    destroyed = true;
    await view.destroy();
    host.remove();
  };
  mounted.push(destroy);
  return {host, update: view.update, destroy};
}
async function settle() { await tick(); flushSync(); }
function press(el, key, options = {}) {
  el.dispatchEvent(new KeyboardEvent('keydown', {key, bubbles: true, cancelable: true, ...options}));
  flushSync();
}
function pointer(el, type, options = {}) {
  const event = new MouseEvent(type, {bubbles: true, cancelable: true, ...options});
  for (const [key, value] of Object.entries({pointerId: 5, pointerType: 'mouse', isPrimary: true})) {
    Object.defineProperty(event, key, {value});
  }
  el.dispatchEvent(event);
  flushSync();
}
function withObserver() {
  const observers = [];
  vi.stubGlobal('ResizeObserver', class {
    constructor(callback) {
      this.observe = vi.fn();
      this.disconnect = vi.fn();
      observers.push({callback, observer: this});
    }
  });
  return observers;
}
afterEach(async () => {
  while (mounted.length) await mounted.pop()();
  parser.mockReset();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

windows('cancels replaced bytes, maps parser failures, retries and disconnects pane observers', async () => {
  const observers = withObserver();
  const old = Promise.withResolvers();
  parser.mockReturnValueOnce(old.promise).mockRejectedValueOnce(new Error('encoding'))
    .mockResolvedValueOnce(result(sheets())).mockResolvedValueOnce(result(sheets()));
  const {host, update, destroy} = attach(ExcelBody, bodyProps);
  expect(host.querySelector('[role=status]').textContent).toBe('loading');
  const firstSignal = parser.mock.calls[0][3];
  update({content: bytes(2)});
  await settle();
  expect(firstSignal.aborted).toBe(true);
  expect(host.querySelector('[role=alert]').textContent).toContain('encoding');
  old.resolve(result(sheets()));
  await settle();
  expect(host.querySelector('[role=grid]')).toBeNull();
  host.querySelector('button').click();
  await settle();
  const grid = host.querySelector('[role=grid]');
  expect(grid).toBeTruthy();
  const {callback, observer} = observers[0];
  expect(observer.observe.mock.calls[0][0].contains(grid)).toBe(true);
  const resize = vi.spyOn(window, 'dispatchEvent');
  callback([]);
  expect(resize).toHaveBeenCalledWith(expect.objectContaining({type: 'resize'}));
  expect(host.querySelector('[role=grid]')).toBe(grid);
  expect(parser).toHaveBeenCalledTimes(3);
  update({content: bytes(3)});
  await settle();
  expect(observer.disconnect).toHaveBeenCalledOnce();
  expect(observers).toHaveLength(2);
  await destroy();
  expect(observers[1].observer.disconnect).toHaveBeenCalledOnce();
  expect(parser.mock.calls[3][3].aborted).toBe(true);
});

windows('exposes only detected omissions, shows a portaled formula warning, and rejects non-byte content', async () => {
  withObserver();
  parser.mockResolvedValueOnce({...result(sheets()), unsupportedFeatures: ['charts', 'images']})
    .mockResolvedValueOnce(result([{name: 'Empty', row: 1, column: 1, celldata: []}]));
  const {host, update} = attach(ExcelBody, {...bodyProps, content: {kind: 'text', text: ''}});
  expect(host.querySelector('[role=alert]').textContent).toBe('invalid');
  expect(parser).not.toHaveBeenCalled();
  update({content: bytes(1)});
  await settle();
  expect(host.querySelector('[role=note]').textContent).toBe('charts, images');
  const warning = host.querySelector('[data-excel-formula-warning]');
  expect(warning.getAttribute('aria-label')).toBe('formulaWarning');
  warning.click();
  await settle();
  expect(document.querySelector('[role=tooltip]').textContent).toBe('formulaWarning');
  expect(host.querySelector('[role=tooltip]')).toBeNull();
  pointer(document.body, 'pointerdown');
  expect(document.querySelector('[role=tooltip]')).toBeNull();
  update({content: bytes(2)});
  await settle();
  expect(host.querySelector('[role=note]')).toBeNull();
  expect(host.querySelector('[data-excel-formula-warning]')).toBeNull();
});

for (const extension of ['xlsx', 'xls', 'csv', 'tsv']) {
  windows('lazily opens the ' + extension + ' parser and rekeys the workbook when the language changes', async () => {
    parser.mockResolvedValue(result(sheets()));
    const {host, update} = attach(LazyExcelBody, {...bodyProps,
      resourceAddress: 'dsh-resource://file/session/s/book.' + extension});
    await vi.waitFor(() => expect(host.querySelector('[role=grid]')).toBeTruthy());
    expect(parser.mock.calls[0][1]).toBe(extension);
    const grid = host.querySelector('[role=grid]');
    update({t: translate('zh')});
    expect(host.querySelector('[role=grid]')).not.toBe(grid);
    expect(parser).toHaveBeenCalledOnce();
  });
}

windows('reads cached formula values, copies escaped HTML, selects by pointer and restores sheet selection', async () => {
  const {host} = attach(Workbook, {data: sheets(), lang: 'en'});
  const viewport = host.querySelector('.grid-viewport');
  Object.defineProperties(viewport, {clientWidth: {value: 400}, clientHeight: {value: 200}});
  // This suite exercises the live selection and copy operations. The following
  // canvas suite separately checks the draw calls sent to FortuneSheet.
  vi.spyOn(Canvas.prototype, 'drawMain').mockImplementation(() => {});
  vi.spyOn(Canvas.prototype, 'drawColumnHeader').mockImplementation(() => {});
  vi.spyOn(Canvas.prototype, 'drawRowHeader').mockImplementation(() => {});
  window.dispatchEvent(new Event('resize'));
  const grid = host.querySelector('[role=grid]');
  const address = () => host.querySelector('.fortune-name-box').textContent;
  const formula = () => host.querySelector('.fortune-fx-input').textContent;
  const tabs = host.querySelectorAll('[role=tab]');
  expect(Array.from(tabs, tab => tab.textContent.trim())).toEqual(['First', 'Merged']);
  expect(address()).toBe('A1');
  expect(formula()).toBe('=2+3');
  expect(grid.querySelector('[role=gridcell]').textContent).toContain('8');
  press(grid, 'Delete');
  press(grid, 'z');
  expect(formula()).toBe('=2+3');
  press(grid, 'ArrowRight', {shiftKey: true});
  expect(address()).toBe('A1:B1');
  const copy = new Event('copy', {bubbles: true, cancelable: true});
  const payload = new Map();
  Object.defineProperty(copy, 'clipboardData', {value: {setData: (type, value) => payload.set(type, value)}});
  grid.dispatchEvent(copy);
  expect(payload.get('text/plain')).toBe('8\t<img> &amp;');
  expect(payload.get('text/html')).toContain('&lt;img&gt; &amp;amp;');
  expect(copy.defaultPrevented).toBe(true);

  vi.spyOn(grid, 'getBoundingClientRect').mockReturnValue({left: 0, top: 0, width: 400, height: 200});
  pointer(grid, 'pointerdown', {clientX: 130, clientY: 29});
  pointer(grid, 'pointerup', {clientX: 130, clientY: 29});
  expect(address()).toBe('B1');
  expect(formula()).toBe('<img> &amp;');
  expect(host.querySelector('img')).toBeNull();
  grid.dispatchEvent(new MouseEvent('contextmenu', {clientX: 130, clientY: 29, bubbles: true, cancelable: true}));
  flushSync();
  expect(host.querySelectorAll('[role=menuitem]')).toHaveLength(1);
  expect(host.querySelector('[role=menuitem]').textContent).toBe('Copy');
  press(grid, 'Escape');
  expect(host.querySelector('[role=menu]')).toBeNull();

  press(grid, 'f', {ctrlKey: true});
  await settle();
  const dialog = host.querySelector('[role=dialog]');
  const field = dialog.querySelector('input:not([type=checkbox])');
  expect(document.activeElement).toBe(field);
  field.value = '8';
  field.dispatchEvent(new Event('input', {bubbles: true}));
  dialog.querySelector('form').dispatchEvent(new Event('submit', {bubbles: true, cancelable: true}));
  await settle();
  expect(address()).toBe('A1');
  press(field, 'Escape');
  expect(host.querySelector('[role=dialog]')).toBeNull();
  press(grid, 'ArrowRight');

  tabs[1].click();
  await settle();
  expect(address()).toBe('A1');
  expect(formula()).toBe('Combined');
  press(grid, 'ArrowRight');
  expect(address()).toBe('C1');
  tabs[0].click();
  await settle();
  expect(address()).toBe('B1');
  tabs[1].click();
  await settle();
  expect(address()).toBe('C1');
});

windows('feeds pane bounds, DPI, frozen splits, pixel panning and zoom into the core canvas', async () => {
  const draw = vi.spyOn(Canvas.prototype, 'drawMain').mockImplementation(() => {});
  vi.spyOn(Canvas.prototype, 'drawRowHeader').mockImplementation(() => {});
  vi.spyOn(Canvas.prototype, 'drawColumnHeader').mockImplementation(() => {});
  const {host} = attach(Workbook, {data: sheets(), lang: 'en'});
  const viewport = host.querySelector('.grid-viewport');
  Object.defineProperties(viewport, {clientWidth: {value: 280}, clientHeight: {value: 160}});
  vi.stubGlobal('devicePixelRatio', 2);
  window.dispatchEvent(new Event('resize'));
  expect(host.querySelector('canvas').width).toBe(560);
  expect(host.querySelector('canvas').height).toBe(320);
  expect(draw.mock.calls.at(-1)[0]).toMatchObject({scrollWidth: 0, scrollHeight: 0, clear: true});
  const grid = host.querySelector('[role=grid]');
  const x = host.querySelector('.grid-scroll-x'), y = host.querySelector('.grid-scroll-y');
  for (const [el, name] of [[x, 'scrollLeft'], [y, 'scrollTop']]) {
    let offset = 10;
    Object.defineProperty(el, name, {get: () => offset, set: v => { offset = Math.max(0, v); }});
  }
  grid.dispatchEvent(new WheelEvent('wheel', {deltaX: -100, deltaY: -100, deltaMode: 0, cancelable: true}));
  expect(draw.mock.calls.at(-1)[0]).toMatchObject({scrollWidth: 0, scrollHeight: 0});
  grid.dispatchEvent(new WheelEvent('wheel', {deltaX: 12, deltaY: 14, deltaMode: 0, cancelable: true}));
  expect(draw.mock.calls.at(-1)[0]).toMatchObject({scrollWidth: 12, scrollHeight: 14});
  draw.mockClear();
  host.querySelectorAll('[role=tab]')[1].click();
  await settle();
  expect(draw).toHaveBeenCalledTimes(4);
  expect(draw.mock.calls.at(-1)[0]).toMatchObject({drawWidth: 81, drawHeight: 31});
  host.querySelector('.fortune-zoom-ratio-current').click();
  flushSync();
  const scale = Array.from(host.querySelectorAll('[role=menuitem]')).find(node => node.textContent.trim() === '150%');
  scale.click();
  await settle();
  expect(host.querySelector('.fortune-zoom-ratio-current').textContent.trim()).toBe('150%');
  expect(draw.mock.calls.at(-1)[0]).toMatchObject({drawWidth: 122, drawHeight: 47});
  host.querySelectorAll('[role=tab]')[0].click();
  await settle();
  expect(draw.mock.calls.at(-1)[0]).toMatchObject({scrollWidth: 12, scrollHeight: 14});
});
