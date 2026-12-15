import {afterEach, expect, it, vi} from 'vitest';
import {createDesktopEntry} from '../../app/src/main.js';
import {BootPage} from '../../app/src/ported/packages/client/web/src/boot-page.ts';
import {installModuleQueue, modulesId} from '../../app/src/module-queue.js';
import * as modulePlugin from '../../app/src/client-modules/packages/client/modules/src/client/index.js';

const windows = it.runIf(process.platform === 'win32');
const renderer = '@deepseek-ai/dsh-client-ui-renderer';
function deferred() {
  let resolve;
  const promise = new Promise(done => { resolve = done; });
  return {promise, resolve};
}
function fixture(ids, immediate, transport) {
  const entries = ids.map((id, index) => ({id, url:'/row/'+index, rev:'1', immediately:immediate.includes(id)}));
  const batches = entries.map(({id}, index) => ({
    phase:id===modulesId?'bootstrap':'application', url:'/batch/'+index, rev:'1', entries:[id],
  }));
  const queue = installModuleQueue(window);
  queue.load({id:modulesId, factory:() => modulePlugin});
  vi.stubGlobal('__DSH_BOOT__', {rev:'1', entries, batches});
  vi.stubGlobal('__DSH_TRANSPORT__', transport(queue));
  const container = document.createElement('main');
  container.id='root';
  document.body.append(container);
  const boot = new BootPage(container);
  return {queue, container, boot, entry:createDesktopEntry(container, boot)};
}
afterEach(() => {
  delete window.__ModuleLoader__;
  document.body.replaceChildren();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

windows('uses the primary entry, activates concurrent imports after the boot gate, and releases mounted assets on shutdown', async () => {
  const gate=deferred(), release=deferred(), startedA=deferred(), startedB=deferred();
  const ids=[modulesId,'asset-provider',renderer];
  const load=vi.fn(), revoke=vi.fn(), unmount=vi.fn(), mounted=vi.fn();
  vi.stubGlobal('__DSH_BOOT_READY__',gate);
  const {queue,container,boot,entry}=fixture(ids,[],queue => ({
    resolveAsset:reference=>'blob:'+reference,
    async loadBundle(url) {
      load(url);
      if(url==='/batch/1') {
        startedA.resolve();
        await release.promise;
        queue.load({id:'asset-provider',factory:require=>({
          apply(ctx) {
            const url=require.asset('plugins/asset-provider/assets/picture.png');
            ctx.effect(()=> {
              ctx.provide('imageUrl',url);
              return () => revoke(url);
            });
          },
        })});
      } else if(url==='/batch/2') {
        startedB.resolve();
        queue.load({id:renderer,factory:()=>({inject:['imageUrl'],apply(ctx) {
          ctx.provide('uiRenderer',{mount(node) {
            const output=node.ownerDocument.createElement('img');
            output.src=ctx.imageUrl;
            node.replaceChildren(output);
            mounted();
            return () => { output.remove(); unmount(); };
          }});
        }})});
      } else throw Error('Unexpected bundle '+url);
    },
  }));
  const status=vi.spyOn(boot,'setState'), fail=vi.fn();
  const running=entry.run(fail);
  try {
    await Promise.resolve();
    expect(load).not.toHaveBeenCalled();
    expect(container.querySelector('[data-dsh-boot-spinner]')).toBeTruthy();
    gate.resolve();
    await Promise.all([startedA.promise,startedB.promise]);
    expect(status.mock.calls.filter(([,state])=>state==='loading').map(([name])=>name).slice(0,ids.length)).toEqual(ids);
    expect(mounted).not.toHaveBeenCalled();
    release.resolve();
    await running;
    expect(fail).not.toHaveBeenCalled();
    expect(container.querySelector('img')?.getAttribute('src')).toBe('blob:plugins/asset-provider/assets/picture.png');
    expect(mounted).toHaveBeenCalledOnce();
    expect(revoke).not.toHaveBeenCalled();
    await Promise.all([entry.dispose(),entry.dispose()]);
    expect(unmount).toHaveBeenCalledOnce();
    expect(revoke.mock.calls).toEqual([['blob:plugins/asset-provider/assets/picture.png']]);
    expect(container.childElementCount).toBe(0);
    expect(window.__ModuleLoader__).toBe(queue);
  } finally {
    gate.resolve();
    release.resolve();
    await entry.dispose();
  }
});

windows('waits for a retained immediate batch at disposal, removes the boot page, and skips activation',async () => {
  const started=deferred(), release=deferred(), factory=vi.fn(()=>({apply:vi.fn()})), fail=vi.fn();
  const {queue,container,entry}=fixture([modulesId,'immediate'],['immediate'],queue => ({
    async loadBundle(url) {
      if(url!=='/batch/1') throw Error('Unexpected bundle '+url);
      started.resolve();
      await release.promise;
      queue.load({id:'immediate',factory});
    },
  }));
  const running=entry.run(fail);
  try {
    await started.promise;
    let drained=false;
    const draining=entry.dispose().then(()=>{drained=true;});
    await Promise.resolve();
    expect(drained).toBe(false);
    release.resolve();
    await Promise.all([running,draining]);
    expect(factory).not.toHaveBeenCalled();
    expect(fail).not.toHaveBeenCalled();
    expect(container.querySelector('[data-dsh-boot]')).toBeNull();
    expect(window.__ModuleLoader__).toBe(queue);
  } finally {
    release.resolve();
    await entry.dispose();
  }
});

windows('releases module stylesheet elements and their Svelte root through the packaged renderer on primary entry disposal',async () => {
  const layout='@deepseek-ai/dsh-client-ui-layout';
  const cssPath='entry-test.css';
  const cssSelector='style[data-path="entry-test.css"]';
  const asset=vi.fn(value=>'blob:'+value);
  const {queue,container,entry}=fixture([modulesId,renderer,layout],[],() => ({
    resolveAsset:asset,
    loadBundle:async url=>{throw Error('Parser-seeded module unexpectedly fetched '+url);},
  }));
  const rendererPlugin=await import('../../app/src/desktop-renderer.js');
  const {default:Root}=await import('./SlotProbe.svelte');
  queue.load({id:renderer,factory:()=>rendererPlugin});
  queue.load({
    id:layout,
    factory:()=>({inject:['slots'],apply(ctx) {
      ctx.slots.register({name:'root',inject:()=>({label:'Primary workspace'})},Root);
    }}),
    meta:()=>({stylesheets:{[cssPath]:{text:({asset})=>
      '.product-boot { background-image: url('+asset('plugins/layout/brand.svg')+'); }'}}}),
  });
  const fail=vi.fn();
  try {
    await entry.run(fail);
    expect(fail).not.toHaveBeenCalled();
    expect(container.querySelector('b')?.textContent).toBe('Primary workspace');
    const style=document.querySelector(cssSelector);
    expect(style?.textContent).toContain('blob:plugins/layout/brand.svg');
    expect(asset).toHaveBeenCalledWith('plugins/layout/brand.svg');
    await entry.dispose();
    expect(style.isConnected).toBe(false);
    expect(container.querySelector('b')).toBeNull();
  } finally {
    await entry.dispose();
  }
});

windows('retires the primary entry before a Host resolves boot readiness without consuming its queue',async () => {
  const gate=deferred(), load=vi.fn(), fail=vi.fn();
  vi.stubGlobal('__DSH_BOOT_READY__',gate);
  const {container,queue,entry}=fixture([modulesId],[],()=>({loadBundle:load}));
  const running=entry.run(fail);
  try {
    await entry.dispose();
    await running;
    expect(load).not.toHaveBeenCalled();
    expect(fail).not.toHaveBeenCalled();
    expect(queue.mode).toBe('queue');
    expect(container.childElementCount).toBe(0);
  } finally {
    gate.resolve();
    await entry.dispose();
  }
});
