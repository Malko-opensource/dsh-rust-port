// Parity of the client-ui-forge rune modules ported from React hooks against the original hooks (hook-parity.js): the
// scenarios of the original specs, and the paths the original package covers only through its components, replayed in
// both frameworks; each record holds what the hook returns and the calls it made.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-hooks.test.js
import {afterEach,beforeEach,describe,expect,it,vi} from 'vitest';
import {compareHook} from './hook-parity.js';
import {createLocalWrites} from '../../../app/src/experimental/client-ui-forge/local-writes.svelte.js';
import {createPlacedThreads,createThreadRead} from '../../../app/src/experimental/client-ui-forge/thread-state.svelte.js';
import {createContextHighlight,oldSideLines} from '../../../app/src/experimental/client-ui-forge/highlight-context.svelte.js';
import {createHostViewed} from '../../../app/src/experimental/client-ui-forge/host-viewed.svelte.js';
/**
 * A hook input passed as it is: the test mounts Svelte props as a deep $state proxy, which would hand the port new
 * proxies of the same arrays and objects; an instance of a class is not proxied, so both frameworks see the same objects.
 */
class Input {constructor(values){Object.assign(this,values);}}
const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/{local-writes,host-viewed,thread-state,highlight-context}.ts');
const original=async(path,name)=>(await originals[O+'src/client/'+path]())[name];
const microtasks=async()=>{for(let i=0;i<20;i++) await Promise.resolve();};
/** Run `fn` and let what it settles run, inside React's act or before Svelte's flush. */
const settle=fn=>async({framework,React,dispatch})=>{
  if(framework==='react') await React.act(async()=>{fn();await microtasks();});
  else {dispatch(fn);await microtasks();dispatch(()=>{});}
};

describe('createLocalWrites',()=>{
  let useLocalWrites;
  beforeEach(async()=>{useLocalWrites=await original('local-writes.ts','useLocalWrites');});
  const file=(path,over={})=>({path,previousPath:null,status:'modified',binary:false,oversized:false,untracked:false,submodule:false,layer:'implementation',digest:'d-'+path,additions:1,deletions:0,hunks:[],...over});
  const FILE=file('src/app.ts');
  /** Per framework: the writes waiting for an answer, and the undo of the last notice that offered one. */
  const W={};
  const setup=(rereading=false)=>(framework,log)=>{
    const w=W[framework]={pending:[],undo:null};
    const deps=reread=>({
      localWrite:request=>{log.push(['write',request]);return new Promise(resolve=>{w.pending.push(resolve);});},
      report:(key,options={})=>{log.push(['report',key,{...options,undo:options.undo===undefined?undefined:'offered'}]);if(options.undo) w.undo=options.undo;},
      reread:()=>log.push('reread'),rereading:reread,
    });
    w.deps=deps;
    // Each distinct result, write and confirmation gets a number: the original makes new ones on every render.
    const ids=new Map();
    const id=value=>{if(value===undefined) return null;if(!ids.has(value)) ids.set(value,ids.size);return ids.get(value);};
    return {input:deps(rereading),show:r=>({id:id(r),write:id(r.write),confirm:id(r.restoring?.confirm),writing:r.writing,restoring:r.restoring?.file.path ?? null})};
  };
  const run=(steps,rereading)=>compareHook(useLocalWrites,createLocalWrites,setup(rereading),steps);
  const write=(kind,files)=>async c=>{await settle(()=>c.result().write(kind,files))(c);};
  const answer=result=>async c=>{await settle(()=>W[c.framework].pending.shift()(result))(c);};
  const ok=(undo=null)=>({ok:true,value:{undo}});
  const refused=(code,message)=>({ok:false,error:{code,message}});
  it('starts no write and asks for no restoration while the scope is read again',async()=>{
    const records=await run([['stage',write('stage',[FILE])],['restore',write('restore',[FILE])],
      ['read',async c=>c.update({input:W[c.framework].deps(false)})],['stage again',write('stage',[FILE])]],true);
    expect(records.at(-1).log).toEqual([['write',{kind:'stage',files:[{path:'src/app.ts',digest:'d-src/app.ts'}]}]]);
  });
  it('writes through a kept result in the batch that starts a reread, as the last render had none',async()=>{
    const records=await run([['reread and stage',async c=>{c.dispatch(()=>{c.queue(W[c.framework].deps(true));c.result().write('stage',[FILE]);});}],
      ['renders again',async c=>c.update({input:W[c.framework].deps(true)})],['ask',write('restore',[FILE])],['renders',async c=>c.update({input:W[c.framework].deps(false)})]]);
    expect(records[1].log).toEqual([['write',{kind:'stage',files:[{path:'src/app.ts',digest:'d-src/app.ts'}]}]]);
  });
  it('stages with an undo, refuses a second press and an undo while writing, and reports a failed undo',async()=>{
    await run([['stage',write('stage',[FILE])],['again',write('unstage',[FILE])],['staged',answer(ok('tree-1'))],
      ['undo',async c=>{await settle(()=>W[c.framework].undo())(c);}],['undo again',async c=>{await settle(()=>W[c.framework].undo())(c);}],
      ['undo refused',answer(refused('forgePanel/local-stale','stale'))]]);
  });
  it('unstages several files naming both paths of a rename, without an undo when the Host offers none',async()=>{
    await run([['unstage',write('unstage',[FILE,file('src/new.ts',{previousPath:'src/old.ts'})])],['unstaged',answer(ok(null))],
      ['stage many',write('stage',[FILE,file('b.ts')])],['staged',answer(ok('tree'))]]);
  });
  it('asks before restoring, cancels, confirms, and names a deleted untracked file',async()=>{
    await run([['ask',write('restore',[FILE,file('other.ts')])],['cancel',async c=>{await settle(()=>c.result().restoring.cancel())(c);}],
      ['ask again',write('restore',[FILE])],['confirm',async c=>{await settle(()=>c.result().restoring.confirm())(c);}],['restored',answer(ok())],
      ['untracked',write('restore',[file('new.txt',{untracked:true})])],['confirm 2',async c=>{await settle(()=>c.result().restoring.confirm())(c);}],['deleted',answer(ok())]]);
  });
  it('names a refusal by its code and any other failure by its message',async()=>{
    await run([['stage',write('stage',[FILE])],['stale',answer(refused('forgePanel/local-stale','x'))],['stage 2',write('stage',[FILE])],
      ['replaced',answer(refused('forgePanel/local-path-replaced','y'))],['stage 3',write('stage',[FILE])],['other',answer(refused('gateway/internal','disk full'))]]);
  });
});

