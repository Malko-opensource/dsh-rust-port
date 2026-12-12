// @vitest-environment jsdom
// Port check of the client-ui-forge review page and its chat tab: the original package's specs run unchanged with every module they reach replaced by its Svelte port (forge-swap.js, office-bridge.svelte.js); each spec file in its own describe.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-review-page.test.js
// Baseline (the same file with the original modules): FORGE_ORIGINAL=1 npx vitest run --config ... client-ui-forge-review-page.test.js
import {afterAll,beforeEach,describe,expect,test,vi} from 'vitest';
// Every original module the specs reach, replaced by its port (forge-swap.js); FORGE_ORIGINAL=1 keeps the originals.
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/review-page/ReviewPage.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/ReviewChat.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/review-page/ReviewChat.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/ChangesTab.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/ChangesTab.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/forge-copy.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/forge-copy.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/lens-filter.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/lens-filter.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/viewed-files.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/viewed-files.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/lens-version.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/lens-version.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/DiffFile.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/DiffFile.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/ReviewThread.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/ReviewThread.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/ReviewComposer.tsx',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/ReviewComposer.tsx',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-queue.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/review-queue.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/section-reach.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/section-reach.ts',importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/code-selection.ts',importOriginal=>import('./forge-swap.js').then(m=>m.swap('client/code-selection.ts',importOriginal)));
// The ported CSS modules hash their classes by path; the specs select by the original's classes, from the same CSS.
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/BaseMenu.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('BaseMenu.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ChangeRequestOverview.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ChangeRequestOverview.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ChangedFiles.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ChangedFiles.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ChangesLoading.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ChangesLoading.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ChangesTab.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ChangesTab.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/CommitMenu.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('CommitMenu.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/FileLabel.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('FileLabel.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/FileTreePane.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('FileTreePane.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/Forge.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('Forge.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/LensFilter.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('LensFilter.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/RefreshGlyph.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('RefreshGlyph.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ReviewComposer.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ReviewComposer.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ReviewControls.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ReviewControls.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ReviewThreads.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ReviewThreads.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/SubmitReview.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('SubmitReview.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/ThreadList.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('ThreadList.module.css')));
vi.mock('../../../app/src/ported/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.module.css',()=>import('./forge-swap.js').then(m=>m.originalCss('review-page/ReviewPage.module.css')));
// The specs spy on the original section's inner component; ChangesView draws the port through a recorder that calls it.
// The specs' `vi.spyOn(DiffFile, 'type')` counts section draws; for the port it counts the changes of a section's props
// (DiffFileRecorder.svelte). It cannot see extra work inside the port's section (DiffBody, DiffLines) under unchanged
// props, which the parity tests (client-ui-forge-diff-file-parity.test.js) cover by DOM and log instead.
vi.mock('../../../app/src/experimental/client-ui-forge/DiffFile.svelte',importOriginal=>import('./forge-swap.js').then(m=>m.recordedDiffFile(importOriginal)));
// ReviewChatView as both the port ReviewConversation.svelte hands on and the swapped module's export (forge-swap.js chatView).
vi.mock('../../../app/src/experimental/client-ui-forge/review-page/ReviewChatView.svelte',importOriginal=>import('./forge-swap.js').then(m=>m.chatView(importOriginal)));
// A spec's handlers return React elements where the ports' return slot requests.
vi.mock('../../../app/src/ForwardSlot.svelte',importOriginal=>import('./forge-swap.js').then(m=>m.forwardSlot(importOriginal)));
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react',importOriginal=>import('./forge-swap.js').then(m=>m.testing(importOriginal)));

test('the specs reach the ports',async()=>{
  const {baseline}=await import('./forge-swap.js');
  const page=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.tsx');
  const chat=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/ReviewChat.tsx');
  expect(page.ReviewPage.toString().includes('PageBridge')).toBe(!baseline);
  expect(chat.useReviewConversation.name==='useBridge').toBe(!baseline);
  expect(chat.ReviewConversation.toString().includes('data-svelte-port')).toBe(!baseline);
  expect(chat.ReviewChatView.toString().includes('instanceof Node')).toBe(!baseline);
});
const specs=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/*.client.spec.{ts,tsx}');
const spec=name=>specs[Object.keys(specs).find(path=>/\/([^/]+)\.client\.spec\.tsx?$/.exec(path)[1]===name)];
await import('../../../../dsh-rust-port-checks/original-841f76d/scripts/test-dom-environment.ts');
// That file registers its hooks with the original checkout's own copy of vitest, which this runner does not run, so its
// initial-size ResizeObserver (which tooltips need to place and show their bubble) is installed here the same way.
class TestResizeObserver {
  constructor(callback) { this.callback = callback; this.targets = new Set(); }
  observe(target) {
    if (this.targets.has(target)) return;
    this.targets.add(target);
    const width = target instanceof HTMLElement ? target.offsetWidth : 0;
    const height = target instanceof HTMLElement ? target.offsetHeight : 0;
    const size = [{ inlineSize: width, blockSize: height }];
    this.callback([{ target, contentRect: new DOMRectReadOnly(0, 0, width, height), borderBoxSize: size, contentBoxSize: size, devicePixelContentBoxSize: size }], this);
  }
  unobserve(target) { this.targets.delete(target); }
  disconnect() { this.targets.clear(); }
}
const originalObserver=Object.getOwnPropertyDescriptor(globalThis,'ResizeObserver');
beforeEach(()=>{ if(typeof ResizeObserver==='undefined') Object.defineProperty(globalThis,'ResizeObserver',{configurable:true,writable:true,value:TestResizeObserver}); });
afterAll(()=>{ if(originalObserver===undefined) Reflect.deleteProperty(globalThis,'ResizeObserver'); else Object.defineProperty(globalThis,'ResizeObserver',originalObserver); });
// FORGE_SPECS=<name,...> runs only those spec files.
for(const name of process.env.FORGE_SPECS?.split(',') ?? ['review-page','review-chat']) describe(name,async()=>{await spec(name)();});

// A connection that settles after the page moved on: the original records it for the change request that started it,
// through the recorder of that change request's last render, also after its detail unmounted.
describe('late connection',()=>{
  const O='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
  async function renderPage() {
    const [{ReviewPage},{createReviewStore},{en},fixtures,runtime,rtl,{react}]=await Promise.all([
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/ReviewPage.tsx'),
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/review-store.ts'),
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/locales.ts'),
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/review-fixtures.client.ts'),
      import(/* @vite-ignore */ O+'node_modules/@deepseek-ai/dsh-client-test-runtime/src/index.ts'),
      import('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react'),
      import('./parity.js')]);
    // As the specs' fonts-dom.client.ts: the changes toolbar measures again when fonts load.
    Object.defineProperty(document,'fonts',{configurable:true,value:new EventTarget()});
    const {React}=await react();
    const {createSnapshotStore}=await import(/* @vite-ignore */ O+'node_modules/@deepseek-ai/dsh-client-store/src/index.ts');
    const [{ReviewQueue},{ViewedFiles}]=await Promise.all([
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-queue.ts'),
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/viewed-files.ts')]);
    const queue=new ReviewQueue('late-connection');
    const store=createReviewStore().create();
    const lists=[],details=[];
    let answer;
    const fail=async()=>await Promise.reject(new Error('unused'));
    const chat={connect:vi.fn(()=>new Promise(resolve=>{answer=resolve;})),connectWorkspace:vi.fn(fail),workspaceFailed:vi.fn(),
      retain:vi.fn(sessionId=>({sessionId,release:()=>{}})),stage:vi.fn(),fill:vi.fn(async()=>{}),openInMain:vi.fn(),requestWorktree:vi.fn()};
    const props={
      useLocale:runtime.bindSnapshotSelector(createSnapshotStore('en')),usePluginNavigation:runtime.bindSnapshotSelector(createSnapshotStore(false)),
      openLists:(_repository,signal)=>{const stream=fixtures.fed('',signal);lists.push(stream);return stream;},
      openChangeRequest:(url,signal)=>{const stream=fixtures.fed(url,signal);details.push(stream);return stream;},
      subscribeReset:()=>()=>{},refresh:async()=>{},readDescription:async()=>({ok:true,value:fixtures.description('Body')}),
      readActivity:async()=>({ok:true,value:null}),addComment:async()=>({ok:true,value:undefined}),openHostSettings:()=>{},
      actionsFor:(_url,showChanges)=>({openLink:()=>{},copyLink:()=>{},retry:()=>{},viewChanges:()=>{showChanges();}}),
      changes:{localDiff:fail,localWrite:fail,diffBases:fail,localText:fail,localCommits:fail,changeRequestDiff:fail,changeRequestCommits:fail,
        viewedFiles:new ViewedFiles('late-connection'),changeRequestViewed:fail,setFileViewed:fail,changeRequestText:fail,changeRequestReview:fail,
        changeRequestReviewWrite:fail,submitReview:fail,reviewQueue:()=>queue,openLink:()=>{},copyPath:()=>{},createChangeRequest:()=>{},
        report:()=>{},changesLens:()=>{throw new Error('no lenses');}},copyText:()=>{},chat,quoteReview:()=>true,quoteThread:()=>true,
      useStore:runtime.bindSnapshotSelector(store),actions:store.actions,
      renderSlot:()=>React.createElement('div',{'data-review-conversation':''}),
      SessionProvider:({children})=>React.createElement(React.Fragment,null,children),
      useMediaQuery:runtime.responsiveHooks().useMediaQuery,t:runtime.makeTranslate(en),
    };
    const view=rtl.render(React.createElement(ReviewPage,props));
    const settle=async()=>{await rtl.act(async()=>{await new Promise(resolve=>setTimeout(resolve,0));});};
    lists.at(-1).push(fixtures.frame(fixtures.host({'review-requested':fixtures.list([fixtures.summary(7),fixtures.summary(8)])})));
    await settle();
    rtl.act(()=>{store.actions.select(fixtures.prUrl(7));});
    details.at(-1).push(fixtures.reviewed(7));
    await settle();
    // The chat tab starts the conversation; its connection stays pending.
    rtl.fireEvent.click(view.getByRole('tab',{name:/^Chat/}));
    await settle();
    expect(chat.connect).toHaveBeenCalledOnce();
    return {store,chat,settle,rtl,answer:value=>answer(value),url:fixtures.prUrl};
  }
  for(const [label,next] of [['another change request is shown',8],['the selection is cleared',null]])
    test(`records a late connection for the change request that started it once ${label}`,async()=>{
      const b=await renderPage();
      b.rtl.act(()=>{b.store.actions.select(next===null?null:b.url(next));});
      await b.settle();
      b.answer('s1');
      await b.settle();
      expect(b.chat.stage).toHaveBeenCalledWith('s1',b.url(7));
      expect(b.store.getSnapshot().conversations).toEqual({[b.url(7)]:'s1'});
      b.rtl.cleanup();
    });
});

