// Parity of the client-ui-forge changes tab port (ChangesTab.svelte, ChangesView.svelte and their parts) against the
// original React ChangesTab: both mounted in React with the same panel, store and reads (the port through the bridge of
// forge-swap.js), normalized DOM and the calls each made compared after render and after replaying interactions.
// The original package's own specs run against the ports in client-ui-forge-changes-tab.test.js.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-changes-tab-parity.test.js
import {afterAll,afterEach,beforeEach,describe,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {createSnapshotStore,react,run} from './parity.js';
import {ports} from './forge-swap.js';

const O='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const load=path=>import(/* @vite-ignore */ O+path);
const REACT_DOM='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/node_modules/react-dom/index.js';

// The document fonts the toolbar fold listens to, as the original spec installs them.
await import(/* @vite-ignore */ O+'tests/fonts-dom.client.ts');
// An initial-size ResizeObserver, as the swapped spec run installs it (tooltips need one to place their bubble).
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

// Scrolls go into the running framework's log, so each step's record shows the scrolls up to and including that step.
let scrollLog=null;
beforeEach(()=>{Object.defineProperty(Element.prototype,'scrollIntoView',{configurable:true,value(){scrollLog?.push(['scroll',this.getAttribute('data-forge-diff-file')]);}});});
afterEach(()=>{localStorage.clear();Reflect.deleteProperty(Element.prototype,'scrollIntoView');scrollLog=null;document.body.replaceChildren();});

const ok=value=>({ok:true,value});
const NO_ANNOTATIONS=new Map();
const HEAD='a'.repeat(40);
const BASE='origin/main';
const URL7='https://github.com/octo/demo/pull/7';
const file=(path,overrides={})=>({path,previousPath:null,status:'modified',binary:false,oversized:false,untracked:false,submodule:false,
  layer:'implementation',digest:'d-'+path,additions:0,deletions:0,hunks:[],...overrides});
const APP=file('src/app.ts',{additions:2,deletions:2,hunks:[
  {oldStart:3,oldLines:3,newStart:3,newLines:4,lines:[' const a3 = 3','-const x = 4','+const y = 4','+const z = 5',' const a5 = 6']},
  {oldStart:10,oldLines:2,newStart:11,newLines:1,lines:[' const a10 = 11','-const w = 12']}]});
const ADDED=file('src/new.ts',{status:'added',untracked:true,additions:2,hunks:[{oldStart:1,oldLines:0,newStart:1,newLines:2,lines:['+export const added = 1','+']}]});
const LOGO=file('assets/logo.png',{binary:true});
const GONE=file('docs/gone.txt',{status:'deleted',deletions:1,hunks:[{oldStart:1,oldLines:1,newStart:1,newLines:0,lines:['-bye']}]});
const MOVED=file('lib/b.txt',{status:'renamed',previousPath:'lib/a.txt'});
const TEST=file('src/app.spec.ts',{layer:'test',additions:1,hunks:[{oldStart:1,oldLines:0,newStart:1,newLines:1,lines:['+it()']}]});
const APP_TEXT=['const a1 = 1','const a2 = 2','const a3 = 3','const y = 4','const z = 5','const a5 = 6','const a6 = 7','const a7 = 8',
  'const a8 = 9','const a9 = 10','const a10 = 11','const t12 = 12','const t13 = 13'].join('\n')+'\n';
const LOCAL={base:BASE,files:[APP,ADDED,LOGO,GONE,MOVED,TEST],omitted:2};
const CHANGE={headSha:HEAD,files:[APP,GONE],localAhead:1,fileUrls:{'src/app.ts':`https://github.com/octo/demo/blob/${HEAD}/src/app.ts`}};
const COMMITS={headSha:HEAD,truncated:false,commits:['1','2','3'].map((n,index)=>({sha:n.repeat(40),parent:index===0?null:String(index).repeat(40),
  title:`commit ${n}`,author:'octo',authoredAt:'2026-10-09T00:00:00Z'}))};
const BASES={automatic:{name:BASE,worktree:false},remote:[{ref:'refs/remotes/origin/main',name:BASE}],local:[{ref:'refs/heads/topic',name:'topic'}]};
/** A line thread on the new side at the head, with one comment. */
const thread=async(id,path,line,body)=>{
  const {reviewThread,reviewComment}=await load('tests/thread-fixtures.client.ts');
  const at={commit:HEAD,startLine:line,endLine:line};
  return reviewThread({id,path,current:at,original:at,comments:[reviewComment({body})]});
};

/**
 * Props of ChangesTab for one run, as the original spec mounts it: stores for the panel, the tab's visibility and
 * navigation, the choices and the extensions; reads that answer with the fixtures above and log each call.
 */
async function harness({source={kind:'local'},review=null}={}) {
  const [{changesAddress,CHANGES_KIND},{createChangesStore},{ReviewQueue},{ViewedFiles},{en},fixtures,runtime]=await Promise.all([
    load('src/client/changes-address.ts'),load('src/client/changes-store.ts'),load('src/client/review-queue.ts'),
    load('src/client/viewed-files.ts'),load('src/client/locales.ts'),load('tests/client-fixtures.client.ts'),
    import(/* @vite-ignore */ O+'node_modules/@deepseek-ai/dsh-client-test-runtime/src/index.ts')]);
  const {bindSnapshotSelector,makeTranslate}=runtime;
  const english=makeTranslate(en);
  const t=(key,params)=>english(key,{forge:'GitHub',noun:'PR',...params});
  const state=source.kind==='local'
    ?fixtures.ready({local:{base:BASE,files:[{path:'src/app.ts',additions:2,deletions:2,binary:false}]}})
    :fixtures.ready({changeRequests:[fixtures.entry(7,fixtures.snapshot(7))]});
  return (framework,log,React)=>{
    const contentId=changesAddress({sessionId:'s1',source});
    const panel=createSnapshotStore({state,disconnected:false});
    const visibility=createSnapshotStore(true);
    const navigation=createSnapshotStore({address:contentId,params:{},revision:1});
    const useVisible=bindSnapshotSelector(visibility);
    const useNavigation=bindSnapshotSelector(navigation);
    const usePanelOf=bindSnapshotSelector(panel);
    const none=bindSnapshotSelector({getSnapshot:()=>undefined,subscribe:()=>()=>{}});
    const store=createChangesStore().create();
    const aborter=new AbortController();
    const called=name=>(...args)=>{log.push([name,...args.filter(arg=>!(arg instanceof AbortSignal)).map(arg=>typeof arg==='function'?'fn':arg)]);};
    const reads={
      localDiff:async(...args)=>{called('localDiff')(...args);return ok(LOCAL);},
      localWrite:async(...args)=>{called('localWrite')(...args);return ok({undo:'tree-1'});},
      diffBases:async(...args)=>{called('diffBases')(...args);return ok(BASES);},
      localText:async(...args)=>{called('localText')(...args);return ok(APP_TEXT);},
      changeRequestDiff:async(...args)=>{called('changeRequestDiff')(...args);return ok(CHANGE);},
      changeRequestText:async(...args)=>{called('changeRequestText')(...args);return ok(APP_TEXT);},
      localCommits:async(...args)=>{called('localCommits')(...args);return ok(COMMITS);},
      changeRequestCommits:async(...args)=>{called('changeRequestCommits')(...args);return ok(COMMITS);},
      changeRequestViewed:async(...args)=>{called('changeRequestViewed')(...args);return ok(null);},
      setFileViewed:async(...args)=>{called('setFileViewed')(...args);return ok(undefined);},
      changeRequestReview:async(...args)=>{called('changeRequestReview')(...args);
        return review===null?ok(null):ok(review);},
      changeRequestReviewWrite:async(...args)=>{called('changeRequestReviewWrite')(...args);return ok({ok:true});},
      submitReview:async(...args)=>{called('submitReview')(...args);return ok({ok:true,url:URL7});},
    };
    const queue=new ReviewQueue('parity-review-'+log.length+Math.random());
    return {
      useTabInfo:()=>({sidebar:{expanded:true,fullscreen:false},panel:{id:'pane-1',isFloating:false},
        tab:{id:'tab-changes',kind:CHANGES_KIND,contentId,title:'Changes',visible:useVisible(value=>value),
          navigation:useNavigation(value=>value),signal:aborter.signal,
          actions:{bindCommands:()=>()=>{},openResource:called('openResource'),openTab:called('openTab'),close:called('close')}}}),
      sessionId:'s1',
      useStore:select=>select(React.useSyncExternalStore(store.subscribe,store.getSnapshot)),
      actions:store.actions,
      usePanel:(key,select,equal)=>{const use=key==='visible'?usePanelOf:none;return select===undefined?use(value=>value):use(select,equal);},
      useExtensions:bindSnapshotSelector(createSnapshotStore({state:{lenses:[],maxAnnotationsPerFile:100},disconnected:false})),
      useLenses:bindSnapshotSelector(createSnapshotStore([])),
      useAnnotations:(_key,select)=>select===undefined?NO_ANNOTATIONS:select(NO_ANNOTATIONS),
      renderSlot:()=>null,
      reconnect:called('reconnect'),openLink:called('openLink'),copyPath:called('copyPath'),createChangeRequest:called('createChangeRequest'),
      addReviewToInput:(...args)=>{called('addReviewToInput')(...args);return true;},addThreadToInput:(...args)=>{called('addThreadToInput')(...args);return true;},
      reviewQueue:()=>queue,report:called('report'),changesLens:()=>({dispose(){},async *[Symbol.asyncIterator](){}}),
      viewedFiles:new ViewedFiles('s1'),...reads,t,
    };
  };
}

// Steps: every DOM step runs in an act that renders React, then flushes Svelte, as the swapped specs do.
let reactFlush;
const settle=async({React})=>{for(let i=0;i<4;i+=1) await React.act(async()=>{await new Promise(resolve=>setTimeout(resolve,0));});};
// After the action, the reads it started answer before the step is recorded, so each step compares a settled view.
const act=fn=>async(context)=>{
  const {React,query,queryAll}=context;
  React.act(()=>{fn({query,queryAll});reactFlush(()=>{});flushSync();});
  await settle(context);
};
const click=selector=>act(({query})=>{const node=query(selector);if(!node)throw Error('no '+selector);node.click();});
const clickLabel=label=>click(`[aria-label="${label}"]`);
const clickText=(selector,text)=>act(({queryAll})=>{const node=queryAll(selector).find(n=>n.textContent.trim().startsWith(text));if(!node)throw Error('no '+selector+' '+text);node.click();});
const change=(selector,value)=>act(({query})=>{
  const node=query(selector);
  const proto=node instanceof HTMLTextAreaElement?HTMLTextAreaElement.prototype:HTMLInputElement.prototype;
  Object.getOwnPropertyDescriptor(proto,'value').set.call(node,value);
  node.dispatchEvent(new Event('input',{bubbles:true}));
});
const key=(selector,keyName)=>act(({query})=>{query(selector).dispatchEvent(new KeyboardEvent('keydown',{key:keyName,bubbles:true,cancelable:true}));});

/** A tree without the empty markers the bridge leaves where a Svelte port is mounted (office-bridge.svelte.js). */
const unmarked=nodes=>nodes.filter(node=>!(node?.tag==='template' && node.attributes?.['data-svelte-port']!==undefined))
  .map(node=>node?.tag ? {...node,children:unmarked(node.children)} : node);

/** Mount the original and the port with the same harness and steps; returns [expected, actual]. */
async function compare(options,steps) {
  reactFlush ??= (await import(/* @vite-ignore */ REACT_DOM)).default.flushSync;
  const {ChangesTab:Original}=await load('src/client/ChangesTab.tsx');
  const {ChangesTab:Port}=await ports['client/ChangesTab.tsx']();
  const props=await harness(options);
  const record=async component=>{
    let current;
    const withProps=(framework,log,React)=>{scrollLog=log;return current=props(framework,log,React);};
    const replay=[['settle',settle],...steps].map(([label,step])=>[label,context=>step({...context,props:current})]);
    // Svelte ids start where parity.js renames them from (its SVELTE_ID_START), as in its own Svelte runs.
    (globalThis.__svelte ??= {}).uid=900000;
    const out=await run('react',component,withProps,replay);
    return out.map(({step,root,portals,log})=>({step,root:unmarked(root),portals:unmarked(portals),log}));
  };
  const expected=await record(Original);
  localStorage.clear();
  const actual=await record(Port);
  if(process.env.PARITY_DEBUG) console.log(JSON.stringify({expected,actual},null,1));
  if(process.env.PARITY_DUMP) {
    const {writeFileSync}=await import('node:fs');
    const name=process.env.PARITY_DUMP+'-'+expect.getState().currentTestName.replace(/\W+/g,'-').slice(-40);
    writeFileSync(name+'.expected.json',JSON.stringify(expected,null,1));
    writeFileSync(name+'.actual.json',JSON.stringify(actual,null,1));
  }
  for(let i=0;i<expected.length;i+=1) expect({step:actual[i]?.step,...actual[i]}).toEqual({step:expected[i].step,...expected[i]});
  expect(actual.length).toBe(expected.length);
  return expected;
}

describe('ChangesTab parity',()=>{
  it('draws local changes, then reads them in another layout, folds tests and filters the tree',async()=>{
    const expected=await compare({},[
      ['split',clickLabel('Side by side')],
      ['wrap',clickLabel('Wrap lines')],
      ['tests',click('[data-forge-hide-tests]')],
      ['collapse all',clickLabel('Collapse all files')],
      ['filter',change('[data-forge-file-tree] input','app')],
      ['tree pick',click('[data-forge-file-tree] button[aria-label="src/app.ts"]')],
      ['tree right',clickLabel('Move file tree to the right')],
      ['tree hidden',clickLabel('Hide file tree')],
      ['tree left',clickLabel('Show file tree on the left')],
    ]);
    expect(expected[1].root.length).toBeGreaterThan(0);
    // Picking a file in the tree scrolls to its section in that step.
    const scrolls=record=>record.log.filter(entry=>entry[0]==='scroll').length;
    const pick=expected.findIndex(record=>record.step==='tree pick');
    expect(scrolls(expected[pick])).toBeGreaterThan(scrolls(expected[pick-1]));
    expect(expected[1].log.map(entry=>entry[0])).toContain('localDiff');
  });
  it('reads another scope and compares with another base',async()=>{
    await compare({},[
      ['scope menu',click('[data-forge-scope]')],
      ['staged',clickText('[role="menuitem"]','Staged')],
      ['settle',settle],
      ['branch menu',click('[data-forge-scope]')],
      ['branch',clickText('[role="menuitem"]','Branch')],
      ['settle',settle],
      ['base menu',click('[data-forge-base]')],
      ['settle',settle],
      ['topic',clickText('[role="menuitem"]','topic')],
      ['settle',settle],
    ]);
  });
  it('marks a file viewed, collapses a file, expands its context and asks before a restore',async()=>{
    await compare({},[
      ['expand',click('[data-forge-diff-file="src/app.ts"] [data-forge-diff-gap]')],
      ['settle',settle],
      ['viewed',click('[data-forge-diff-file="src/app.ts"] input[type="checkbox"]')],
      ['viewed key',key('[data-forge-changes-scroll]','v')],
      ['collapse',click('[data-forge-diff-file="src/new.ts"] button[aria-expanded]')],
      ['scope menu',click('[data-forge-scope]')],
      ['unstaged',clickText('[role="menuitem"]','Unstaged')],
      ['file menu',click('[data-forge-diff-file="src/app.ts"] button[aria-haspopup="menu"]')],
      ['restore',clickText('[role="menuitem"]','Restore file')],
      ['cancel',clickText('[role="dialog"] button','Cancel')],
    ]);
  });
  it('quotes a line of the local diff to the Session input',async()=>{
    await compare({},[
      ['select',click('[data-forge-diff-file="src/app.ts"] button[aria-label="Select line R4"]')],
      ['comment',click('[data-forge-diff-file="src/app.ts"] button[aria-label="Add comment"]')],
      ['type',change('[data-forge-diff-file="src/app.ts"] textarea','Explain this')],
      ['add',clickText('[data-forge-diff-file="src/app.ts"] button','Add to input')],
      ['settle',settle],
    ]);
  });
  it('heads a change request, places its threads and opens the thread list and the review dialog',async()=>{
    const review={headSha:HEAD,viewer:'lin',threads:[await thread('t1','src/app.ts',4,'Why y?'),await thread('t2','docs/gone.txt',1,'Keep it')],
      truncated:false,pendingReview:null,viewerCanReview:true,reviewEvents:['comment','approve','request-changes']};
    await compare({source:{kind:'change',url:URL7},review},[
      ['settle',settle],
      ['threads',click('[data-forge-threads-toggle]')],
      ['thread',click('[data-forge-thread-item="t2"]')],
      ['settle',settle],
      ['review',clickText('button','Submit review')],
      ['summary',change('[role="dialog"] textarea','Looks good')],
      ['close',clickLabel('Close')],
    ]);
  });
});

describe('foldedHunks parity',()=>{
  it('folds the hunks a lens keeps no line of, on either side, as the original does',async()=>{
    const {foldedHunks:expected}=await load('src/client/lens-filter.ts');
    const {foldedHunks:actual}=await import('../../../app/src/experimental/client-ui-forge/lens-filter.svelte.js');
    const hunks=[
      {oldStart:3,oldLines:0,newStart:3,newLines:2,lines:['+a','+b']},
      {oldStart:10,oldLines:2,newStart:12,newLines:0,lines:['-c','-d']},
      {oldStart:20,oldLines:3,newStart:20,newLines:3,lines:[' e','-f','+F',' g']},
      {oldStart:40,oldLines:1,newStart:40,newLines:1,lines:['-h','+H']},
    ];
    const cases=[
      {},
      {ranges:{old:[],new:[]}},
      // A range across the point where an insertion has no old lines, and one across where a deletion has no new lines.
      {ranges:{old:[{start:1,end:5}],new:[{start:10,end:14}]}},
      {ranges:{old:[{start:21,end:21}],new:[]}},
      {ranges:{old:[],new:[{start:40,end:40}]}},
      {ranges:{old:[{start:41,end:60}],new:[{start:1,end:2}]}},
    ];
    for(const keep of cases) expect([...actual(hunks,keep)]).toEqual([...expected(hunks,keep)]);
  });
});