describe('createThreadRead',()=>{
  let useThreadRead,fx;
  beforeEach(async()=>{
    useThreadRead=await original('thread-state.ts','useThreadRead');
    fx=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/thread-fixtures.client.ts');
  });
  const URL7='https://github.com/octo/demo/pull/7';
  const data=(headSha,threads=1)=>({headSha,viewer:'octo',threads:Array.from({length:threads},()=>fx.reviewThread()),truncated:false,pendingReview:null,viewerCanReview:true,reviewEvents:[]});
  /** Per framework: the reads waiting for an answer, with their abort signals, and the reader passed as input. */
  const T={};
  const setup=(over={})=>(framework,log)=>{
    const t=T[framework]={pending:[]};
    t.read=(url,head,fresh,signal)=>{log.push(['read',url,head,fresh]);return new Promise(resolve=>{t.pending.push({resolve,signal});});};
    t.input={visible:true,url:URL7,head:'h1',updatedAt:'u1',statusAt:1,attempt:0,revision:0,read:t.read,...over};
    // Each distinct result gets a number: the original returns its read state itself, or a new empty read every render.
    const ids=new Map();
    const id=value=>{if(!ids.has(value)) ids.set(value,ids.size);return ids.get(value);};
    return {input:t.input,show:r=>({id:id(r),review:r.review===null?null:{head:r.review.headSha,threads:r.review.threads.length},failure:r.failure})};
  };
  const run=(steps,over)=>compareHook(useThreadRead,createThreadRead,setup(over),steps);
  const change=over=>async c=>{const t=T[c.framework];t.input={...t.input,...over};c.update({input:t.input});};
  const answer=(index,result)=>async c=>{await settle(()=>T[c.framework].pending[index].resolve(result))(c);};
  const aborted=async c=>{c.log.push(['aborted',T[c.framework].pending.map(read=>read.signal.aborted)]);};
  const ok=value=>({ok:true,value});
  const fail=(code,message)=>({ok:false,error:{code,message}});
  it('reads only while the panel shows, then shows the threads read',async()=>{
    await run([['shown',change({visible:true})],['answer',answer(0,ok(data('h1',2)))]],{visible:false});
  });
  it('reads afresh on a retry, keeps the threads read earlier on a failure, and shows no failure where reviews are unsupported',async()=>{
    await run([['answer',answer(0,ok(data('h1')))],['retry',change({attempt:1})],['failed',answer(1,fail('gateway/internal','down'))],
      ['write',change({revision:1})],['unsupported',answer(2,fail('forgePanel/review-unsupported','no'))],
      ['status',change({statusAt:2})],['stale head',answer(3,fail('forgePanel/stale-head','moved'))],
      ['updated',change({updatedAt:'u2'})],['current',answer(4,ok(data('h1',3)))],
      // A new input with the same values reads nothing again, as the original effect's dependencies are its values.
      ['same values',change({})]]);
  });
  it('drops the read of a change request it moved on from, and shows nothing of the old one',async()=>{
    const records=await run([['answer 7',answer(0,ok(data('h1',2)))],['retry',change({attempt:1})],
      ['other',change({url:'https://github.com/octo/demo/pull/8',head:'h8'})],['aborted',aborted],
      ['late',answer(1,ok(data('h1')))],['answer',answer(2,fail('gateway/internal','down'))],['head gone',change({head:null})]]);
    // Every read the effect started before the change request changed is aborted; the read of PR 8 is not.
    expect(records.at(-1).log).toContainEqual(['aborted',[true,true,false]]);
    // Right after the change request changed, nothing of PR 7 shows, though its threads were read.
    expect(JSON.stringify(records[1].root)).toContain('\\"threads\\":2');
    expect(JSON.stringify(records[3].root)).toContain('\\"review\\":null,\\"failure\\":null}');
  });
});