// The chat tab starts the conversation only without a recorded one, and again for each new `start` while there is none.
describe('chat start',()=>{
  test('starts for each new start callback while no conversation is recorded, and never with one',async()=>{
    const [{ReviewChat},{en},fixtures,runtime,rtl,{react}]=await Promise.all([
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/review-page/ReviewChat.tsx'),
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/locales.ts'),
      import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/review-fixtures.client.ts'),
      import(/* @vite-ignore */ '/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/node_modules/@deepseek-ai/dsh-client-test-runtime/src/index.ts'),
      import('../../../../dsh-rust-port-checks/original-841f76d/node_modules/@testing-library/react'),
      import('./parity.js')]);
    const {React}=await react();
    const calls=[];
    const conversation=name=>({failed:false,reference:null,moveTo:()=>{},markFilled:()=>{},start:async()=>{calls.push(name);return undefined;}});
    const props=(sessionId,start)=>({frame:fixtures.reviewed(7),sessionId,conversation:start,onConversation:()=>{},chat:{},
      renderSlot:()=>null,SessionProvider:({children})=>React.createElement(React.Fragment,null,children),t:runtime.makeTranslate(en)});
    const first=conversation('first');
    const view=rtl.render(React.createElement(ReviewChat,props('s1',first)));
    rtl.act(()=>{view.rerender(React.createElement(ReviewChat,props('s1',conversation('recorded'))));});
    expect(calls).toEqual([]);
    rtl.act(()=>{view.rerender(React.createElement(ReviewChat,props(undefined,first)));});
    rtl.act(()=>{view.rerender(React.createElement(ReviewChat,props(undefined,{...first})));});
    rtl.act(()=>{view.rerender(React.createElement(ReviewChat,props(undefined,conversation('second'))));});
    expect(calls).toEqual(['first','second']);
    view.unmount();
  });
});
