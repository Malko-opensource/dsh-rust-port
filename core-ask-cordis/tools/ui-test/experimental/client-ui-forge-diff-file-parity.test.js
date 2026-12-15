// Parity of the client-ui-forge diff section ports (DiffFile.svelte and its parts, ReviewThread.svelte) against the
// original React components: identical props, normalized DOM compared after render and after replaying interactions.
// The original package's own specs run against the ports in client-ui-forge-diff-file.test.js.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-forge-diff-file-parity.test.js
import {afterEach,describe,expect,it,vi} from 'vitest';
import {both,childSlots,mark,translator} from './parity.js';
import {en} from '../../../app/src/client-modules/packages/experimental/client-ui-forge/src/client/locales.js';
import {ReviewQueue as PortQueue} from '../../../app/src/experimental/client-ui-forge/review-queue.js';

const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/';
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/src/client/*.{ts,tsx}');
const original=async(path,name)=>{
  const load=originals[O+path];
  if(!load) throw Error('no original '+path);
  const value=(await load())[name];
  if(!value) throw Error('no export '+name+' in '+path);
  return value;
};
const ports=import.meta.glob('../../../app/src/experimental/client-ui-forge/*.svelte');
const port=async name=>(await ports['../../../app/src/experimental/client-ui-forge/'+name+'.svelte']()).default;
const t=translator(en);
afterEach(()=>{document.body.replaceChildren();localStorage.clear();});

const pointer=(type,init={})=>Object.assign(new MouseEvent(type,{bubbles:true,cancelable:true,button:0,...init}),{pointerId:1});
const fire=(selector,make)=>async({query,dispatch})=>{dispatch(()=>{const node=query(selector);if(!node)throw Error('no '+selector);node.dispatchEvent(make());});};
const click=selector=>async({query,dispatch})=>{dispatch(()=>{const node=query(selector);if(!node)throw Error('no '+selector);node.click();});};
const clickText=(selector,text)=>async({queryAll,dispatch})=>{dispatch(()=>{const node=queryAll(selector).find(n=>n.textContent===text);if(!node)throw Error('no '+selector+' '+text);node.click();});};
const type=(selector,value)=>async({query,dispatch})=>{dispatch(()=>{
  const node=query(selector);
  Object.getOwnPropertyDescriptor(HTMLTextAreaElement.prototype,'value').set.call(node,value);
  node.dispatchEvent(new Event('input',{bubbles:true}));
});};
const update=next=>async({update:set,dispatch})=>{dispatch(()=>set(next));};
const line=name=>`button[aria-label="Select line ${name}"]`;

const file={path:'src/a.ts',previousPath:null,status:'modified',binary:false,oversized:false,untracked:false,submodule:false,layer:'implementation',
  digest:'d1',additions:3,deletions:2,hunks:[{oldStart:2,oldLines:3,newStart:2,newLines:4,lines:[' same','-old first','-old last','+new first','+new last','+']}]};
const source={kind:'local',scope:'branch',base:'origin/main',baseRef:null,commits:null};
// Comment drafts kept in the browser belong to a change request.
const change={kind:'change',url:'https://github.com/octo/demo/pull/7',headSha:'h1',commits:null};
const kit=childSlots('forgePanel',{'forge.changes.file.menu':{kind:'list',entries:['pin']}});

/**
 * DiffFile props for one framework: handlers that log, a review with its own browser store, and `extra` on top.
 * `reach` defaults to one that reaches at once; `records` is each framework's own store.
 */
