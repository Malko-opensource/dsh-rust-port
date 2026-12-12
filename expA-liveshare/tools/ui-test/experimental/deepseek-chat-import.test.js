// Parity: original deepseek-chat-import ImportSessionsAction (React) vs the Svelte port in
// app/src/experimental/deepseek-chat-import. Replays import-sessions.client.spec.tsx interactions as DOM snapshots
// (Modal portals included; the workspace.picker factory is a probe on both sides) and mount.client.spec.ts outcomes.
import {afterEach,expect,it,vi} from 'vitest';
import {both,click,fixed,run} from './experimental-ui-kit.js';
import {childSlots} from './parity.js';
import {RESULT,chooseFile,recordImportMount,rowContent,sessions,workspaces} from './deepseek-chat-import-helpers.js';
import {ImportSessionsAction as OImportSessionsAction} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/deepseek-chat-import/src/client/ImportSessions.tsx';
import {mountImport as oMountImport,inject as oInject} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/deepseek-chat-import/src/client/mount.ts';
import {en} from '../../../app/src/ported/packages/experimental/deepseek-chat-import/src/client/locales.ts';
import ImportSessionsAction from '../../../app/src/experimental/deepseek-chat-import/ImportSessionsAction.svelte';
import {mountImport,inject} from '../../../app/src/experimental/deepseek-chat-import/register.js';

const upload=vi.hoisted(()=>{const upload={answer:{ok:false,transport:'unset'},calls:[]};
  upload.fake=()=>({uploadArchive:(...args)=>{upload.calls.push(args);return Promise.resolve(upload.answer);}});return upload;});
vi.mock('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/deepseek-chat-import/src/client/upload.ts',()=>upload.fake());
vi.mock('../../../app/src/client-modules/packages/experimental/deepseek-chat-import/src/client/upload.js',()=>upload.fake());

afterEach(()=>{document.body.replaceChildren();upload.calls.length=0;});
const t=(key,args={})=>{const text=en[key];return text===undefined?key:String(text).replace(/\{(\w+)\}/g,(m,n)=>n in args?String(args[n]):m);};

/** One bench per test; `importArchive(framework)` builds the per-framework fake. */
function bench({allowed=true,wide=true,current='s-current',importArchive=()=>async()=>({ok:true,result:RESULT})}={}) {
  const kit=childSlots('@deepseek-ai/dsh-deepseek-chat-import',{},['workspace.picker']);
  const pickers={},signals={},reports={};
  const props=(framework,log,React)=>{
    const archive=importArchive(framework);
    const render=kit.renderFactorySlot(framework,React);
    return {wide,t,useRemoteAccess:action=>(log.push(['access',action]),allowed),useSessions:fixed(sessions(current)),useWorkspaces:fixed(workspaces),
      children:rowContent(framework,React),
      importArchive:(file,workspaceId,onProgress,signal)=>{log.push(['import',file.name,file.size,workspaceId]);signals[framework]=signal;reports[framework]=onProgress;return archive(signal);},
      // anchorRef is compared separately (React fills it after commit): the probe shows the other inputs.
      renderFactorySlot:(name,input)=>{pickers[framework]=input;const {anchorRef:_ref,...data}=input;return render(name,data);}};
  };
  const pick=(label,act)=>[label,async({framework,dispatch})=>dispatch(()=>act(pickers[framework]))];
  const report=(label,progress)=>[label,async({framework,dispatch})=>dispatch(()=>reports[framework](progress))];
  return {props,pickers,signals,pick,report,options:{svelte:{context:kit.context}}};
}
const text=(value,selector='button')=>async({queryAll,dispatch})=>{
  const node=queryAll(selector).find(n=>n.textContent===value||n.getAttribute('aria-label')===value);
  if(!node)throw Error('no '+selector+' '+value);dispatch(()=>node.click());};
const trigger=['open',text('Import DeepSeek chats')];
const settle=['settle',async()=>{await new Promise(r=>setTimeout(r));}];
/**
 * After each step, log which control holds focus (aria-label or text); both frameworks must agree on it (see
 * unique() for the one outcome the submit interval tolerates). Each step also logs ['file disabled', label] when the
 * file button became disabled at any moment of the step (a fast failure can disable and re-enable it within one
 * step, so the snapshot alone does not show it). The observer's callback receives the records delivered while the
 * step awaits; takeRecords() adds the ones still queued.
 */
