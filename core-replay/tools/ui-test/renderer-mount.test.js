import {it,expect,vi} from 'vitest';
import {flushSync} from 'svelte';
import {Context} from '../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import * as modulePlugin from '../../app/src/client-modules/packages/client/modules/src/client/index.js';
import {packageIds} from '../../app/src/packaged-module-catalog.js';
import {startDesktopModules} from '../../app/src/desktop-modules.js';
import {installDesktopServices} from '../../app/src/desktop-services.js';
import {BootPage} from '../../app/src/ported/packages/client/web/src/boot-page.ts';
import {mountClient} from '../../app/src/client-modules/packages/client/web/src/mount.js';
import ResponsiveProbe from './ResponsiveProbe.svelte';
import {RendererModules} from '../../app/src/renderer-modules.js';
import {installRenderer, UiRenderer} from '../../app/src/renderer.js';
import RootOutlet from '../../app/src/RootOutlet.svelte';
import Probe from './RendererDocumentProbe.svelte';

const graphFor = (...ids) => ({
  rev:'fixture',
  entries:ids.map(id=>({id,url:'row/'+id,rev:'fixture',immediately:id===packageIds.moduleSystem})),
  batches:ids.map(id=>({phase:id===packageIds.moduleSystem?'bootstrap':'application',url:'batch/'+id,entries:[id],rev:'fixture'})),
});
const readGraph = async () => graphFor(packageIds.moduleSystem,packageIds.resources);

it('mounts through the owned service, resolves root standard props in each document and cleans up in order',async () => {
  const pageState = {};
  const loaded = await startDesktopModules(pageState,readGraph);
  const ctx = new Context();
  const frame = document.createElement('iframe');
  document.body.append(frame);
  let close;
  try {
    const modules = loaded.modules;
    const resourcePlugin = await modules.import(packageIds.resources);
    expect(await modules.import(packageIds.resources)).toBe(resourcePlugin);
    expect(pageState.__ModuleLoader__.mode).toBe('live');
    await expect(startDesktopModules(pageState)).rejects.toThrow(/after module-system boot/);
    ctx.provide('modules',modules);
    const styles = new RendererModules(modules);
    const slots = new SlotRegistry(ctx);
    const capture = vi.fn();
    const cleanup = vi.fn(() => slots.hostFace().entriesOf('root').length);
    resourcePlugin.apply(ctx);
    installRenderer(ctx,{renderRoot:(registry,owner)=>({component:RootOutlet,props:{registry,owner}})},styles);
    const renderer = ctx.uiRenderer;
    const page = frame.contentDocument;
    const target = page.createElement('main');
    target.innerHTML = '<div data-dsh-boot=""><b>Loading</b></div>';
    page.body.append(target);
    let width = 800;
    Object.defineProperties(page.documentElement,{clientWidth:{get:()=>width},clientHeight:{get:()=>500}});
    expect(() => renderer.mount(target)).toThrow(/'root' has no registration/);
    expect(target.querySelector('[data-dsh-boot]')?.textContent).toBe('Loading');
    expect(slots.hostFace().root.getSnapshot().props.useDocumentViewport).toBeUndefined();
    slots.register({name:'root',inject:()=>({capture,cleanup})},Probe);
    close = renderer.mount(target);
    const output = page.body.querySelector('output');
    expect(output.textContent).toBe('800×500');
    expect(target.querySelector('[data-dsh-boot]')).toBeNull();
    expect(target.contains(output)).toBe(false);
    expect(output.closest('[data-document-portal]').dataset.plugin).toBe('probe');
    expect(()=>renderer.mount(target)).toThrow(/already mounted/);
    width = 600;
    flushSync(()=>window.dispatchEvent(new Event('resize')));
    expect(output.textContent).toBe('800×500');
    flushSync(()=>frame.contentWindow.dispatchEvent(new frame.contentWindow.Event('resize')));
    expect(output.textContent).toBe('600×500');
    page.body.dispatchEvent(new frame.contentWindow.KeyboardEvent('keydown',{key:'Escape',bubbles:true}));
    expect(capture).toHaveBeenCalledOnce();
    const old = close;
    close();
    expect(cleanup).toHaveBeenCalledOnce();
    expect(page.body.querySelector('output')).toBeNull();
    expect(slots.hostFace().root.getSnapshot().props.useDocumentViewport).toBeUndefined();
    close = renderer.mount(target);
    old();
    expect(page.body.querySelector('output')).not.toBeNull();
    await ctx.fiber.dispose();
    expect(cleanup.mock.results.map(call => call.value)).toEqual([1,1]);
    expect(page.body.querySelector('output')).toBeNull();
    expect(()=>renderer.mount(target)).toThrow(/disposed/);
  } finally {
    close?.(); frame.remove(); await ctx.fiber.dispose(); await loaded.dispose();
  }
  expect(pageState.__ModuleLoader__).toBeUndefined();
});

