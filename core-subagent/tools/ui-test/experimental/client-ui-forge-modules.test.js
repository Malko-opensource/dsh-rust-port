// Port checks of the client-ui-forge modules without UI. The original package's own specs run unchanged with each
// original module replaced by its port (vi.mock below), so every original assertion holds for the port; the specs that
// cover a module through React components (review.client.spec.tsx for the review queue) run the same way. Two pure
// functions without a spec, lensVersion and restorable, are compared with the originals over generated inputs. In the
// modules with a React hook only the pure exports are swapped; their hooks are compared in client-ui-forge-hooks.test.js.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-modules.test.js
import {describe,expect,it,vi} from 'vitest';

vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/code-selection.ts',()=>import('../../../app/src/experimental/client-ui-forge/code-selection.js'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/section-reach.ts',()=>import('../../../app/src/experimental/client-ui-forge/section-reach.js'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/viewed-files.ts',()=>import('../../../app/src/experimental/client-ui-forge/viewed-files.js'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/toolbar-fold.ts',()=>import('../../../app/src/experimental/client-ui-forge/toolbar-fold.js'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-queue.ts',()=>import('../../../app/src/experimental/client-ui-forge/review-queue.js'));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/review-store.ts',()=>import('../../../app/src/experimental/client-ui-forge/review-page/review-store.js'));
// Modules with a React hook: the pure exports are the port's, and the hook stays the original's for the hook tests of the
// spec (the port's rune module is compared with the hook in client-ui-forge-hooks.test.js). The original hook calls its
// own module's functions, so a spec that reaches a pure function only through the hook does not test the port's: the
// pinned local-writes spec exercises only the original useLocalWrites, and the port's writeRequest is covered by the rune
// scenarios of client-ui-forge-hooks.test.js; hostViewedOf, which no pinned spec calls, is compared directly below.
const PURE={'highlight-context':['HIGHLIGHT_CONTEXT_LINES','oldSideLines','sideRun','contextSpans','runKey'],'host-viewed':['hostMarksOf','hostViewedOf'],'local-writes':['writeRequest']};
/** The original exports of each partly mocked module, as its mock factory read them. */
const unmocked=vi.hoisted(()=>({}));
const pureOf=async(name,importOriginal)=>{
  const port=await import(`../../../app/src/experimental/client-ui-forge/${name}.svelte.js`);
  unmocked[name]=await importOriginal();
  return {...unmocked[name],...Object.fromEntries(PURE[name].map(key=>[key,port[key]]))};
};
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/highlight-context.ts',importOriginal=>pureOf('highlight-context',importOriginal));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/host-viewed.ts',importOriginal=>pureOf('host-viewed',importOriginal));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/local-writes.ts',importOriginal=>pureOf('local-writes',importOriginal));

const ORIGINAL='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const PORT='../../../app/src/experimental/client-ui-forge/';
const swapped=[
  ['src/client/code-selection.ts','code-selection.js'],['src/client/section-reach.ts','section-reach.js'],['src/client/viewed-files.ts','viewed-files.js'],
  ['src/client/toolbar-fold.ts','toolbar-fold.js'],['src/client/review-queue.ts','review-queue.js'],['src/client/review-page/review-store.ts','review-page/review-store.js'],
];
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/{lens-version,restore,client/code-selection,client/section-reach,client/viewed-files,client/toolbar-fold,client/review-queue,client/review-page/review-store}.ts');
const ports=import.meta.glob('../../../app/src/experimental/client-ui-forge/{lens-version,restore,code-selection,section-reach,viewed-files,toolbar-fold,review-queue,review-page/review-store}.js');

describe('the original specs reach the ports',()=>{
  it.each(swapped)('%s is replaced by %s',async(original,port)=>{
    const used=await originals[ORIGINAL+original]();
    const ported=await ports[PORT+port]();
    expect(Object.keys(used).sort()).toEqual(Object.keys(ported).sort());
    for(const name of Object.keys(ported)) expect(used[name]).toBe(ported[name]);
  });
});