const describe=node=>node===null||node===document.body?null:(node.getAttribute('aria-label')??node.textContent);
const withFocus=steps=>steps.map(([label,step])=>[label,async context=>{
  const mutations=[];
  const observer=new MutationObserver(records=>{mutations.push(...records);});
  observer.observe(document,{subtree:true,attributes:true,attributeFilter:['disabled'],attributeOldValue:true});
  await step(context);
  // Let settled promises land (React applies them only inside act) before reading focus.
  const tick=()=>new Promise(r=>setTimeout(r));
  if(context.framework==='react') await context.dispatch(async()=>{await tick();}); else {await tick();context.dispatch(()=>{});}
  mutations.push(...observer.takeRecords());
  observer.disconnect();
  const disabled=mutations.some(m=>m.oldValue===null&&m.target.tagName==='BUTTON'
    &&FILE.includes(m.target.getAttribute('aria-label')??m.target.textContent));
  if(disabled) context.log.push(['file disabled',label]);
  context.log.push(['focus',label,describe(document.activeElement)]);}]);
const bothFocus=(props,steps=[],options)=>both(OImportSessionsAction,ImportSessionsAction,props,withFocus(steps),options);
/**
 * Both modal layers mark the control they focused automatically (data-dsh-automatic-focus, focusWithoutRing) and
 * clear the marker on blur, so markers are compared as they are, except on the file button in an unstable step.
 * Focus is compared in every step; in an unstable step the one tolerated difference is the observed one, the file
 * button losing focus to <body>: a focus entry naming the file button or nothing becomes FILE_OR_BODY there. Focus
 * on any other control still fails. More than one stripped marker in a step throws. Access checks are compared as the
 * distinct arguments in first-call order (React re-renders call the hook more often than Svelte reads it). After a
 * call, `unique.stripped` holds the per-step stripped marker counts, `unique.unstable` the unstable steps and
 * `unique.tolerated` the steps whose focus entry was folded.
 */
const FILE_OR_BODY='<file button or body>';
const FILE=[en['dialog.chooseFile'],en['dialog.changeFile']];
const textOf=node=>typeof node==='string'?node:node.children.map(textOf).join('');
const find=(node,test)=>{
  if(Array.isArray(node)) return node.some(n=>find(n,test));
  if(!node||typeof node!=='object') return false;
  if(node.tag) return test(node)||node.children.some(n=>find(n,test));
  return Object.values(node).some(v=>find(v,test));
};
const fileButton=(record,test=()=>true)=>find([record.root,record.portals],node=>node.tag==='button'
  &&FILE.includes(node.attributes['aria-label']??textOf(node))&&test(node));
/**
 * The unstable interval starts at a step that submits the import (its new log entries include the importArchive
 * call) or in which the file button was disabled (logged, or disabled in the snapshot): the focused file button is
 * disabled for the run, and under load React's side has then ended on <body>, also after a fast failure. It lasts
 * while that file button is on screen, because the fixture's own actions (programmatic .click(), change events) never
 * move focus, so a focus lost there stays lost until the button goes. Once the dialog shows the summary or closes,
 * focus and markers are compared exactly again.
 */
function unstableSteps(records) {
  const unstable=new Set();let open=false;
  records.forEach((record,index)=>{
    const added=record.log.slice(index===0?0:records[index-1].log.length);
    const start=added.some(e=>e[0]==='import'||(e[0]==='file disabled'&&e[1]===record.step))
      ||fileButton(record,node=>'disabled' in node.attributes);
    open=start||(open&&fileButton(record));
    if(open) unstable.add(record.step);
  });
  return unstable;
}
function unique(records) {
  const unstable=unstableSteps(records);
  const counts={},tolerated=new Set();
  const result=records.map(record=>{
    let stripped=0;
    const walk=node=>{
      if(Array.isArray(node)) return node.map(walk);
      if(!node||typeof node!=='object') return node;
      if(node.tag) {
        const attributes={...node.attributes};
        if('data-dsh-automatic-focus' in attributes&&unstable.has(record.step)&&node.tag==='button'
          &&FILE.includes(attributes['aria-label']??textOf(node))) {delete attributes['data-dsh-automatic-focus'];stripped++;}
        return {...node,attributes,children:node.children.map(walk)};
      }
      return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
    };
    const root=walk(record.root),portals=walk(record.portals);
    if(stripped>1) throw new Error('more than one automatic-focus marker in step '+record.step);
    counts[record.step]=stripped;
    const seen=new Set();
    const log=record.log.filter(e=>{
      if(e[0]!=='access')return true;const key=JSON.stringify(e);if(seen.has(key))return false;seen.add(key);return true;})
      .map(e=>{
        if(e[0]!=='focus'||!unstable.has(e[1])||!(e[2]===null||FILE.includes(e[2]))) return e;
        tolerated.add(e[1]);return ['focus',e[1],FILE_OR_BODY];});
    return {...record,root,portals,log};
  });
  unique.stripped=counts;
  unique.unstable=[...unstable];
  unique.tolerated=[...tolerated];
  return result;
}