function diffProps(extra={},options={}) {
  return (framework,log,React)=>{
    const Queue=framework==='react'?options.Queue:PortQueue;
    const key='diff-parity-'+framework;
    if(options.drafts) localStorage.setItem(key,JSON.stringify({comments:options.drafts,records:[],body:'',event:'comment',uncertain:null}));
    const records=new Queue(key);
    options.records?.(framework,records);
    const render=kit.renderSlot(framework,React);
    const handlers={
      toggle:f=>log.push(['toggle',f.path]),reveal:p=>log.push(['reveal',p]),expand:(f,i,e)=>log.push(['expand',f.path,i,e]),
      readContext:f=>log.push(['readContext',f.path]),view:(f,v)=>log.push(['view',f.path,v]),write:(f,k)=>log.push(['write',f.path,k]),
      actions:()=>[{label:'diff.openFileInSidebar',run:()=>log.push('open')},{label:'diff.copyPath',run:()=>log.push('copy'),separated:true},
        {label:'diff.restoreFileMenu',run:()=>log.push('never'),disabled:true}],
      section:(p,element)=>log.push(['section',p,element===null?null:element.tagName]),nextThread:p=>log.push(['next',p]),
      reach:options.reach?.(log) ?? {observe:(_element,reached)=>{reached();return ()=>{};}},
      annotation:()=>null,fileMenu:(f,dismiss)=>render('forge.changes.file.menu',{file:f.path,dismiss}),unfold:p=>log.push(['unfold',p]),
    };
    const review=options.review===false?undefined:{source:options.source ?? source,records,addToInput:s=>{log.push(['quote',s.comment.side,s.comment.startLine,s.comment.endLine,s.comment.body]);return true;},
      onQuoted:s=>records.recordAgent(s),queue:async s=>{log.push(['queue',s.comment.body]);return undefined;}};
    return {file,visible:true,expanded:true,large:false,revealed:false,text:undefined,open:new Map(),split:true,wrap:false,badge:'',
      tooltip:file.path,viewed:'unviewed',viewedNote:'Kept in this browser',viewedDisabled:false,handlers,review,t,...extra};
  };
}
async function compare(name,file,props,steps,options={}) {
  const [expected,actual]=await both(await original('src/client/'+file,options.name ?? name),await port(options.port ?? name),props,steps,{svelte:{context:kit.context}});
  expect(actual).toEqual(expected);
  return expected;
}
const Queue=async()=>original('src/client/review-queue.ts','ReviewQueue');