it('rethrows the initial component error and leaves the boot page available for retry', () => {
  const target = document.createElement('main');
  target.innerHTML = '<div data-dsh-boot>Loading</div>';
  const renderer = new UiRenderer();
  const failure = Error('fixture component setup failed');
  try {
    expect(() => renderer.mount(target, () => { throw failure; })).toThrow(failure);
    expect(target.querySelector('[data-dsh-boot]')?.textContent).toBe('Loading');
    const close = renderer.mount(target, () => {});
    expect(target.querySelector('[data-dsh-boot]')).toBeNull();
    close();
  } finally { renderer.dispose(); }
});

it('returns a synchronous component cleanup failure to the caller and releases the mount', () => {
  const renderer = new UiRenderer();
  const target = document.createElement('main');
  const failure = Error('fixture layout cleanup failed');
  const close = renderer.mount(target, Probe, {
    useDocumentPortal: () => () => {},
    useDocumentViewport: () => ({width:1,height:1}),
    cleanup() { throw failure; },
  });
  try {
    let caught;
    try { close(); } catch (error) { caught = error; }
    expect(caught).toBeInstanceOf(AggregateError);
    expect(caught.message).toBe('renderer: unmount cleanup failed');
    expect(caught.errors).toContain(failure);
    expect(() => close()).not.toThrow();
    renderer.mount(target, () => {})();
  } finally { renderer.dispose(); }
});

it('reports a missing root once when registrations are withdrawn from a live renderer', async () => {
  const target = document.createElement('main');
  const ctx = new Context();
  const slots = new SlotRegistry(ctx);
  const report = vi.fn();
  const previous = Object.getOwnPropertyDescriptor(globalThis, 'reportError');
  Object.defineProperty(globalThis, 'reportError', {configurable:true, value:report});
  try {
    const drop = slots.register({name:'root'}, () => {});
    installRenderer(ctx, {
      renderRoot: (registry, owner) => ({component:RootOutlet,props:{registry,owner}}),
    }, new RendererModules());
    const close = ctx.uiRenderer.mount(target);
    drop();
    await vi.waitFor(() => expect(report).toHaveBeenCalledOnce());
    expect(report.mock.calls[0][0].message).toMatch(/before any 'root' registration/);
    close();
  } finally {
    try { await ctx.fiber.dispose(); } finally {
      if (previous) Object.defineProperty(globalThis, 'reportError', previous);
      else delete globalThis.reportError;
    }
  }
});

it('keeps a caller-owned queue and handles failed boot before retrying a packaged registration',async () => {
  const page = {__DSH_BOOT__:null};
  await expect(startDesktopModules(page)).rejects.toThrow(/boot|missing/i);
  expect(page.__ModuleLoader__).toBeUndefined();
  page.__DSH_BOOT__ = await readGraph();
  const {installModuleQueue} = await import('../../app/src/module-queue.js');
  const queue = installModuleQueue(page);
  queue.load({id:packageIds.moduleSystem, factory:() => modulePlugin});
  const exports = {marker:'preloaded'};
  queue.load({id:'@deepseek-ai/dsh-client-resources',factory:()=>exports});
  const loaded = await startDesktopModules(page);
  try { expect(await loaded.modules.import(packageIds.resources)).toBe(exports); }
  finally { await loaded.dispose(); }
  expect(page.__ModuleLoader__).toBe(queue);
});

it('keeps a disabled resource package out of the module table and propagates a native boot failure',async () => {
  const page = {};
  const denied = new Error('native profile failed');
  await expect(startDesktopModules(page,async()=>{throw denied;})).rejects.toBe(denied);
  expect(page.__ModuleLoader__).toBeUndefined();
  const loaded = await startDesktopModules(page,async()=>graphFor(packageIds.moduleSystem,packageIds.entryCustomization));
  try {
    expect(loaded.modules.manifest.plugins.some(row => row.id === packageIds.resources)).toBe(false);
    await expect(loaded.modules.import(packageIds.resources)).rejects.toThrow();
    expect((await loaded.modules.import(packageIds.entryCustomization)).apply).toBeTypeOf('function');
  } finally { await loaded.dispose(); }
});