it('the dialog focuses its file button on open, marked as automatic focus, on both sides',async()=>{
  const b=bench();
  const [e,a]=await bothFocus(b.props,[trigger],b.options);
  for(const side of [e,a]) {
    expect(side[1].log.at(-1)).toEqual(['focus','open',en['dialog.chooseFile']]);
    expect(document.activeElement).not.toBe(null);
    expect(JSON.stringify(side[1].portals).match(/data-dsh-automatic-focus/g)).toHaveLength(1);
  }
  const actual=unique(a);
  expect([unique.unstable,unique.stripped]).toEqual([[],{render:0,open:0}]);
  expect(actual).toEqual(unique(e));
  expect([unique.unstable,unique.stripped]).toEqual([[],{render:0,open:0}]);
});

it('unique(): in the submit interval only the file button losing focus to <body> is tolerated',()=>{
  const button=label=>({tag:'button',attributes:{type:'button'},children:[label]});
  const records=(after,later)=>{
    const log=[['focus','open',en['dialog.chooseFile']]];
    const entries=[{step:'open',root:[],portals:[button(en['dialog.chooseFile'])],log:[...log]}];
    log.push(['import','a.zip',1,'w1'],['focus','import',after]);
    entries.push({step:'import',root:[],portals:[button(en['dialog.changeFile'])],log:[...log]});
    log.push(['focus','choose again',later]);
    entries.push({step:'choose again',root:[],portals:[button(en['dialog.changeFile'])],log:[...log]});
    return entries;
  };
  const change=en['dialog.changeFile'];
  expect(unique(records(null,null))).toEqual(unique(records(change,change)));
  expect([unique.unstable,unique.tolerated]).toEqual([['import','choose again'],['import','choose again']]);
  expect(unique(records(en['dialog.cancel'],change))).not.toEqual(unique(records(null,change)));
  expect(unique(records(null,en['dialog.cancel']))).not.toEqual(unique(records(null,null)));
  expect(unique(records(null,null)).at(-1).log.at(-1)).toEqual(['focus','choose again',FILE_OR_BODY]);
});

for(const [allowed,wide] of [[false,true],[true,true],[true,false]]) it(`ImportSessionsAction allowed=${allowed} wide=${wide}: row content then trigger`,async()=>{
  const b=bench({allowed,wide});
  const [e,a]=await bothFocus(b.props,[],b.options);
  expect(unique(a)).toEqual(unique(e));
  expect(e[0].log[0]).toEqual(['access','deepseekChatImport/limits']);
});