describe('DiffFile',()=>{
  it('draws the header of each state and runs its controls',async()=>{
    const records=await compare('DiffFile','DiffFile.tsx',diffProps({writes:'unstaged',badge:'renamed',
      threads:{lines:[],file:[],outdated:[],unresolved:2,actions:{author:null,addToInput:()=>true,openLink:()=>{},forge:'github',readText:()=>{},inputFailed:()=>{},focused:null,writes:null}}},
    {Queue:await Queue()}),[
      ['toggle',click('button[aria-expanded][aria-label^="Collapse"]')],
      ['viewed',click('input[type=checkbox]')],
      ['restore',click('[data-forge-write=restore]')],
      ['stage',click('[data-forge-write=stage]')],
      ['next thread',click('button[aria-label*="unresolved"]')],
      ['menu',click('button[aria-haspopup=menu]')],
      ['action',clickText('[role=menuitem]','Copy path')],
      ['menu again',click('button[aria-haspopup=menu]')],
      ['close',click('button[aria-haspopup=menu]')],
      ['changed and staged',update({viewed:'changed',writes:'staged',writing:true,badge:''})],
      ['viewed',update({viewed:'viewed',viewedDisabled:true,writes:undefined,visible:false})],
      ['collapsed',update({expanded:false,file:{...file,binary:true,hunks:[]}})],
      ['other path',update({file:{...file,path:'src/b.ts'}})],
    ]);
    expect(records.at(-1).log.filter(entry=>entry[0]==='section')).toEqual([['section','src/a.ts','SECTION'],['section','src/a.ts',null],['section','src/b.ts','SECTION']]);
  });
  it('waits for the scrollport before drawing lines, and draws at once for a thread jump',async()=>{
    const reach=log=>({observe:(_element,reached)=>{log.push('observe');globalThis.__reach=reached;return ()=>log.push('release');}});
    await compare('DiffFile','DiffFile.tsx',diffProps({},{Queue:await Queue(),reach}),[
      ['reached',async({dispatch})=>{dispatch(()=>globalThis.__reach());}],
      ['collapse',update({expanded:false})],
      ['expand',update({expanded:true})],
    ]);
    await compare('DiffFile','DiffFile.tsx',diffProps({},{Queue:await Queue(),reach}),[
      ['jump',update({drawNow:true})],
      ['jump ends',update({drawNow:undefined})],
    ]);
    await compare('DiffFile','DiffFile.tsx',diffProps({large:true},{Queue:await Queue(),reach}),[
      ['reveal',click('button[class*=gap]')],
      ['revealed',update({revealed:true})],
    ]);
  });
  it('draws split and unified lines with collapsed gaps, their steps, and reads the context once',async()=>{
    const far={...file,additions:2,deletions:2,hunks:[{oldStart:2,oldLines:2,newStart:2,newLines:2,lines:[' keep','-a','+A']},
      {oldStart:40,oldLines:2,newStart:40,newLines:2,lines:[' keep 40','-b','+B']}]};
    const text=Array.from({length:60},(_,index)=>index===2?'A':index===40?'B':`line ${index+1}`);
    await compare('DiffFile','DiffFile.tsx',diffProps({file:far},{Queue:await Queue()}),[
      ['loading',update({text:'loading'})],
      ['read',update({text})],
      ['step down',click('[data-forge-gap-step=down]')],
      ['opened',update({open:new Map([[1,{top:20,bottom:0}]])})],
      ['unified',update({split:false})],
      ['wrapped',update({wrap:true})],
      ['added only',update({file:{...far,status:'added',deletions:0,hunks:[{oldStart:0,oldLines:0,newStart:1,newLines:2,lines:['+x','+y']}]},text:undefined})],
    ]);
  });
  it('reads no context for a file whose text it already has, as the original does',async()=>{
    const far={...file,additions:2,deletions:2,hunks:[{oldStart:2,oldLines:2,newStart:2,newLines:2,lines:[' keep','-a','+A']},
      {oldStart:40,oldLines:2,newStart:40,newLines:2,lines:[' keep 40','-b','+B']}]};
    const text=Array.from({length:60},(_,index)=>index===2?'A':index===40?'B':`line ${index+1}`);
    const records=await compare('DiffFile','DiffFile.tsx',diffProps({file:far,text},{Queue:await Queue()}),[
      ['unified',update({split:false})],
      ['other file',update({file:{...far,digest:'d2'}})],
    ]);
    expect(records.at(-1).log.some(entry=>entry[0]==='readContext')).toBe(false);
  });
  it('shows a note in place of lines, with saved comments, host threads, outdated threads and annotations',async()=>{
    const {reviewThread}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/thread-fixtures.client.ts');
    const actions={author:null,addToInput:()=>true,openLink:()=>{},forge:'github',readText:()=>{},inputFailed:()=>{},focused:null,writes:null};
    const line=reviewThread({id:'t-line',path:'src/a.ts'}),whole=reviewThread({id:'t-file',path:'src/a.ts',subject:'file'}),
      old=reviewThread({id:'t-old',path:'src/a.ts',current:null});
    const threads={lines:[{thread:line,place:{kind:'line',side:'R',startLine:3,endLine:3}}],file:[whole],outdated:[old],unresolved:3,actions};
    const annotation=(key,place,digest)=>({source:'notes',annotation:{key,place,version:1,...digest===undefined?{}:{digest}}});
    const records=(framework,queue)=>{
      expect(queue.recordAgent({source:change,comment:{path:'src/a.ts',side:'R',startLine:3,endLine:3,body:'Saved here',hunk:'@@ -2,3 +2,4 @@'}})).toBe(true);
    };
    const drafts=[{source:change,comment:{path:'src/a.ts',side:'L',startLine:3,endLine:3,body:'Draft',hunk:'@@ -2,3 +2,4 @@'}},
      {source:change,comment:{path:'src/a.ts',side:'R',startLine:4,endLine:4,body:'Elsewhere',hunk:'@@ -9 +9 @@'}}];
    const notes={annotationLimit:3,annotations:[annotation('whole','file'),annotation('on line',{side:'R',startLine:3,endLine:3}),
      annotation('earlier',{side:'R',startLine:4,endLine:4},'d0'),annotation('past limit',{side:'R',startLine:4,endLine:4})]};
    for(const variant of [{file:{...file,binary:true,hunks:[]}},{file:{...file,oversized:true,hunks:[]}},{file:{...file,hunks:[]}},{large:true},{}])
      await compare('DiffFile','DiffFile.tsx',diffProps({threads,...notes,...variant},{Queue:await Queue(),records,drafts,source:change}),[
        ['no limit',update({annotationLimit:undefined})],
      ]);
  });
  it('keeps a host thread with its unsent reply while the note before it changes, as React keeps Content\'s children',async()=>{
    const {reviewThread}=await import('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-forge/tests/thread-fixtures.client.ts');
    const writes={write:async()=>({ok:true}),reviewStarted:false,canReview:false};
    const actions={author:null,addToInput:()=>true,openLink:()=>{},forge:'github',readText:()=>{},inputFailed:()=>{},focused:null,writes};
    const line=reviewThread({id:'t-line',path:'src/a.ts',viewerCanReply:true});
    const threads={lines:[{thread:line,place:{kind:'line',side:'R',startLine:3,endLine:3}}],file:[],outdated:[],unresolved:1,actions};
    const binary={...file,binary:true,hunks:[]};
    const records=await compare('DiffFile','DiffFile.tsx',diffProps({file:binary,threads},{Queue:await Queue()}),[
      ['reply',clickText('button','Reply…')],
      ['type',type('textarea','Half written')],
      ['mark',mark('textarea','reply')],
      ['oversized',update({file:{...file,oversized:true,hunks:[]}})],
      ['large',update({file,large:true})],
      ['no hunks',update({file:{...file,hunks:[]},large:false})],
    ]);
    const shown=step=>JSON.stringify(records.find(record=>record.step===step));
    for(const step of ['oversized','large']) expect(shown(step)).toMatch(/"Half written"[^}]*"reply"|"reply"[^}]*"Half written"/);
    // React's empty file puts the threads in another place of Content's children, so they start over there.
    expect(shown('no hunks')).not.toContain('Half written');
  });
  it('draws annotations whose source and key join alike, on the file, a line and an earlier change',async()=>{
    const annotation=(source,key,place,digest)=>({source,annotation:{key,place,version:1,...digest===undefined?{}:{digest}}});
    const at={side:'R',startLine:3,endLine:3};
    const annotations=[annotation('a-b','c','file'),annotation('a','b-c','file'),annotation('a-b','c',at),annotation('a','b-c',at),
      annotation('a-b','c',at,'d0'),annotation('a','b-c',at,'d0')];
    const records=await compare('DiffFile','DiffFile.tsx',diffProps({annotations,annotationLimit:10},{Queue:await Queue()}),[
      ['binary',update({file:{...file,binary:true,hunks:[]}})],
    ]);
    for(const record of records) expect(JSON.stringify(record.root).match(/a-b\/c|a\/b-c/g)?.length).toBeGreaterThanOrEqual(4);
  });
  it('chooses ranges, opens and closes editors, and keeps a saved comment on its row',async()=>{
    await compare('DiffFile','DiffFile.tsx',diffProps({split:false},{Queue:await Queue()}),[
      ['choose R3',click(line('R3'))],
      ['extend R4',async c=>{c.dispatch(()=>{c.query(line('R4')).dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,shiftKey:true}));});}],
      ['add',click('button[aria-label="Add comment"]')],
      ['type',type('section[data-forge-comment] textarea','Looks off')],
      ['quote',clickText('section[data-forge-comment] button','Add to input')],
      ['hover plus',fire('[data-review-add="L3"]',()=>pointer('pointerdown'))],
      ['drag',fire(line('L4'),()=>pointer('pointerover',{buttons:1}))],
      ['release',async({dispatch})=>{dispatch(()=>{window.dispatchEvent(pointer('pointerup'));});}],
      ['split',update({split:true})],
      ['cancel',clickText('section[data-forge-comment] button','Cancel')],
      // A native text range on one side: the gutter shows its lines pressed, and the browser paints the range itself.
      ['native',async({query,dispatch})=>{
        const start=query('[data-review-code][data-new-line="3"]'),end=query('[data-review-code][data-new-line="4"]');
        dispatch(()=>{start.dispatchEvent(pointer('pointerdown'));document.getSelection().setBaseAndExtent(start,0,end,end.childNodes.length);});
        dispatch(()=>{window.dispatchEvent(pointer('pointerup'));});
      }],
      ['collapsed',async({dispatch})=>{dispatch(()=>{document.getSelection().removeAllRanges();document.dispatchEvent(new Event('selectionchange'));});}],
    ]);
  });
});

