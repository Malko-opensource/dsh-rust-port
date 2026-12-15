// @vitest-environment jsdom
// Port check of the terminal-controller Client half (packages/api/terminal-controller/src/client @ 841f76d) against
// app/src/client-modules/packages/api/terminal-controller/src/client: the original package's six *.client.spec.ts run
// unchanged with every client module they reach replaced by its port (vi.mock below); each spec file in its own describe.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/terminal-controller-client.test.js
// Baseline (the same specs on the original modules): TERMINAL_ORIGINAL=1 npx vitest run --config ... terminal-controller-client.test.js
import {describe,expect,test,vi} from 'vitest';
const baseline=process.env.TERMINAL_ORIGINAL==='1';
const swap=(importOriginal,port)=>baseline?importOriginal():port();
// The specs pass the index module to cordis `ctx.plugin`, which reads its optional `name` and `Config`: vitest's mock
// namespace refuses keys a factory leaves out, so the plugin module lists them as an ES namespace leaves them absent.
const pluginModule=async load=>({name:undefined,Config:undefined,...await load()});
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/model.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/model.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/retention.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/retention.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/index.ts',importOriginal=>pluginModule(()=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/index.js'))));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/inventory.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/inventory.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/roster.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/roster.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/bindings.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/bindings.js')));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/close-requests.ts',importOriginal=>swap(importOriginal,()=>import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/close-requests.js')));

test('the specs reach the ports',async()=>{
  const original=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/index.ts');
  const port=await import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/index.js');
  const model=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/model.ts');
  const portModel=await import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/model.js');
  expect(original.ClientTerminals===port.ClientTerminals).toBe(!baseline);
  expect(model.TerminalView===portModel.TerminalView).toBe(!baseline);
});
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/tests/*.client.spec.ts');
for(const [path,load] of Object.entries(specs)) describe(path.split('/').at(-1),async()=>{await load();});

// Beyond the original specs (whose stream doubles never read it): a window hold accepts each physical hold item before
// it releases waiters, as the original does; the gateway's reconnecting stream treats an unaccepted item as not
// established. Both implementations run against the same recording gateway.
test('the window hold accepts each hold item and then releases waiters, as the original does',async()=>{
  const run=async({TerminalWindowHold})=>{
    const log=[];
    let release;
    const gateway={$stream:({open})=>({
      async *[Symbol.asyncIterator]() {
        open(new AbortController().signal);
        for(const generation of [1,2]) {
          const signal=new AbortController().signal;
          yield {value:{type:'held'},generation,signal,accept:()=>{log.push(['accept',generation]);}};
          log.push(['after',generation]);
        }
        await new Promise(resolve=>{release=resolve;});
      },
      dispose:async()=>{log.push(['dispose']);release?.();},
    })};
    const remote={retain:(sessionId,id)=>{log.push(['retain',sessionId,id]);return {};}};
    const hold=new TerminalWindowHold(gateway,remote,'session','terminal');
    await hold.ready(new AbortController().signal);
    log.push(['ready',hold.failed]);
    await new Promise(resolve=>{setTimeout(resolve,0);});
    await hold.dispose();
    log.push(['disposed',hold.failed]);
    return log;
  };
  const original=await vi.importActual('../../../../dsh-rust-port-checks/original-841f76d/packages/api/terminal-controller/src/client/retention.ts');
  const port=await import('../../../app/src/client-modules/packages/api/terminal-controller/src/client/retention.js');
  const expected=await run(original);
  expect(expected).toContainEqual(['accept',1]);
  expect(await run(port)).toEqual(expected);
});