it('ImportSessionsAction: uploads the chosen file into the chosen workspace with progress, then summarizes',async()=>{
  const pending={};
  const b=bench({wide:false,importArchive:framework=>()=>new Promise(resolve=>{pending[framework]=resolve;})});
  const [e,a]=await bothFocus(b.props,[trigger,['choose',chooseFile()],
    ['toggle picker',text('project-one','button[aria-haspopup]')],b.pick('pick w2',p=>p.onPick('w2')),
    ['import',text('Import')],b.report('37%',{phase:'uploading',fraction:0.375}),b.report('reading',{phase:'reading'}),
    b.report('1/3',{phase:'importing',done:1,total:3}),
    ['resolve',async({framework})=>{pending[framework]({ok:true,result:RESULT});await new Promise(r=>setTimeout(r));}],
    ['done',text('Done')]],b.options);
  const actual=unique(a);
  // Only the running steps are unstable; the settled summary ('resolve') and close ('done') steps, like the steps
  // before the import, strip nothing and keep their focus and markers compared. In the unstable steps the file
  // button's marker is stripped when present: it is there unless that run's jsdom blurred the disabled button (seen
  // on React's side under load), which is the instability itself.
  const unstable=['import','37%','reading','1/3'];
  const checkStripped=()=>{
    expect(unique.unstable).toEqual(unstable);
    for(const [step,count] of Object.entries(unique.stripped))
      if(unstable.includes(step)) expect(count).toBeLessThanOrEqual(1); else expect([step,count]).toEqual([step,0]);
    expect(Object.keys(unique.stripped)).toEqual(['render','open','choose','toggle picker','pick w2',...unstable,'resolve','done']);
  };
  checkStripped();
  expect(actual).toEqual(unique(e));
  checkStripped();
  expect(actual.at(-1).log.filter(x=>x[0]==='focus').map(x=>x[1])).toEqual(['open','choose','toggle picker','pick w2',...unstable,'resolve','done']);
  expect(actual.at(-1).log.filter(x=>x[0]==='focus'&&unstable.includes(x[1])).map(x=>x[2])).toEqual(unstable.map(()=>FILE_OR_BODY));
  expect(actual.at(-1).log.filter(x=>x[0]==='file disabled')).toEqual([['file disabled','import']]);
  expect(actual.at(-1).log.filter(x=>x[0]==='focus').slice(-2)).toEqual([['focus','resolve',null],['focus','done',null]]);
  expect(b.pickers.svelte.anchorRef.current).toBe(null);
});

it('ImportSessionsAction: anchorRef holds the workspace button on both sides',async()=>{
  const b=bench();
  const seen={};
  await bothFocus(b.props,[trigger,['ref',async({framework,query})=>{
    seen[framework]=b.pickers[framework].anchorRef.current===query('button[aria-haspopup="menu"]');}]],b.options);
  expect(seen).toEqual({react:true,svelte:true});
});

it('ImportSessionsAction: plural forms, empty summary lines, picker toggle and close',async()=>{
  for(const result of [{...RESULT,sessionIds:['s1'],omittedByLimit:2,skipped:[RESULT.skipped[0],RESULT.skipped[0]]},{...RESULT,omittedByLimit:0,skipped:[]}]) {
    const b=bench({importArchive:()=>async()=>({ok:true,result})});
    const [e,a]=await bothFocus(b.props,[trigger,
      ['toggle',text('project-one','button[aria-haspopup]')],['toggle back',text('project-one','button[aria-haspopup]')],
      ['toggle again',text('project-one','button[aria-haspopup]')],b.pick('picker close',p=>p.onClose()),
      ['choose',chooseFile()],['import',text('Import')],settle],b.options);
    expect(unique(a)).toEqual(unique(e));
  }
});

it('ImportSessionsAction: thrown errors, then cancel ignores a late rejection',async()=>{
  const b=bench({importArchive:()=>{let n=0;return()=>[()=>Promise.reject(new Error('limits unavailable')),()=>Promise.reject('offline'),()=>new Promise((_,r)=>setTimeout(()=>r(new Error('aborted')),5))][n++]();}});
  const [e,a]=await bothFocus(b.props,[trigger,['choose',chooseFile()],
    ['import 1',text('Import')],settle,['import 2',text('Import')],settle,['import 3',text('Import')],['cancel',text('Cancel')],
    ['late',async()=>{await new Promise(r=>setTimeout(r,10));}]],b.options);
  expect(unique(a)).toEqual(unique(e));
  expect(b.signals.react.aborted).toBe(true);
  expect(b.signals.svelte.aborted).toBe(true);
});

it('ImportSessionsAction: no workspace when the current Session belongs to none; empty file selection is ignored',async()=>{
  const b=bench({current:'loose'});
  const [e,a]=await bothFocus(b.props,[trigger,['empty selection',chooseFile([])],['choose',chooseFile()]],b.options);
  expect(unique(a)).toEqual(unique(e));
  expect(b.pickers.svelte.selectedId).toBeUndefined();
  let clicked=0;
  await run('svelte',ImportSessionsAction,b.props,[trigger,['spy',async({query})=>{query('input[type="file"]').click=()=>{clicked++;};}],
    ['choose file',text('Choose file…')]],b.options.svelte);
  expect(clicked).toBe(1);
});