describe('createPlacedThreads',()=>{
  let usePlacedThreads,fx;
  beforeEach(async()=>{
    usePlacedThreads=await original('thread-state.ts','usePlacedThreads');
    fx=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/thread-fixtures.client.ts');
  });
  const HEAD='a'.repeat(40), OLD='b'.repeat(40);
  const review=()=>({headSha:HEAD,viewer:null,truncated:false,pendingReview:null,viewerCanReview:false,reviewEvents:[],threads:[
    fx.reviewThread({path:'a.ts'}),fx.reviewThread({path:'a.ts',resolved:true}),fx.reviewThread({path:'a.ts',subject:'file',current:null,original:null}),
    fx.reviewThread({path:'b.ts',current:null,original:{commit:OLD,startLine:2,endLine:4}}),fx.reviewThread({path:'b.ts',side:'L'})]});
  const hook=input=>usePlacedThreads(input.review,input.view);
  const create=get=>createPlacedThreads(()=>get().review,()=>get().view);
  const setup=(input)=>()=>{
    // Each distinct result object gets a number: an unchanged number means the result was kept, as the original's memo keeps it.
    const ids=new Map();
    const id=value=>{if(!ids.has(value)) ids.set(value,ids.size);return ids.get(value);};
    return {input,show:r=>({id:id(r.files),entries:r.entries.map(e=>[e.thread.path,e.place]),
      files:[...r.files].map(([path,group])=>[path,group.lines.length,group.file.length,group.outdated.length,group.unresolved]),unresolved:[...r.unresolved]})};
  };
  it('places threads on the shown head, on another commit, and across commits, and keeps the result while its inputs stay',async()=>{
    const shared=review();
    const commits=[OLD,HEAD];
    await compareHook(hook,create,setup(new Input({review:shared,view:{commits:null,end:HEAD}})),[
      ['same inputs, new view object',async c=>c.update({input:new Input({review:shared,view:{commits:null,end:HEAD}})})],
      ['older end',async c=>c.update({input:new Input({review:shared,view:{commits,end:OLD}})})],
      ['head end',async c=>c.update({input:new Input({review:shared,view:{commits,end:HEAD}})})],
      ['new commits array',async c=>c.update({input:new Input({review:shared,view:{commits:[OLD,HEAD],end:HEAD}})})],
      ['no view',async c=>c.update({input:new Input({review:shared,view:null})})],['no review',async c=>c.update({input:new Input({review:null,view:{commits:null,end:HEAD}})})]]);
  });
});

