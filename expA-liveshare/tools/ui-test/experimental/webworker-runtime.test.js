// Parity: original webworker-runtime page glue (src/client/index.ts + client.ts + package-assets.ts) vs
// app/src/experimental/webworker-runtime/{index,client,package-assets}.js. connectWorkerHost runs the REAL
// WorkerTunnel on both sides over the same stub worker (no seam): compared are the frames posted, the installed
// globals, the injection table handed to the applier, the boot-ready barrier, and the package-asset resolver.
// The source chooser and injection applier (already-carried modules) are stubbed identically on both sides.
// tunnel-client.spec.ts and load-bundle.spec.ts are replayed against the port in webworker-runtime-*.test.js.
import {afterEach,expect,it,vi} from 'vitest';
import {packTar} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/storage/tar.ts';
import {packageAssetResolver as oResolver} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/package-assets.ts';
import {packageAssetResolver} from '../../../app/src/experimental/webworker-runtime/package-assets.js';

const fakes=vi.hoisted(()=>{
  const f={log:[],fail:null,overlays:[]};
  f.apply=async(injections)=>{f.log.push(['apply',injections]);};
  f.choose=async manifest=>{f.log.push(['choose',manifest.href]);if(f.fail)throw new Error(f.fail);return f.overlays;};
  return f;
});
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/client/apply-injections.ts',()=>({applyIndexInjections:fakes.apply}));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/client/source-chooser.ts',()=>({choosePreviewSource:fakes.choose}));
vi.mock('../../../app/src/client-modules/packages/experimental/webworker-runtime/src/client/apply-injections.js',()=>({applyIndexInjections:fakes.apply}));
vi.mock('../../../app/src/ported/packages/experimental/webworker-runtime/src/client/source-chooser.ts',()=>({choosePreviewSource:fakes.choose}));
const original=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/webworker-runtime/src/client/index.ts');
const port=await import('../../../app/src/experimental/webworker-runtime/index.js');

const INJECTIONS=[{kind:'script',src:'plugins/??a/client.js'},{kind:'inline',code:'window.__DSH_BOOT__={}'}];
const ASSETS=packTar({'plugins/@scope/pkg/assets/icons/a b.svg':new TextEncoder().encode('<svg/>'),'other/file.txt':new Uint8Array(1)});

/** A stub host worker answering the boot and asset routes (or refusing the boot route). */
function stubWorker(refuse) {
  const listeners=[];const sent=[];
  const deliver=frame=>{for(const listener of listeners) listener({data:frame});};
  const worker={name:'host',addEventListener:(type,listener)=>{if(type==='message')listeners.push(listener);},
    postMessage:frame=>{sent.push(frame);if(frame.t!=='req')return;
      const path=new URL(frame.url).pathname;
      queueMicrotask(()=>{
        if(path==='/__boot__') deliver(refuse?{t:'res',id:frame.id,status:500,message:'host failed'}
          :{t:'res',id:frame.id,status:200,headers:{'content-type':'application/json'},body:new TextEncoder().encode(JSON.stringify({injections:INJECTIONS})).buffer});
        else if(path==='/__assets__') deliver({t:'res',id:frame.id,status:200,body:ASSETS.slice().buffer});
        else deliver({t:'res',id:frame.id,status:200,body:new TextEncoder().encode('ok').buffer});
      });}};
  return {worker,sent};
}

afterEach(()=>{fakes.log.length=0;fakes.fail=null;delete globalThis.__DSH_BOOT_READY__;delete globalThis.__DSH_TRANSPORT__;delete globalThis.__DSH_FILE_UPLOAD__;});