const failures=[[{reason:'too-large',limit:512*1024*1024}],[{reason:'too-large'}],[{reason:'unreadable-archive'}],[{reason:'missing-manifest'}],
  [{reason:'missing-index'}],[{reason:'unsupported-version'}],[{reason:'no-conversations'}],[{reason:'workspace-not-found'}],
  [{reason:'busy'}],[{reason:'upload-failed'}],[{reason:'unknown'}]];
for(const [failure] of failures) it(`ImportSessionsAction: explains ${JSON.stringify(failure)} and clears it on a new choice`,async()=>{
  const b=bench({importArchive:()=>async()=>({ok:false,message:'gateway closed',...failure})});
  const [e,a]=await bothFocus(b.props,[trigger,['choose',chooseFile()],['import',text('Import')],settle,
    ['choose again',chooseFile()],['import again',text('Import')],settle,b.pick('pick',p=>p.onPick('w2'))],b.options);
  expect(unique(a)).toEqual(unique(e));
});

it('ImportSessionsAction: closing aborts and ignores late progress and outcome; unmount aborts',async()=>{
  const pending={};
  const b=bench({importArchive:framework=>()=>new Promise(resolve=>{pending[framework]=resolve;})});
  const [e,a]=await bothFocus(b.props,[trigger,['choose',chooseFile()],['import',text('Import')],
    ['cancel',text('Cancel')],b.report('late progress',{phase:'importing',done:1,total:2}),
    ['late outcome',async({framework})=>{pending[framework]({ok:true,result:RESULT});await new Promise(r=>setTimeout(r));}]],b.options);
  expect(unique(a)).toEqual(unique(e));
  expect([b.signals.react.aborted,b.signals.svelte.aborted]).toEqual([true,true]);
  const c=bench({importArchive:()=>()=>new Promise(()=>{})});
  await run('svelte',ImportSessionsAction,c.props,[trigger,['choose',chooseFile()],['import',text('Import')]],c.options.svelte);
  expect(c.signals.svelte.aborted).toBe(true);
});

// mount.client.spec.ts: same registrations, same reduced outcomes and refreshes.
const W1='w1';
const file=bytes=>new File([new Uint8Array(bytes)],'deepseek_data.zip');
async function outcomes(mount,options) {
  const r=await recordImportMount(ctx=>mount(ctx,{package:'@deepseek-ai/dsh-deepseek-chat-import',descriptors:[]}),options);
  const results=[];
  const go=async bytes=>{try{results.push(await r.face().importArchive(file(bytes),W1,()=>{},new AbortController().signal));}catch(error){results.push(['threw',String(error)]);}};
  upload.answer={ok:true,value:{...RESULT,workspaceId:'w1'}};await go(4);await go(9);
  upload.answer={ok:false,transport:'the upload connection failed'};await go(4);
  upload.answer={ok:false,error:{reason:'missing-manifest',message:'the archive has no manifest.json'}};await go(4);
  upload.answer={ok:false,error:{reason:'too-large',message:'entry limit'}};await go(4);
  upload.answer=Promise.reject(new Error('xhr unavailable'));upload.answer.catch(()=>{});await go(4);
  const events=await r.dispose();
  return {results,events,uploads:upload.calls.splice(0).map(([f,w])=>[f.size,w])};
}
for(const [label,options] of [['ok',undefined],['limits fail',{limits:{ok:false,error:new Error('transport lost')}}],
  ['refresh fails',{refresh:()=>Promise.reject(new Error('list offline'))}]])
  it(`register.js mountImport matches mount.ts: ${label}`,async()=>{
    expect(inject).toEqual(oInject);
    const expected=await outcomes(oMountImport,options);
    const actual=await outcomes(mountImport,options);
    expect(actual).toEqual(expected);
    expect(expected.events.find(e=>e[0]==='slots.register')).toEqual(['slots.register',{name:'sidebar.session.action',id:'deepseek-chat-import',locale:'deepseekChatImport'},'ImportSessionsAction']);
  });