describe('createContextHighlight',()=>{
  let useContextHighlight;
  // The original spec's file, hunks and recording highlighter (tests/highlight-context.client.spec.tsx).
  const NEW_SIDE=['a1','a2','a3','y','z','a5','a6','a7','a8','a9','a10','t12','t13'];
  const HUNKS=[{oldStart:3,oldLines:3,newStart:3,newLines:4,lines:[' a3','-x','+y','+z',' a5']},{oldStart:10,oldLines:2,newStart:11,newLines:1,lines:[' a10','-w']}];
  const SIDES={new:NEW_SIDE,old:oldSideLines(NEW_SIDE,HUNKS)};
  const RUNS=[{side:'new',first:1,last:6,texts:NEW_SIDE.slice(0,6)},{side:'old',first:10,last:11,texts:['a10','w']}];
  const recorder=log=>code=>{log.push(['highlight',code.split('\n').length]);return code.split('\n').map((text,index)=>[{text,style:{color:`c${index}`}}]);};
  beforeEach(async()=>{
    useContextHighlight=await original('highlight-context.ts','useContextHighlight');
    vi.useFakeTimers();
    vi.stubGlobal('requestIdleCallback',undefined);
  });
  afterEach(()=>{window.getSelection()?.removeAllRanges();vi.useRealTimers();vi.unstubAllGlobals();});
  /** Per framework: the root, the latest input, and the idle work queued where the browser has idle callbacks. */
  const C={};
  const hook=input=>useContextHighlight(input.runs,input.sides,input.change,input.highlighter,input.root,input.selecting);
  const create=get=>createContextHighlight(()=>get().runs,()=>get().sides,()=>get().change,()=>get().highlighter,()=>get().root.current,()=>get().selecting);
  const setup=(over={},idle=false)=>(framework,log)=>{
    const root=document.createElement('div');
    root.textContent='code';
    document.body.append(root);
    const c=C[framework]={queued:[],log};
    if(idle) {
      vi.stubGlobal('requestIdleCallback',work=>c.queued.push(work));
      vi.stubGlobal('cancelIdleCallback',handle=>log.push(['cancel',handle]));
    }
    c.input=new Input({runs:RUNS,sides:SIDES,change:'c1',highlighter:recorder(log),root:{current:root},selecting:false,...over});
    // Each distinct result map gets a number, so a kept result shows the same number.
    const ids=new Map();
    const id=value=>{if(!ids.has(value)) ids.set(value,ids.size);return ids.get(value);};
    return {input:c.input,show:r=>({id:id(r),spans:[...r].map(([key,lines])=>[key,[...lines]])})};
  };
  const set=over=>async c=>{const x=C[c.framework];x.input=new Input({...x.input,...over(x)});c.update({input:x.input});};
  const advance=ms=>async c=>c.dispatch(()=>{vi.advanceTimersByTime(ms);});
  const all=async c=>c.dispatch(()=>{vi.runAllTimers();});
  const run=(steps,over,idle)=>compareHook(hook,create,setup(over,idle),steps);
  it('applies the tokens of the runs after other lines once each has had an idle turn',async()=>{
    const records=await run([['16',advance(16)],['32',advance(16)]]);
    expect(records.at(-1).root).not.toEqual(records[1].root);
    expect(JSON.stringify(records.at(-1).root)).toContain('c1:old:10:11');
  });
  it('keeps the tokens under their change, so another change of the file finds none before or after its text is read',async()=>{
    await run([['all',all],['c2 unread',set(x=>({sides:undefined,change:'c2',highlighter:recorder(x.log)}))],
      ['c2 read',set(x=>({sides:{new:NEW_SIDE,old:['x',...SIDES.old]},change:'c2',highlighter:recorder(x.log)}))],['all 2',all]]);
  });
  it('waits for the whole file and for a grammar, keeps tokens across a new highlighter, and starts over for another file',async()=>{
    const records=await run([['all',all],['file',set(()=>({sides:SIDES,highlighter:()=>undefined}))],['all 2',all],
      ['grammar',set(x=>({highlighter:recorder(x.log)}))],['all 3',all],['same runs',set(x=>({runs:[...RUNS],highlighter:recorder(x.log)}))],['all 4',all],
      ['other file',set(()=>({sides:{...SIDES}}))],['all 5',all]],{sides:undefined});
    // The result of 'all 3' is kept through 'all 4' without a second read.
    const at=step=>records.find(record=>record.step===step);
    expect(at('all 4').root).toEqual(at('all 3').root);
    expect(at('all 4').log.filter(entry=>entry[0]==='highlight')).toHaveLength(1);
  });
  it('defers the update while the reader drags or selects text inside the file',async()=>{
    await run([['all',all],['select',async c=>{const range=document.createRange();range.selectNodeContents(C[c.framework].input.root.current);window.getSelection().addRange(range);}],
      ['released',set(()=>({selecting:false}))],['change',async c=>c.dispatch(()=>{document.dispatchEvent(new Event('selectionchange'));})],
      ['unselect',async c=>c.dispatch(()=>{window.getSelection().removeAllRanges();document.dispatchEvent(new Event('selectionchange'));})]],{selecting:true});
  });
  it('applies deferred tokens as soon as a drag ends without a selection',async()=>{
    const records=await run([['all',all],['released',set(()=>({selecting:false}))]],{selecting:true});
    expect(JSON.stringify(records.at(-1).root)).toContain('c1:old:10:11');
  });
  it('compares a finished run with the tokens shown when a drag ends and the runs change in one update',async()=>{
    // While dragging, the runs go away; releasing the drag applies the pending (empty) tokens in the same update that
    // brings the cached run back, whose tokens equal what the last render showed, so they stay pending no more.
    const records=await run([['all',all],['drag, no runs',set(()=>({selecting:true,runs:[]}))],['all 2',all],
      ['release with runs',set(()=>({selecting:false,runs:RUNS}))],['all 3',all]]);
    expect(JSON.stringify(records.find(r=>r.step==='all').root)).toContain('c1:old:10:11');
  });
  it('keeps its idle work going through a new input with the same values',async()=>{
    // The first run needs no highlighting (it starts at line 1); the second is highlighted at 32 ms, unless the work restarted.
    const records=await run([['8',advance(8)],['same values',set(()=>({}))],['16',advance(8)],['32',advance(16)]]);
    expect(records.at(-1).log.filter(entry=>entry[0]==='highlight')).toHaveLength(1);
  });
  it('uses idle callbacks where the browser has them and cancels pending work when unmounted',async()=>{
    const records=await run([['first',async c=>c.dispatch(()=>C[c.framework].queued[0]())],['second',async c=>c.dispatch(()=>C[c.framework].queued[1]())],
      ['other file',set(()=>({sides:{...SIDES}}))]],{},true);
    expect(JSON.stringify(records.at(-2).root)).toContain('c1:old:10:11');
    for(const framework of ['react','svelte']) expect(C[framework].log.slice(records.at(-1).log.length)).toEqual([['cancel',3]]);
  });
});

