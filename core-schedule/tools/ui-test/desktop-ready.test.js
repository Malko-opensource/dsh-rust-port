import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {createReadyScope,startDesktopReady} from '../../app/src/desktop-ready.js';
import {applyPageInjections} from '../../app/src/page-injections.js';
import {modulesId,queueText} from '../../app/src/module-queue.js';

const windows = it.runIf(process.platform === 'win32');
function graph() {
  const batch='plugins/??modules/client.js&rev=one';
  return {rev:'one',entries:[{id:modulesId,url:'plugins/modules/client.js?rev=one',rev:'one',immediately:true}],
    batches:[{phase:'bootstrap',url:batch,rev:'one',entries:[modulesId]}]};
}
function packaged() {
  const boot=graph();
  return {carrier:'packaged',injections:[
    {kind:'script',placement:'head',text:queueText},
    {kind:'script-src',placement:'head',src:boot.batches[0].url},
    {kind:'global',name:'__DSH_BOOT__',value:boot},
  ]};
}
let scope;
beforeEach(() => { scope=createReadyScope(); });
afterEach(() => {
  window.dispatchEvent(new Event('pagehide'));
  scope.dispose();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
  document.body.replaceChildren();
});

windows('finishes primary module evaluation with ready unresolved, then consumes the packaged module table on the original document',async () => {
  vi.resetModules();
  for (const key of ['__DSH_TRANSPORT__','__ModuleLoader__','__DSH_BOOT__']) vi.stubGlobal(key,undefined);
  const gate=Promise.withResolvers(), host=Promise.withResolvers(), failed=vi.fn();
  vi.stubGlobal('__DSH_BOOT_READY__',gate);
  vi.stubGlobal('dshDesktopBoot',{ready:()=>host.promise,failed});
  document.body.innerHTML='<main id="root"></main>';
  const doc=window.document;
  try {
    // Evaluation must finish before this test allows the native Host to start.
    await import('../../app/src/boot.js');
    expect(doc.querySelector('[data-dsh-boot-spinner]')).toBeTruthy();
    expect(window.__ModuleLoader__).toBeUndefined();
    const result=packaged();
    host.resolve(result);
    await gate.promise;
    expect(window.__DSH_BOOT__).toBe(result.injections.at(-1).value);
    expect(window.__DSH_TRANSPORT__).toEqual({ownsHost:true});
    await vi.waitFor(()=>expect(window.__ModuleLoader__.mode).toBe('live'));
    await vi.waitFor(()=>expect(doc.querySelector('[data-dsh-boot-spinner]').style.getPropertyValue('--dsh-boot-arc')).toBe('288deg'));
    expect(doc.querySelector('script[src*="plugins/"]')).toBeNull();
    expect(failed).not.toHaveBeenCalled();
    window.dispatchEvent(new Event('pagehide'));
    await vi.waitFor(()=>expect(window.__ModuleLoader__).toBeUndefined());
    expect(window.__DSH_BOOT__).toBeUndefined();
    expect(window.__DSH_TRANSPORT__).toBeUndefined();
    expect(window.document).toBe(doc);
  } finally { host.resolve(packaged()); }
});

windows('applies hosted globals, inline elements and external scripts in table order, and removes owned DOM on retirement',async () => {
  vi.stubGlobal('__DSH_TRANSPORT__',undefined);
  const rows=[
    {kind:'global',name:'__DSH_READY_TEST__',value:'first'},
    {kind:'script-preload',src:'/later.js'},
    {kind:'style',text:'.boot-test { color: red }'},
    {kind:'script',placement:'body',text:'/* inline row */'},
    {kind:'script-src',placement:'head',src:'/ready-fixture.js'},
    {kind:'html',placement:'body',html:'<span data-after-script></span>'},
  ];
  const gate=Promise.withResolvers();
  const job=startDesktopReady({ready:async()=>({injections:rows,streamBaseUrl:'http://127.0.0.1:8080'})},gate,applyPageInjections,scope);
  await vi.waitFor(()=>expect(document.head.querySelector('script[src="/ready-fixture.js"]')).toBeTruthy());
  expect(window.__DSH_READY_TEST__).toBe('first');
  expect(window.__DSH_TRANSPORT__).toEqual({ownsHost:true,streamBaseUrl:'http://127.0.0.1:8080'});
  expect(document.querySelector('link[rel="preload"]')).toBeNull();
  expect(document.body.querySelector('script')?.textContent).toBe('/* inline row */');
  expect(document.querySelector('[data-after-script]')).toBeNull();
  document.head.querySelector('script[src="/ready-fixture.js"]').dispatchEvent(new Event('load'));
  await Promise.all([job,gate.promise]);
  expect(document.querySelector('[data-after-script]')).toBeTruthy();
  const external=document.head.querySelector('script[src="/ready-fixture.js"]');
  expect(external).toBeTruthy();
  const style=[...document.head.querySelectorAll('style')].find(node => node.textContent.includes('.boot-test'));
  expect(style).toBeTruthy();
  scope.dispose();
  expect(style.isConnected).toBe(false);
  expect(external.isConnected).toBe(false);
  expect(document.querySelector('[data-after-script]')).toBeNull();
  expect(window.__DSH_READY_TEST__).toBeUndefined();
  expect(window.__DSH_TRANSPORT__).toBeUndefined();
});