describe('ReviewThread',()=>{
  const selection=(body,side='R')=>({source:change,comment:{path:'src/a.ts',side,startLine:3,endLine:4,body,hunk:'@@'}});
  /** ReviewThread props: the first file thread of a store holding a draft (or a reference) and the review actions. */
  async function threadProps(kind,extra={}) {
    const Original=await Queue();
    return (framework,log)=>{
      const key='thread-parity-'+framework+kind;
      if(kind==='pending') localStorage.setItem(key,JSON.stringify({comments:[selection('Draft text')],records:[],body:'',event:'comment',uncertain:null}));
      const records=new (framework==='react'?Original:PortQueue)(key);
      if(kind==='agent') records.recordAgent(selection('Quoted text'));
      const thread=records.fileComments('src/a.ts',change).threads[0];
      return {thread,locked:false,outdated:false,t,actions:{source:change,records,addToInput:s=>{log.push(['quote',s.comment.body]);return extra.accept ?? true;},
        onRemoved:removed=>log.push(['removed',removed.index]),...extra.actions},...extra.props};
    };
  }
  const menu=label=>async c=>{await click('button[aria-haspopup=menu]')(c);await clickText('[role=menuitem]',label)(c);};
  it('edits a draft, saving each change, and finishes',async()=>{
    await compare('ReviewThread','ReviewThread.tsx',await threadProps('pending'),[
      ['edit',menu('Edit')],['type',type('textarea','Changed')],['quote',clickText('button','Add to input')],['done',clickText('button','Done')],
    ]);
  });
  it('asks before deleting a draft, and cancels',async()=>{
    await compare('ReviewThread','ReviewThread.tsx',await threadProps('pending'),[
      ['delete',menu('Delete')],['cancel',clickText('[role=group] button','Cancel')],['delete again',menu('Delete')],['confirm',clickText('[role=group] button','Delete')],
    ]);
  });
  it('moves a draft into the pending review, reporting a refusal',async()=>{
    for(const result of [undefined,'Refused'])
      await compare('ReviewThread','ReviewThread.tsx',await threadProps('pending',{actions:{queue:async()=>result,reviewStarted:true}}),[
        ['queue',async c=>{await clickText('button','Add to review')(c);await new Promise(resolve=>setTimeout(resolve,0));}],
      ]);
  });
  it('deletes a moved draft from the records it was moved from, after the thread shown changed',async()=>{
    const Original=await Queue();
    const stores={};
    const props=(framework,log)=>{
      const Records=framework==='react'?Original:PortQueue;
      const open=name=>{
        const key='thread-move-'+framework+name;
        localStorage.setItem(key,JSON.stringify({comments:[selection(name+' draft')],records:[],body:'',event:'comment',uncertain:null}));
        return new Records(key);
      };
      const first=open('first'),second=open('second');
      let answer;
      stores[framework]={first,second,answer:value=>answer(value)};
      const actions=records=>({source:change,records,addToInput:()=>true,onRemoved:()=>{},reviewStarted:true,
        queue:selected=>{log.push(['queue',selected.comment.body]);return new Promise(resolve=>{answer=resolve;});}});
      stores[framework].next={thread:second.fileComments('src/a.ts',change).threads[0],actions:actions(second)};
      return {thread:first.fileComments('src/a.ts',change).threads[0],locked:false,outdated:false,t,actions:actions(first)};
    };
    const count=records=>records.getSnapshot().comments.length;
    await compare('ReviewThread','ReviewThread.tsx',props,[
      ['queue',clickText('button','Add to review')],
      ['other thread',async c=>{await c.update(stores[c.framework].next);}],
      ['answer',async c=>{c.dispatch(()=>stores[c.framework].answer(undefined));await new Promise(resolve=>setTimeout(resolve,0));
        const {first,second}=stores[c.framework];c.log.push(['drafts',count(first),count(second)]);}],
    ]);
    expect(count(stores.svelte.first)).toBe(0);
    expect(count(stores.svelte.second)).toBe(1);
  });
  it('removes a reference from the view, reports a refused quote, and shows an outdated draft without the queue',async()=>{
    await compare('ReviewThread','ReviewThread.tsx',await threadProps('agent',{accept:false}),[
      ['quote',clickText('button','Add to input')],['remove',menu('Remove')],
    ]);
    await compare('ReviewThread','ReviewThread.tsx',await threadProps('pending',{props:{outdated:true,locked:true},actions:{queue:async()=>undefined}}),[]);
  });
});