describe('createHostViewed',()=>{
  let useHostViewed;
  beforeEach(async()=>{useHostViewed=await original('host-viewed.ts','useHostViewed');});
  const URL7='https://github.com/octo/demo/pull/7';
  const file=path=>({path,previousPath:null,status:'modified',binary:false,oversized:false,untracked:false,submodule:false,layer:'implementation',digest:'d-'+path,additions:1,deletions:0,hunks:[]});
  const FILES=['a.ts','b.ts','c.ts'].map(file);
  const owner=(over={},files={'b.ts':'viewed','c.ts':'dismissed'})=>({url:URL7,headSha:'h1',files:FILES,viewed:{kind:'read',files},...over});
  /** Per framework: the saves waiting for an answer, the latest input, and the latest result's actions. */
  const V={};
  const hook=input=>useHostViewed(input.owner,input.save,input.failed);
  const create=get=>createHostViewed(()=>get().owner,()=>get().save,()=>get().failed);
  const setup=initial=>(framework,log)=>{
    const v=V[framework]={pending:[]};
    v.input=new Input({owner:initial,
      save:(url,request)=>{log.push(['save',url,request]);return new Promise(resolve=>{v.pending.push(resolve);});},
      failed:failure=>log.push(['failed',failure])});
    return {input:v.input,show:r=>r===null?null:{marks:[...r.marks],unavailable:r.unavailable,saving:FILES.map(f=>r.saving(f.path))}};
  };
  const run=(steps,initial=owner())=>compareHook(hook,create,setup(initial),steps);
  const mark=(path,value)=>async c=>{c.dispatch(()=>{c.log.push(['mark',path,value,c.result().mark(path,value)]);});};
  const answer=(index,result)=>async c=>{await settle(()=>V[c.framework].pending[index](result))(c);};
  const read=next=>async c=>{const v=V[c.framework];v.input=new Input({...v.input,owner:next});c.update({input:v.input});};
  const ok={ok:true,value:undefined};
  const fail=(code,message='m')=>({ok:false,error:{code,message}});
  it('shows a mark at once, locks the file while it saves, and keeps a saved mark until the next read holds it',async()=>{
    const records=await run([['mark',mark('a.ts',true)],['again',mark('a.ts',false)],['saved',answer(0,ok)],['unmark b',mark('b.ts',false)],
      ['same read again',read(owner())],['saved b',answer(1,ok)],['next read',read(owner({},{'a.ts':'viewed'}))]]);
    expect(records.find(r=>r.step==='again').log.at(-1)).toEqual(['mark','a.ts',false,false]);
  });
  it('sends both marks given within one batch, as both act on the same result',async()=>{
    const records=await run([['twice',async c=>{c.dispatch(()=>{c.log.push(['marks',c.current().mark('a.ts',true),c.current().mark('a.ts',false)]);});}],
      ['first saved',answer(0,ok)],['second saved',answer(1,ok)]]);
    expect(records[1].log).toEqual([['save',URL7,{path:'a.ts',viewed:true,headSha:'h1'}],['save',URL7,{path:'a.ts',viewed:false,headSha:'h1'}],['marks',true,true]]);
  });
  it('returns a refused mark to the previous one, names a stale head, and keeps a mark the host may have saved',async()=>{
    await run([['mark',mark('a.ts',true)],['refused',answer(0,fail('gateway/internal','down'))],['mark b',mark('b.ts',false)],
      ['stale',answer(1,fail('forgePanel/stale-head'))],['mark c',mark('c.ts',true)],['unknown',answer(2,fail('forgePanel/action-unknown','maybe'))],
      ['remark c',mark('c.ts',false)],['refused c',answer(3,fail('gateway/internal','again'))]]);
  });
  it('keeps the marks whose writes are in flight across a read at the same head, and drops all for another head',async()=>{
    // The answer for h1 arrives while h2 shows, with a mark of h2 in flight: it changes nothing of h2.
    await run([['mark',mark('a.ts',true)],['same head',read(owner({},{}))],['other head',read(owner({headSha:'h2'},{}))],
      ['mark at h2',mark('b.ts',true)],['late answer',answer(0,fail('gateway/internal','x'))],['back to h1',read(owner())],['answer h2',answer(1,ok)]]);
  });
  it('has no marks without an owner, and none to set while the host\'s marks are unavailable',async()=>{
    await run([['failed read',read(owner({viewed:{kind:'failed',message:'no'}}))],['mark',mark('a.ts',true)],['browser',read(null)]],null);
  });
});

describe('rendered',()=>{
  it('shows the new result to a tracking reader earlier in the flush, and the last one between flushes and to an untracked read before any publication',async()=>{
    const {mount,unmount,flushSync}=await import('svelte');
    const Probe=(await import('./RenderedProbe.svelte')).default;
    const log=[],target=document.createElement('div');
    document.body.append(target);
    const probe=mount(Probe,{target,props:{log}});
    flushSync();
    flushSync(()=>{probe.set(2);log.push(['between flushes',probe.read()]);});
    log.push(['after the flush',probe.read(),target.textContent]);
    unmount(probe);target.remove();
    // The earlier reader's untracked read precedes every publication of the flush and gets the previous result (the
    // documented limit); its tracking read publishes the new one, which its next untracked read then gets.
    expect(log).toEqual([['earlier reader',1,undefined,undefined,undefined],['between flushes',1],['earlier reader',2,1,2,2],['after the flush',2,'2']]);
  });
});