windows.each(['inline','source'])('rejects an unrecognized packaged %s script and restores all acquired rows',async kind => {
  vi.stubGlobal('__DSH_TRANSPORT__',undefined);
  vi.stubGlobal('__DSH_BOOT__',undefined);
  vi.stubGlobal('__ModuleLoader__',undefined);
  const payload=packaged(), gate=Promise.withResolvers();
  payload.injections.splice(1,0,kind==='inline' ? {kind:'script',placement:'head',text:'window.extra = 1'} :
    {kind:'script-src',placement:'head',src:'https://example.test/unregistered.js'});
  const rejection=expect(gate.promise).rejects.toThrow(/unsupported packaged injection|unexpected packaged bootstrap script/);
  await startDesktopReady({ready:async()=>payload},gate,applyPageInjections,scope);
  await rejection;
  expect(document.querySelector('script[src*="unregistered"]')).toBeNull();
  expect(window.__DSH_BOOT__).toBeUndefined();
  expect(window.__ModuleLoader__).toBeUndefined();
  expect(window.__DSH_TRANSPORT__).toBeUndefined();
});

windows('cancels a pending external script and preserves a caller-owned transport and replaced global',async () => {
  const peer={rpc:{}}, gate=Promise.withResolvers();
  vi.stubGlobal('__DSH_TRANSPORT__',peer);
  vi.stubGlobal('__DSH_READY_TEST__','previous');
  const rows=[{kind:'global',name:'__DSH_READY_TEST__',value:'during'},
    {kind:'script-src',placement:'head',src:'/pending.js'},{kind:'global',name:'__DSH_READY_TEST__',value:'late'}];
  const loading=startDesktopReady({ready:async()=>({injections:rows,streamBaseUrl:'http://127.0.0.1:3080'})},gate,applyPageInjections,scope);
  await vi.waitFor(()=>expect(document.querySelector('script[src="/pending.js"]')).toBeTruthy());
  window.__DSH_READY_TEST__='replacement';
  const stopped=expect(gate.promise).rejects.toMatchObject({name:'AbortError'});
  scope.dispose();
  await Promise.all([stopped,loading]);
  expect(document.querySelector('script[src="/pending.js"]')).toBeNull();
  expect(window.__DSH_READY_TEST__).toBe('replacement');
  expect(window.__DSH_TRANSPORT__).toBe(peer);
});

windows('keeps the existing Host graph, module facade and peer when a separate packaged producer arrives',async () => {
  const boot=graph(), peer={rpc:{}}, queue={mode:'queue'};
  vi.stubGlobal('__DSH_BOOT__',boot);
  vi.stubGlobal('__ModuleLoader__',queue);
  vi.stubGlobal('__DSH_TRANSPORT__',peer);
  const gate=Promise.withResolvers();
  await startDesktopReady({ready:async()=>packaged()},gate,applyPageInjections,scope);
  await gate.promise;
  scope.dispose();
  expect(window.__DSH_BOOT__).toBe(boot);
  expect(window.__ModuleLoader__).toBe(queue);
  expect(window.__DSH_TRANSPORT__).toBe(peer);
});

windows('rejects the retired document gate while native ready is pending and ignores the late payload',async () => {
  vi.resetModules();
  const gate=Promise.withResolvers(), host=Promise.withResolvers(), failed=vi.fn();
  const ready=vi.fn(()=>host.promise);
  for (const key of ['__DSH_TRANSPORT__','__ModuleLoader__','__DSH_BOOT__']) vi.stubGlobal(key,undefined);
  vi.stubGlobal('__DSH_BOOT_READY__',gate);
  vi.stubGlobal('dshDesktopBoot',{ready,failed});
  document.body.innerHTML='<main id="root"></main>';
  await import('../../app/src/boot.js');
  expect(ready).toHaveBeenCalledOnce();
  const stopped=expect(gate.promise).rejects.toMatchObject({name:'AbortError'});
  window.dispatchEvent(new Event('pagehide'));
  await stopped;
  await vi.waitFor(()=>expect(document.querySelector('[data-dsh-boot]')).toBeNull());
  host.resolve(packaged());
  await new Promise(done=>setTimeout(done,0));
  expect(window.__DSH_TRANSPORT__).toBeUndefined();
  expect(window.__DSH_BOOT__).toBeUndefined();
  expect(window.__ModuleLoader__).toBeUndefined();
  expect(failed).not.toHaveBeenCalled();
});

windows('releases the readiness waiter without waiting for the old IPC response',async () => {
  const gate=Promise.withResolvers(), host=Promise.withResolvers();
  const stopped=expect(gate.promise).rejects.toMatchObject({name:'AbortError'});
  const applying=vi.fn();
  const loading=startDesktopReady({ready:()=>host.promise},gate,applying,scope);
  try {
    scope.dispose();
    await Promise.all([stopped,loading]);
    expect(applying).not.toHaveBeenCalled();
  } finally { host.resolve({injections:[]}); }
});