async function observe(module,action) {
  let outcome;
  const warn=vi.spyOn(console,'warn').mockImplementation(()=>{});
  try { const value=await action(module); outcome=['ok',value && (value.overlays ? value.overlays.map(String) : Object.keys(value).sort())]; }
  catch(error){outcome=['threw',error.message];}
  const ready=globalThis.__DSH_BOOT_READY__;
  let barrier=ready===undefined?'none':'pending';
  ready?.promise.then(()=>{barrier='resolved';},e=>{barrier='rejected:'+e.message;});
  await new Promise(r=>setTimeout(r));
  const transport=globalThis.__DSH_TRANSPORT__;
  const globals=transport===undefined?null:{keys:Object.keys(transport).sort(),ownsHost:transport.ownsHost,
    asset:transport.resolveAsset('plugins/@scope/pkg/assets/icons/a%20b.svg').startsWith('blob:'),missing:transport.resolveAsset('plugins/x/assets/y.png'),
    fetched:await (await transport.fetch('/api/ping')).text(),uploadFetched:await (await globalThis.__DSH_FILE_UPLOAD__.fetch('/api/up')).text(),
    upload:Object.keys(globalThis.__DSH_FILE_UPLOAD__)};
  const result={outcome,barrier,globals,log:[...fakes.log],warnings:warn.mock.calls.map(c=>c[0])};
  warn.mockRestore();
  fakes.log.length=0;delete globalThis.__DSH_BOOT_READY__;delete globalThis.__DSH_TRANSPORT__;delete globalThis.__DSH_FILE_UPLOAD__;
  return result;
}

it('exports the same page-glue values, WorkerTunnel included',()=>{
  expect(port.IMAGE_FILE_NAME).toBe(original.IMAGE_FILE_NAME);
  expect(port.PREVIEW_FIXTURE_MANIFEST_FILE).toBe(original.PREVIEW_FIXTURE_MANIFEST_FILE);
  expect(port.PREVIEW_FIXTURE_MANIFEST_VERSION).toBe(original.PREVIEW_FIXTURE_MANIFEST_VERSION);
  expect(Object.keys(original).filter(key=>!(key in port))).toEqual([]);
  expect(typeof port.WorkerTunnel).toBe('function');
  expect('provideWorkerTunnel' in port).toBe(false);
});

for(const [label,options] of [['defaults',undefined],['image and overlays',{image:'https://cdn.test/img.tar.gz',overlays:['o1.tar.gz','https://x.test/o2.tar.gz']}]])
  it(`connectWorkerHost ${label}: default boot through the real WorkerTunnel`,async()=>{
    const a=stubWorker(),b=stubWorker();
    const expected=await observe(original,m=>m.connectWorkerHost(a.worker,options));
    const actual=await observe(port,m=>m.connectWorkerHost(b.worker,options));
    expect(actual).toEqual(expected);
    expect(b.sent).toEqual(a.sent);
    expect(expected.barrier).toBe('resolved');
    expect(expected.log).toEqual([['apply',INJECTIONS]]);
    expect(expected.globals.asset).toBe(true);
  });

it('connectWorkerHost refused boot rejects the barrier, warns the same way, installs no globals',async()=>{
  const a=stubWorker(true),b=stubWorker(true);
  const expected=await observe(original,m=>m.connectWorkerHost(a.worker));
  const actual=await observe(port,m=>m.connectWorkerHost(b.worker));
  expect(actual).toEqual(expected);
  expect(expected.barrier).toMatch(/^rejected:web-preview tunnel: boot payload failed with HTTP 500/);
  expect(expected.warnings.length).toBe(1);
});

it('packageAssetResolver maps the same references (page half of package-assets.ts)',()=>{
  const references=['plugins/@scope/pkg/assets/icons/a%20b.svg','plugins/@scope/pkg/assets/icons/a b.svg','other/file.txt'];
  const o=oResolver(ASSETS),p=packageAssetResolver(ASSETS);
  expect(references.map(r=>p(r).startsWith('blob:'))).toEqual(references.map(r=>o(r).startsWith('blob:')));
  expect(p('other/file.txt')).toBe('other/file.txt');
});

for(const [label,options,fail] of [['defaults',undefined,null],['custom manifest',{image:'https://cdn.test/a/img.tar.gz',fixtureManifest:'list.json'},null],['chooser fails',undefined,'closed']])
  it(`chooseWorkerHostSource ${label}: same manifest URL, overlays and barrier`,async()=>{
    fakes.overlays=[new URL('https://x.test/fixture.tar.gz')];
    fakes.fail=fail;
    const expected=await observe(original,m=>m.chooseWorkerHostSource(options));
    fakes.fail=fail;
    const actual=await observe(port,m=>m.chooseWorkerHostSource(options));
    expect(actual).toEqual(expected);
  });