describe('the original specs reach the pure exports of the ported hook modules',()=>{
  const hookModules=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/{highlight-context,host-viewed,local-writes}.ts');
  const hookPorts=import.meta.glob('../../../app/src/experimental/client-ui-forge/{highlight-context,host-viewed,local-writes}.svelte.js');
  it.each(Object.keys(PURE))('%s',async name=>{
    const used=await hookModules[ORIGINAL+'src/client/'+name+'.ts']();
    const ported=await hookPorts[PORT+name+'.svelte.js']();
    for(const key of PURE[name]) expect(used[key]).toBe(ported[key]);
  });
});

describe('hostViewedOf, which the original specs reach only through components',()=>{
  const hookModules=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/host-viewed.ts');
  // The pinned host-viewed spec calls hostMarksOf alone, so this compares the port's hostViewedOf with the original's.
  it('converts a read as the original does',async()=>{
    await hookModules[ORIGINAL+'src/client/host-viewed.ts']();
    const {hostViewedOf:original}=unmocked['host-viewed'];
    const {hostViewedOf:port}=await import('../../../app/src/experimental/client-ui-forge/host-viewed.svelte.js');
    expect(original).not.toBe(port);
    const files={'a.ts':'viewed','b.ts':'dismissed'};
    for(const [result,head] of [[null,'h1'],[{ok:false,error:{code:'gateway/internal',message:'down'}},'h1'],[{ok:true,value:null},'h1'],
      [{ok:true,value:{headSha:'h1',files}},'h1'],[{ok:true,value:{headSha:'h0',files}},'h1']])
      expect(port(result,head)).toEqual(original(result,head));
  });
});

describe('pure functions without a spec',()=>{
  // A small deterministic generator, so a failure names a reproducible input.
  const random=seed=>()=>{seed=(seed*1103515245+12345)%2147483648;return seed/2147483648;};
  const text=(next,length)=>Array.from({length},()=>{const kind=next();return String.fromCodePoint(kind<0.6?32+Math.floor(next()*95):kind<0.9?0x80+Math.floor(next()*0x7f80):0x1f300+Math.floor(next()*0x200));}).join('');
  it('lensVersion names every file list as the original does',async()=>{
    const {lensVersion:original}=await originals[ORIGINAL+'src/lens-version.ts']();
    const {lensVersion:port}=await ports[PORT+'lens-version.js']();
    const next=random(7);
    for(let round=0;round<500;round++) {
      const files=Array.from({length:Math.floor(next()*6)},()=>({path:text(next,Math.floor(next()*20)),digest:text(next,Math.floor(next()*40))}));
      expect(port(files)).toBe(original(files));
    }
    expect(port([])).toBe(original([]));
  });
  it('restorable agrees with the original for every combination',async()=>{
    const {restorable:original}=await originals[ORIGINAL+'src/restore.ts']();
    const {restorable:port}=await ports[PORT+'restore.js']();
    for(const submodule of [true,false]) for(const untracked of [true,false])
      for(const status of ['added','modified','deleted','renamed','copied','type-changed','unmerged','unknown'])
        expect(port({submodule,untracked,status})).toBe(original({submodule,untracked,status}));
  });
});

// The original suite's DOM setup (its test ResizeObserver), as the original vitest config loads it for every spec.
await import('../../../../dsh-rust-port-checks/original-841f76d/scripts/test-dom-environment.ts');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/code-selection.client.spec.ts');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/section-reach.client.spec.ts');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/viewed-files.client.spec.ts');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/toolbar-fold.client.spec.ts');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/review-lists.client.spec.ts');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/review.client.spec.tsx');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/highlight-context.client.spec.tsx');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/host-viewed.client.spec.ts');
await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/local-writes.client.spec.tsx');