it('waits for a renderer, follows its replacement and releases each responsive view', async () => {
  const query = '(max-width: 640px)';
  const lists = [];
  const previous = Object.getOwnPropertyDescriptor(window, 'matchMedia');
  Object.defineProperty(window, 'matchMedia', {configurable:true, value:media => {
    const listeners = new Set();
    const list = {
      media, matches:false, listeners,
      addEventListener:(_, listener) => listeners.add(listener),
      removeEventListener:(_, listener) => listeners.delete(listener),
    };
    lists.push(list);
    return list;
  }});
  const target = document.createElement('main');
  document.body.append(target);
  let loaded, services;
  try {
    loaded = await startDesktopModules({}, async () => graphFor(packageIds.moduleSystem,packageIds.responsive,packageIds.resources));
    services = installDesktopServices(undefined, {}, undefined, loaded, {registerWorkspace(scope) {
      scope.slots.register({name:'root',inject:()=>({query})}, ResponsiveProbe);
    }});
    await services.ready();
    await mountClient(services.ctx,target);
    expect(target.childElementCount).toBe(0);
    expect(services.ctx.get('uiResponsive')).toBeUndefined();
    expect(services.ctx.get('resources')).toBeUndefined();
    const renderer = await import('../../app/src/desktop-renderer.js');
    const first = services.ctx.plugin(renderer);
    await first.await();
    await vi.waitFor(() => expect(target.querySelector('output')?.textContent).toBe('miss'));
    expect(services.ctx.get('resources')).toBeDefined();
    const list = lists.find(item => item.media === query);
    expect(list.listeners.size).toBeGreaterThan(0);
    expect(target.querySelector('output').dataset.mobile).toMatch(/^(true|false)$/);
    flushSync(() => {
      list.matches = true;
      for (const change of [...list.listeners]) change();
    });
    expect(target.querySelector('output').textContent).toBe('match');
    const liveView = target.querySelector('output');
    const sibling = services.ctx.plugin(() => {});
    await sibling.await();
    await sibling.dispose();
    expect(target.querySelector('output')).toBe(liveView);
    expect(list.listeners.size).toBeGreaterThan(0);
    await first.dispose();
    await vi.waitFor(() => expect(target.querySelector('output')).toBeNull());
    expect(list.listeners.size).toBe(0);
    expect(services.ctx.get('resources')).toBeUndefined();
    await services.ctx.plugin(renderer);
    await vi.waitFor(() => expect(target.querySelector('output')?.textContent).toBe('miss'));
    expect(lists.filter(item => item.media === query)).toHaveLength(2);
  } finally {
    try { await services?.dispose(); } finally {
      await loaded?.dispose();
      target.remove();
      if (previous) Object.defineProperty(window,'matchMedia',previous);
      else delete window.matchMedia;
    }
  }
});

it.each([false,true])('keeps optional import failures in the roster and reports a required failure (%s)', async withRenderer => {
  const ids = [packageIds.moduleSystem,packageIds.responsive];
  if (withRenderer) ids.push(packageIds.renderer);
  const page = {__DSH_BOOT__:graphFor(...ids)};
  const {installModuleQueue} = await import('../../app/src/module-queue.js');
  const queue = installModuleQueue(page);
  queue.load({id:packageIds.moduleSystem, factory:() => modulePlugin});
  for (const id of ids.slice(1)) queue.load({id, factory() { throw Error('fixture import '+id); }});
  const target = document.createElement('main');
  const boot = new BootPage(target);
  const warning = vi.spyOn(console,'warn').mockImplementation(() => {});
  let loaded, services;
  try {
    loaded = await startDesktopModules(page);
    expect(loaded.modules.importError(packageIds.responsive)).toBeUndefined();
    services = installDesktopServices(undefined,{},undefined,loaded,{registerWorkspace() {}});
    if (withRenderer) {
      const failure = await services.ready().then(() => undefined, error => error.message);
      expect(loaded.modules.importError(packageIds.responsive)?.message).toContain('fixture import');
      expect(failure).toContain(packageIds.renderer+' (required)');
      expect(failure).toContain('fixture import '+packageIds.responsive);
      boot.fail(failure);
      expect(target.textContent).toContain(failure);
    } else {
      await services.ready();
      expect(warning.mock.calls.flat().join(' ')).toContain('fixture import '+packageIds.responsive);
      expect(target.querySelector('[data-dsh-boot-spinner]')).not.toBeNull();
    }
  } finally {
    warning.mockRestore();
    await services?.dispose();
    await loaded?.dispose();
    boot.dispose();
  }
});
