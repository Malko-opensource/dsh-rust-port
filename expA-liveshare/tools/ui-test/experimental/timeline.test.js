// Parity: original timeline client views (React) vs the Svelte port in app/src/experimental/timeline.
// Replays the original package's progress/card/dock client specs where they render without a live slot host.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both,click,fixed,keydown,observe,store} from './experimental-ui-kit.js';
import {t,task,toggleDetails,stubHoverApis,comparable} from './timeline-helpers.js';
const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/';
import {TimelineIcon as OTimelineIcon} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TimelineIcon.tsx';
import {DetailHeader as ODetailHeader} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/DetailHeader.tsx';
import {Markdown as OMarkdown} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/Markdown.tsx';
import {TaskHistory as OTaskHistory} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TaskHistory.tsx';
import {Progress as OProgress} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/Progress.tsx';
import {measureAll as oMeasureAll} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/tasks.ts';
import TimelineIcon from '../../../app/src/experimental/timeline/TimelineIcon.svelte';
import DetailHeader from '../../../app/src/experimental/timeline/DetailHeader.svelte';
import Markdown from '../../../app/src/experimental/timeline/Markdown.svelte';
import TaskHistory from '../../../app/src/experimental/timeline/TaskHistory.svelte';
import Progress from '../../../app/src/experimental/timeline/Progress.svelte';
import {measureAll} from '../../../app/src/experimental/timeline/tasks.js';

beforeEach(()=>{stubHoverApis(vi);});
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();vi.unstubAllGlobals();});

it('TimelineIcon default and sized',async()=>{
  for(const props of [{},{size:14,className:'x'}]) {
    const [expected,actual]=await both(OTimelineIcon,TimelineIcon,()=>props);
    expect(actual).toEqual(expected);
  }
});

it('DetailHeader renders the back control and calls back',async()=>{
  const props=(_f,log)=>({title:'Detail',back:()=>log.push('back'),t});
  const [expected,actual]=await both(ODetailHeader,DetailHeader,props,[['back',click('[data-detail-back]')]]);
  expect(actual).toEqual(expected);
  expect(actual[1].log).toEqual(['back']);
});

it('Markdown renders compact text',async()=>{
  const props=()=>({text:'Hello **bold** and `code`\n\n- a\n- b',t});
  const [expected,actual]=await both(OMarkdown,Markdown,props);
  expect(comparable(actual)).toEqual(comparable(expected));
});

const revisions=[
  {at:Date.UTC(2026,0,2,3,4),status:'active',title:'Task a',previousProgress:null,progress:0.25,weight:1.234,description:'desc',note:'',details:''},
  {at:Date.UTC(2026,0,2,4,4),status:'blocked',title:'Old title',previousProgress:0.25,progress:0.5,weight:2,description:'',note:'a note',details:'more'},
  {at:Date.UTC(2026,0,2,5,4),status:'done',title:'Task a',previousProgress:0.5,progress:0.50001,weight:2,description:'',note:'',details:''},
];
for(const history of [[],revisions]) it(`TaskHistory folds ${history.length} revisions until opened`,async()=>{
  const props=()=>({task:task('a',{history}),decimals:2,locale:'en',t});
  const [expected,actual]=await both(OTaskHistory,TaskHistory,props,[
    ['open',toggleDetails('details',true)],['close',toggleDetails('details',false)]]);
  expect(comparable(actual)).toEqual(comparable(expected));
  expect(expected[1].root[0].children.length).toBe(2);
});

const tasksFor=()=>[task('a',{status:'done',done:[1,1]}),task('b',{status:'active',done:[1,4]}),
  task('c',{status:'blocked'}),task('d',{status:'pending',timeShare:2}),
  ...Array.from({length:7},(_,i)=>task('e'+i,{parent:'d',status:'active',title:`Child  ${i}\n line`}))];

it('measureAll matches the original including parts',()=>{
  expect(measureAll(tasksFor(),true)).toEqual(oMeasureAll(tasksFor(),true));
  expect(measureAll(tasksFor(),false)).toEqual(oMeasureAll(tasksFor(),false));
});

it('Progress single bar: precision, ignored arrow keys',async()=>{
  for(const props of [{value:1/3,decimals:3,status:'active',label:'Review progress'},{value:0.99999,status:'pending',label:'P'},{value:1,status:'done',label:'P',decimals:0}]) {
    const [expected,actual]=await both(OProgress,Progress,()=>({...props,t}),[
      ['right',keydown('[role=progressbar]','ArrowRight')]]);
    expect(actual).toEqual(expected);
  }
});

it('Progress segmented: focus, arrows, escape and the delayed title expansion',async()=>{
  vi.useFakeTimers();
  const parts=measureAll(tasksFor(),true).get(null).parts;
  const tip=({query})=>query('[role=progressbar]');
  const steps=[
    ['focus',async({query,dispatch})=>dispatch(()=>query('[role=progressbar]').focus())],
    ['right',keydown('[role=progressbar]','ArrowRight')],
    ['left',keydown('[role=progressbar]','ArrowLeft')],
    ['wait',async({dispatch})=>dispatch(()=>vi.advanceTimersByTime(600))],
    ['escape',keydown('[role=progressbar]','Escape')],
    ['hover',async({query,dispatch})=>dispatch(()=>query('[data-part=pending]').dispatchEvent(new MouseEvent('mouseover',{bubbles:true})))],
    ['leave',async({query,dispatch})=>dispatch(()=>query('[role=progressbar]').dispatchEvent(new MouseEvent('mouseout',{bubbles:true})))],
  ];
  const [expected,actual]=await both(OProgress,Progress,()=>({value:0.4,status:'active',label:'P',parts,t}),steps);
  expect(comparable(actual)).toEqual(comparable(expected));
});

import {TaskCard as OTaskCard} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TaskCard.tsx';
import {TaskDock as OTaskDock} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TaskDock.tsx';
import TaskCard from '../../../app/src/experimental/timeline/TaskCard.svelte';
import TaskDock from '../../../app/src/experimental/timeline/TaskDock.svelte';
import {useDisclosure as sUseDisclosure} from './timeline-disclosure.svelte.js';
import {zh} from '../../../app/src/client-modules/packages/experimental/timeline/src/client/locales.js';
import {translator} from './experimental-ui-kit.js';

const receipt={version:1,tree:'plan',title:'Saved work',branch:'Save and recover',at:Date.parse('2026-10-31T00:04:00+08:00'),
  previousAt:Date.parse('2026-10-30T23:58:00+08:00'),before:0.435,after:0.61,total:2,tasks:[
    {id:'save',title:'Save changes',note:'Changes survive reopening.',status:'done',before:0.8,after:1},
    {id:'recover',title:'Recover changes',note:'Waiting for an older backup sample.',status:'blocked',before:0,after:0}]};
const cardProps=(patch={},tr=t)=>(framework,log,React)=>({phase:'result',
  block:{isError:false,meta:{timeline:receipt},content:[{type:'text',text:'{"tree":"plan"}'}]},
  openTask:(...args)=>log.push(['open',...args]),
  useDisclosure:framework==='react'?()=>{const [expanded,set]=React.useState(false);return {expanded,toggle:()=>set(v=>!v)};}:sUseDisclosure,
  useLocale:fixed({active:'en'}),useSettings:fixed({value:{progressDecimals:2}}),t:tr,...patch});
/** Click a control that must exist and be enabled; a missing or disabled control fails the step. */
const press=(selector,index=0)=>async({queryAll,dispatch})=>{
  const control=queryAll(selector)[index];
  if(control===undefined) throw new Error(`missing control ${selector}[${index}]`);
  if(control.disabled) throw new Error(`disabled control ${selector}[${index}]`);
  dispatch(()=>control.click());
};
/** A control that must not be offered. */
const absent=selector=>async({query})=>{if(query(selector)) throw new Error(`unexpected control ${selector}`);};
const expandCard=press('[aria-expanded]');
const receiptSteps=[['expand',expandCard],['open task',press('.timeline-card-task')],['open tree',press('.timeline-card-open')],['collapse',expandCard]];
const receiptLog=[['open','plan','save'],['open','plan']];
const block=(meta,content=[])=>({block:{isError:false,content,meta:{timeline:meta}}});
// [name, props patch, translator, steps, expected callback log after the last step]
const cardCases=[
  ['receipt',{},t,receiptSteps,receiptLog],
  ['zh receipt',{},translator(zh),receiptSteps,receiptLog],
  ['whole-hour gap, active, loading settings',{...block({...receipt,previousAt:receipt.at-7200000,
    tasks:receipt.tasks.map(item=>({...item,status:'active',note:''}))}),useSettings:fixed({status:'loading',value:undefined})},t,receiptSteps,receiptLog],
  ['bounded batch',block({...receipt,total:20}),t,[...receiptSteps.slice(0,3),['more',press('.timeline-card-more')],receiptSteps[3]],[...receiptLog,['open','plan']]],
  ['small change',block({...receipt,before:0.00001,after:0.00004}),t,receiptSteps,receiptLog],
  ['no previous',block({...receipt,previousAt:null}),t,receiptSteps,receiptLog],
  ['backward clock',block({...receipt,previousAt:receipt.at+1}),t,receiptSteps,receiptLog],
  ['unsupported version with inspect',{...block({...receipt,version:99},[{type:'text',text:'raw'}]),inspect:true},t,
    [['expand',expandCard],['inspect',press('.timeline-card-inspect')],['collapse',expandCard]],['inspect']],
  ['out of range',block({...receipt,after:7},[{type:'text',text:'raw'}]),t,[['expand',expandCard],['collapse',expandCard]],[]],
  ['no meta',{block:{isError:false,content:[{type:'text',text:'raw'},{type:'image'}],meta:undefined}},t,[['expand',expandCard]],[]],
  ['rejected',{block:{isError:true,content:[{type:'text',text:'bad'}],meta:{timeline:receipt}}},t,[['expand',expandCard]],[]],
  ['start',{phase:'start',block:{}},t,[['not expandable',absent('[aria-expanded]')]],[]],
  ['preparing',{phase:'preparing',block:{}},t,[['not expandable',absent('[aria-expanded]')]],[]],
];
for(const [name,patch,tr,steps,log] of cardCases) it(`TaskCard ${name}`,async()=>{
  const props=(framework,record,React)=>{
    const base=cardProps(patch,tr)(framework,record,React);
    return patch.inspect?{...base,inspect:()=>record.push('inspect')}:base;
  };
  const [expected,actual]=await both(OTaskCard,TaskCard,props,steps);
  expect(comparable(actual)).toEqual(comparable(expected));
  expect(expected.at(-1).log).toEqual(log);
});

const dockTree=(id,title,tasks)=>({id,title,description:'',createdAt:1,tasks});
const dockTasks=[task('code',{title:'Review code',status:'done',done:[1,1],timeShare:1}),task('checks',{title:'Check the release',status:'active',done:[1,2],timeShare:3})];
const dockView={annotations:[],trees:[dockTree('older','Earlier plan',dockTasks),dockTree('release','Prepare the release',dockTasks)],activeTreeId:'release',reports:[],error:null};
const viewState=patch=>({tree:null,collapsed:{},drafts:{},zoom:null,level:null,scrollMs:0,scrollLeft:0,anchor:null,historyReport:undefined,
  tab:'tasks',historyOpen:false,details:{tasks:[],timeline:[]},...patch});
const dockProps=({view=dockView,state=viewState({}),settings={progressDecimals:2,segmentedProgress:true},session={blank:true,running:false,awaitingFirstTurn:false,pendingSubmissions:[]},remove='ok'}={})=>(framework,log,React)=>({
  sessionId:'s',useProjection:()=>view,...(()=>{const viewStore=store(state);return {useStore:observe(viewStore,framework,React),
    actions:{update:p=>{log.push(['update',p]);viewStore.set(v=>({...v,...p}));},forgetTree:id=>log.push(['forget',id])}};})(),
  useSettings:fixed({value:settings}),useSession:fixed(session),toggleSidebar:v=>log.push(['toggle',v]),
  removeTree:id=>{log.push(['remove',id]);return remove==='ok'?Promise.resolve({removed:true}):Promise.reject(new Error('x'));},t});
const settleAll=async({dispatch,framework})=>{for(let i=0;i<4;i++){if(framework==='react') await dispatch(async()=>{await new Promise(r=>setTimeout(r));});else{await new Promise(r=>setTimeout(r));dispatch(()=>{});}}};
const dockSession={blank:true,running:false,awaitingFirstTurn:false,pendingSubmissions:[]};
const toggleTaskUpdate=['update',{tree:'release',tab:'tasks',details:{tasks:[],timeline:[]}}];
// [name, options, steps, expected callback log after the last step]
for(const [name,options,steps,log] of [
  ['current tree draft',{},[['toggle bar',press('.timeline-dock-bar')],['toggle button',press('.timeline-dock-toggle')],['remove',press('.timeline-dock-remove')],['settled',settleAll]],
    [toggleTaskUpdate,['toggle',true],toggleTaskUpdate,['toggle',true],['remove','release'],['forget','release']]],
  ['other tree in details',{state:viewState({tree:'older',tab:'timeline',details:{tasks:[{target:{kind:'task',tree:'older',task:'code'},scrollTop:20}],timeline:[]}})},
    [['toggle bar',press('.timeline-dock-bar')],['toggle button',press('.timeline-dock-toggle')]],
    [['update',{tree:'release',tab:'tasks',details:{tasks:[],timeline:[]}}],['toggle',false],toggleTaskUpdate,['toggle',true]]],
  ['single bar, 0 decimals, running',{settings:{progressDecimals:0,segmentedProgress:false},session:{...dockSession,blank:false,running:true}},
    [['toggle button',press('.timeline-dock-toggle')],['no remove',absent('.timeline-dock-remove')]],
    [toggleTaskUpdate,['toggle',true]]],
  ['no view',{view:null},[['empty',absent('.timeline-dock')]],[]],
  ['remove fails',{remove:'fail'},[['remove',press('.timeline-dock-remove')],['settled',settleAll]],[['remove','release']]],
]) it(`TaskDock ${name}`,async()=>{
  const [expected,actual]=await both(OTaskDock,TaskDock,dockProps(options),steps);
  expect(comparable(actual)).toEqual(comparable(expected));
  expect(expected.at(-1).log).toEqual(log);
});

import {TaskActions as OTaskActions} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TaskActions.tsx';
import TaskActions from '../../../app/src/experimental/timeline/TaskActions.svelte';

const NOW=Date.UTC(2026,5,1,12);
const actionTree=(tasks)=>({id:'plan',title:'Plan',description:'',createdAt:1,tasks});
const leafTasks=()=>[task('root',{status:'active',updatedAt:5,priority:'P1'}),task('leaf',{parent:'root',status:'active',updatedAt:6,priority:null}),
  task('done',{status:'done',updatedAt:7})];
const note=(target,control,createdAt=NOW-1000)=>({id:'n'+createdAt,target,createdAt,text:'',control});
const actionCases=[
  ['plan idle',{}],
  ['plan waiting',{annotations:[note({kind:'tree',tree:'plan'},{action:'pause',outcome:null,delivery:'unknown'})]}],
  ['plan retry after wait',{annotations:[note({kind:'tree',tree:'plan'},{action:'resume',outcome:null,delivery:'sent'},NOW-10*60000)]}],
  ['plan answered',{annotations:[note({kind:'tree',tree:'plan'},{action:'pause',outcome:{status:'answered',at:NOW},delivery:'sent'})]}],
  ['plan done',{status:'done'}],
  ['leaf inherited priority',{task:'leaf'}],
  ['leaf own priority, note open',{task:'root',annotationOpen:true}],
  ['leaf paused, overlapping parent request',{task:'leaf',status:'paused',annotations:[note({kind:'task',tree:'plan',task:'root'},{action:'pause',outcome:null,delivery:'sent'})]}],
  ['leaf retired',{task:'leaf',status:'retired'}],
];
const actionProps=({task:id,status='active',annotations=[],annotationOpen,fail=false}={})=>(framework,log)=>{
  const tasks=leafTasks();const tree=actionTree(tasks);
  return {tree,task:tasks.find(item=>item.id===id),status,playback:{annotations,trees:[tree],now:NOW},
    request:value=>{log.push(['request',value.action,value.task?.id]);return fail?Promise.reject(new Error('x')):Promise.resolve();},
    setPriority:value=>{log.push(['priority',value]);return fail?Promise.reject(new Error('x')):Promise.resolve();},
    annotate:()=>log.push('annotate'),annotationOpen,t};
};
for(const [name,options] of actionCases) for(const fail of [false,true]) it(`TaskActions ${name}${fail?' (failing request)':''}`,async()=>{
  const [expected,actual]=await both(OTaskActions,TaskActions,actionProps({...options,fail}),[
    ['play',async({query,dispatch})=>{const b=query('[data-action]');if(b&&!b.disabled) dispatch(()=>b.click());}],
    ['settled',settleAll],
    ['annotate',async({query,dispatch})=>{const b=query('[aria-pressed]');if(b&&!b.disabled) dispatch(()=>b.click());}],
    ['menu',async({query,dispatch})=>{const b=query('.timeline-priority-trigger');if(b&&!b.disabled) dispatch(()=>b.click());}],
    ['pick P0',async({queryAll,dispatch})=>{const b=queryAll('[role=menuitem]')[0];if(b) dispatch(()=>b.click());}],
    ['settled',settleAll],
  ]);
  expect(comparable(actual)).toEqual(comparable(expected));
});

import {Annotations as OAnnotations,DiscussionHistory as ODiscussionHistory,AnnotationEditor as OAnnotationEditor} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/Annotations.tsx';
import Annotations from '../../../app/src/experimental/timeline/Annotations.svelte';
import DiscussionHistory from '../../../app/src/experimental/timeline/DiscussionHistory.svelte';
import AnnotationEditor from '../../../app/src/experimental/timeline/AnnotationEditor.svelte';
import {typeInto} from './experimental-ui-kit.js';

const annotationsFixture=[
  {id:'n1',target:{kind:'tree',tree:'plan'},createdAt:NOW-5000,text:'Please **check**',reply:null},
  {id:'n2',target:{kind:'task',tree:'plan',task:'leaf'},createdAt:NOW-4000,text:'Pause it',reply:{createdAt:NOW-3000,text:'Done.'},control:{action:'pause',outcome:{status:'applied',at:NOW},delivery:'sent'}},
  {id:'n3',target:{kind:'task',tree:'plan',task:'gone'},createdAt:NOW-4000,text:'Resume',reply:null,control:{action:'resume',outcome:null,delivery:'unknown'}},
  {id:'n4',target:{kind:'report',report:'r1'},createdAt:NOW-2000,text:'About report',reply:{createdAt:NOW-1000,text:'ok'}},
  {id:'n5',target:{kind:'report',report:'missing'},createdAt:NOW-2000,text:'Lost',reply:null,control:{action:'pause',outcome:null,delivery:'sent'}},
  {id:'n6',target:{kind:'tree',tree:'other'},createdAt:NOW-6000,text:'x',reply:null},
];
it('Annotations empty and full lists',async()=>{
  for(const annotations of [[],annotationsFixture]) {
    const [expected,actual]=await both(OAnnotations,Annotations,()=>({annotations,locale:'en',t}));
    expect(comparable(actual)).toEqual(comparable(expected));
  }
});
it('DiscussionHistory folds the newest-first session history with target titles',async()=>{
  const view={annotations:annotationsFixture,trees:[actionTree(leafTasks())],
    reports:[{id:'r1',level:1,start:NOW-3600000,end:NOW,policy:JSON.stringify([900000,4])}],activeTreeId:'plan',error:null};
  for(const v of [view,{...view,annotations:[]}]) {
    const [expected,actual]=await both(ODiscussionHistory,DiscussionHistory,(_f,log)=>({view:v,locale:'en',open:false,onToggle:o=>log.push(['toggle',o]),t}),[
      ['toggle',toggleDetails('details',true)],['open prop',async({update})=>update({open:true})],
      ['close',toggleDetails('details',false)]]);
    expect(comparable(actual)).toEqual(comparable(expected));
  }
});
for(const outcome of ['notified','silent','fails']) it(`AnnotationEditor save ${outcome}`,async()=>{
  let queue;
  const props=(framework,log)=>{
    queue=[];let draft={open:true,text:'',id:null,busy:false,messageKey:null};
    return {target:{kind:'tree',tree:'plan'},draft,t,
      update:patch=>{log.push(['update',Object.keys(patch).sort()]);draft={...draft,...patch};queue.push(draft);},
      save:request=>{log.push(['save',request.target.kind,request.text,/^note-[0-9a-f]{16}$/.test(request.id)]);
        return outcome==='fails'?Promise.reject(new Error('x')):Promise.resolve({notified:outcome==='notified'});}};
  };
  const flush=async({update})=>{const last=queue.at(-1);queue=[];if(last) update({draft:last});};
  const [expected,actual]=await both(OAnnotationEditor,AnnotationEditor,props,[
    ['focus',async({framework,log})=>{log.push(['focused',document.activeElement?.tagName]);}],
    ['type',typeInto('textarea','  A note  ')],['flush',flush],
    ['submit',async({query,dispatch})=>dispatch(()=>query('form').requestSubmit())],['flush',flush],
    ['settled',settleAll],['flush',flush],
    ['submit again',async({query,dispatch})=>{const f=query('form');if(f) dispatch(()=>f.requestSubmit());}],['flush',flush],
  ]);
  expect(comparable(actual)).toEqual(comparable(expected));
});

import {Details as ODetails} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/Details.tsx';
import Details from '../../../app/src/experimental/timeline/Details.svelte';

const reportsFixture=[
  {id:'r1',level:1,start:NOW-3600000,end:NOW,policy:JSON.stringify([900000,4]),toolCount:12,workMs:1800000,
    summary:{progress:['Shipped A','Reviewed B'],uncertainties:[],userActions:['Confirm C']},children:['r0','gone']},
  {id:'r0',level:0,start:NOW-3600000,end:NOW-2700000,policy:'bad',toolCount:3,summary:{progress:['Part one'],uncertainties:['Maybe'],userActions:[]},children:[]},
];
const detailView=()=>{const tasks=[...leafTasks(),task('kid',{parent:'leaf',status:'pending',updatedAt:3,timeShare:1.234,history:revisions})];
  tasks[1]={...tasks[1],description:'Leaf **desc**',note:'note',details:'more details',history:revisions};
  return {annotations:annotationsFixture,trees:[actionTree(tasks)],reports:reportsFixture,activeTreeId:'plan',error:null};};
const detailCases=[
  ['report r1',{kind:'report',report:'r1'}],['report r0',{kind:'report',report:'r0'}],['missing report',{kind:'report',report:'nope'}],
  ['group task',{kind:'task',tree:'plan',task:'leaf'}],['leaf task',{kind:'task',tree:'plan',task:'kid'}],['missing task',{kind:'task',tree:'plan',task:'nope'}],
];
for(const [name,target] of detailCases) it(`Details ${name}`,async()=>{
  const props=(_f,log)=>({view:detailView(),locale:'en',target,decimals:2,back:()=>log.push('back'),open:v=>log.push(['open',v]),
    requestTask:r=>{log.push(['request',r.action]);return Promise.resolve();},playback:{annotations:[],trees:detailView().trees,now:NOW},
    setPriority:r=>{log.push(['priority',r]);return Promise.resolve();},annotate:r=>{log.push(['annotate',r.text]);return Promise.resolve({notified:true});},t});
  const [expected,actual]=await both(ODetails,Details,props,[
    ['back',click('[data-detail-back]')],
    ['children',toggleDetails('.timeline-report-children',true)],
    ['child',async({query,dispatch})=>{const b=query('[data-report-id=r0]');if(b) dispatch(()=>b.click());}],
    ['note',async({query,dispatch})=>{const b=query('[aria-pressed]');if(b) dispatch(()=>b.click());}],
    ['type',async(ctx)=>{if(ctx.query('textarea')) await typeInto('textarea','Hi')(ctx);}],
    ['submit',async({query,dispatch})=>{const f=query('form');if(f) dispatch(()=>f.requestSubmit());}],
    ['settled',settleAll],
    ['history',toggleDetails('.timeline-task-history',true)],
  ]);
  expect(comparable(actual)).toEqual(comparable(expected));
});

it('register.js wires the ported surfaces under the original names, keys, ids, orders and effect labels',async()=>{
  const reg=await import('../../../app/src/experimental/timeline/register.js');
  expect(reg.name).toBe('@deepseek-ai/dsh-timeline');
  expect(reg.inject).toEqual(['slots','locale','sidebarRightTabs','sidebarRight','configForms','connection','sessions']);
  const effects=[],slots=[],tabs=[],calls=[];
  const sub=()=>()=>{};
  const connection={state:{getSnapshot:()=>'connected',subscribe:sub},rpc:{call:(...a)=>{calls.push(a.slice(0,3));return Promise.resolve({ok:true});}}};
  const ctx={
    effect:(fn,label)=>{effects.push(label);fn();},
    locale:{register:()=>()=>{},bind:()=>k=>k,getSnapshot:()=>({active:'zh-CN'}),subscribe:sub},
    get:name=>({connection,sessions:{using:()=>Promise.resolve(),binding:()=>undefined}})[name],
    sidebarRight:{mounted:{getSnapshot:()=>undefined,subscribe:sub}},
    sidebarRightTabs:{register:value=>{tabs.push(value);return()=>{};}},
    inject:(deps,fn)=>fn({on:()=>{}}),
    configForms:{get:()=>({getSnapshot:()=>({status:'loading'}),subscribe:sub})},
    slots:{inject:(name,fn)=>fn(),register:(options,component)=>{slots.push([options.name,options.key??options.id,options.order,options.locale,component.name]);return()=>{};}},
  };
  reg.apply(ctx);
  expect(effects).toEqual(['timeline: labels','timeline: browser language','timeline: task requests','timeline: sidebar page','timeline: minute clock','timeline: first task tree']);
  expect(slots.map(s=>s.slice(0,4))).toEqual([['tool.call.toolview','timeline_tasks',undefined,'timeline'],['plugins.bundle.config','@deepseek-ai/dsh-timeline',undefined,'timeline'],
    ['sidebar.right.pane.tab','@deepseek-ai/dsh-timeline',undefined,'timeline'],['conversation.input.dock','timeline',20,'timeline']]);
  expect(tabs[0]).toMatchObject({id:'@deepseek-ai/dsh-timeline',kind:'timeline',priority:'extension'});
  expect(calls).toEqual([['/timeline','locale','zh-CN']]);
});

import {Settings as OSettings} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/Settings.tsx';
import Settings from '../../../app/src/experimental/timeline/Settings.svelte';

const config={language:'ui',progressDecimals:2,segmentedProgress:true,allowTodo:false,autoOpenSidebar:true,reminderIterations:3,
  reportsEnabled:true,taskPrompt:'Task guidance',summaryPrompt:'Summary guidance',intervalMs:900000,rollupFactors:[4,4],levelPrompts:['Level one']};
const settingsProps=({source={status:'ready',value:config,writable:true,revision:7},result=true}={})=>(framework,log,React)=>{
  const state=store({draft:null,revision:undefined,level:-1,units:[],saving:false,messageKey:null});
  return {useSettings:fixed(source),useLocale:fixed({active:'en'}),useStore:observe(state,framework,React),
    actions:{update:patch=>{log.push(['update',Object.keys(patch).sort()]);state.set(v=>({...v,...patch}));}},
    save:(value,revision)=>{log.push(['save',value.periods,value.levelPrompts,value.language,value.reminderIterations,revision]);
      return result==='throw'?Promise.reject(new Error('x')):Promise.resolve(result);},t};
};
const select=(selector,value)=>async({query,dispatch})=>{dispatch(()=>{const node=query(selector);node.value=value;node.dispatchEvent(new Event('change',{bubbles:true}));});};
const settingsSteps=[
  ['language',select('select[id$=-language]','ja')],
  ['decimals',select('select[id$=-decimals]','0')],
  ['segmented',click('[role=switch]')],
  ['reminder bad',typeInto('input[id$=-reminder]','0')],
  ['reminder ok',typeInto('input[id$=-reminder]','5')],
  ['level 2',async({queryAll,dispatch})=>dispatch(()=>queryAll('.timeline-level-choice')[1].click())],
  ['unit hour',async({queryAll,dispatch})=>{const s=queryAll('.timeline-period-input select')[1];dispatch(()=>{s.value='hour';s.dispatchEvent(new Event('change',{bubbles:true}));});}],
  ['period',async(ctx)=>{const i=ctx.queryAll('.timeline-period-input input')[1];i.id='p1';await typeInto('#p1','2')(ctx);}],
  ['prompt',typeInto('.timeline-prompt-editor textarea','Level two prompt')],
  ['add level',click('.timeline-add-level')],
  ['remove first',async({queryAll,dispatch})=>dispatch(()=>queryAll('.timeline-delete')[0].click())],
  ['global',click('.timeline-global-choice')],
  ['reset summary',async({queryAll,dispatch})=>dispatch(()=>queryAll('.timeline-prompt-editor button')[0].click())],
  ['task prompt',typeInto('.timeline-task-prompt textarea','')],
  ['task reset',async({queryAll,dispatch})=>dispatch(()=>queryAll('.timeline-task-prompt button')[0].click())],
  ['save',click('.timeline-primary')],
  ['settled',settleAll],
  ['edit again',typeInto('input[id$=-reminder]','9')],
  ['discard',async({queryAll,dispatch})=>dispatch(()=>queryAll('.timeline-save-actions button')[0].click())],
];
for(const [name,options] of [['saves',{}],['rejected save',{result:false}],['save throws',{result:'throw'}],
  ['read only',{source:{status:'ready',value:config,writable:false,revision:1}}],['loading',{source:{status:'loading',value:undefined,writable:false}}],
  ['unavailable',{source:{status:'error',value:undefined,writable:false}}]])
  it(`Settings ${name}`,async()=>{
    const steps=options.source?.value===undefined && options.source?[]:settingsSteps;
    const [expected,actual]=await both(OSettings,Settings,settingsProps(options),steps);
    expect(comparable(actual)).toEqual(comparable(expected));
  });

it('register.js settings save maps periods to interval and rollup factors like the original',async()=>{
  const {settingsSave}=await import('../../../app/src/experimental/timeline/register.js');
  const calls=[];const save=settingsSave({mutate:(ops,revision)=>{calls.push([ops,revision]);return Promise.resolve(true);}});
  expect(await save({periods:[],levelPrompts:[]},1)).toBe(false);
  await save({periods:[900000,3600000,14400000],reportsEnabled:true,language:'ui',progressDecimals:2,segmentedProgress:true,allowTodo:false,
    autoOpenSidebar:true,reminderIterations:3,taskPrompt:'a',summaryPrompt:'b',levelPrompts:['x','','']},4);
  expect(calls[0][1]).toBe(4);
  expect(Object.fromEntries(calls[0][0].map(op=>[op.path[0],op.value]))).toMatchObject({intervalMs:900000,rollupFactors:[4,4],language:'ui'});
  expect(calls[0][0].map(op=>op.path[0])).toEqual(['reportsEnabled','intervalMs','rollupFactors','language','progressDecimals','segmentedProgress','allowTodo','autoOpenSidebar','reminderIterations','taskPrompt','summaryPrompt','levelPrompts']);
});

import {TreeTransfer as OTreeTransfer} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TreeTransfer.tsx';
import TreeTransfer from '../../../app/src/experimental/timeline/TreeTransfer.svelte';
import {readFileSync} from 'node:fs';
const checkpointText=readFileSync(ORIGINAL_ROOT+'/packages/experimental/timeline/tests/checkpoint.timeline.json','utf8');

const chooseFile=(name,content,size)=>async({query,dispatch,framework})=>{
  const file=new File([content],name,{type:'application/json'});
  if(size!==undefined) Object.defineProperty(file,'size',{value:size});
  Object.defineProperty(file,'text',{value:()=>Promise.resolve(content)});
  const input=query('input[type=file]');
  Object.defineProperty(input,'files',{configurable:true,value:[file]});
  dispatch(()=>input.dispatchEvent(new Event('change',{bubbles:true})));
};
const transferProps=({mode,running=false,fail=false})=>(_f,log)=>({mode,sessionId:'s',tree:actionTree(leafTasks()),view:{annotations:[],trees:[],reports:[],activeTreeId:null,error:null},
  running,decimals:2,close:()=>log.push('close'),imported:(tree,warning)=>log.push(['imported',tree,warning]),removed:w=>log.push(['removed',w]),
  importTree:r=>{log.push(['import',r.copy,r.continue,typeof r.id,r.content.length]);return fail?Promise.reject(new Error('import refused')):Promise.resolve({tree:'new',notified:false});},
  removeTree:id=>{log.push(['remove',id]);return fail?Promise.reject(new Error('gone')):Promise.resolve({removed:true,notified:false,draft:false});},t});
const footerButton=index=>async({queryAll,dispatch})=>{const b=queryAll('[role=dialog] [class*=footer] button');const x=b[index]??b.at(-1);if(x&&!x.disabled) dispatch(()=>x.click());};
for(const [name,options,steps] of [
  ['import preview, continue, submit',{mode:'import'},[['choose',chooseFile('plan.timeline.json',checkpointText)],['settled',settleAll],
    ['continue',async({queryAll,dispatch})=>dispatch(()=>queryAll('input[type=checkbox]')[0].click())],
    ['copy',async({queryAll,dispatch})=>dispatch(()=>queryAll('input[type=checkbox]')[1].click())],['submit',footerButton(-1)],['settled',settleAll]]],
  ['import bad then large file',{mode:'import'},[['bad',chooseFile('bad.json','{"x":1}')],['settled',settleAll],
    ['large',chooseFile('big.json','{}',3*1024*1024)],['settled',settleAll]]],
  ['import refused',{mode:'import',fail:true},[['choose',chooseFile('plan.timeline.json',checkpointText)],['settled',settleAll],['submit',footerButton(-1)],['settled',settleAll]]],
  ['import while running',{mode:'import',running:true},[]],
  ['remove: export fails in jsdom, then delete',{mode:'remove'},[['export',footerButton(0)],['delete',footerButton(-1)],['settled',settleAll]]],
  ['remove fails',{mode:'remove',fail:true},[['delete',footerButton(-1)],['settled',settleAll]]],
  ['closed',{mode:null},[]],
]) it(`TreeTransfer ${name}`,async()=>{
  const [expected,actual]=await both(OTreeTransfer,TreeTransfer,transferProps(options),steps);
  if(process.env.TIMELINE_DUMP) (await import('node:fs')).writeFileSync(process.env.TIMELINE_DUMP,JSON.stringify({expected:comparable(expected),actual:comparable(actual)}));
  expect(comparable(actual)).toEqual(comparable(expected));
  if(name.startsWith('import preview')) {
    expect(expected.at(-1).log).toEqual([['import',true,true,'string',checkpointText.length],['imported','new',true],'close']);
    expect(JSON.stringify(expected[2])).toContain('plan.timeline.json');
  }
  if(name.startsWith('remove:')) expect(expected.at(-1).log).toEqual([['remove','plan'],['removed',true],'close']);
});

import {TaskTree as OTaskTree} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TaskTree.tsx';
import TaskTree from '../../../app/src/experimental/timeline/TaskTree.svelte';

const treeTasks=()=>[task('root',{status:'active',updatedAt:NOW-600000,priority:'P1',note:'Root note'}),
  task('leaf',{parent:'root',status:'active',done:[1,3],updatedAt:NOW-500000}),task('leaf2',{parent:'root',status:'done',done:[1,1],updatedAt:NOW-400000,priority:'P0'}),
  task('solo',{status:'blocked',updatedAt:NOW-300000,timeShare:2}),task('old',{status:'retired',updatedAt:NOW-200000})];
const treeView=(trees,active='plan')=>({annotations:[],trees,reports:[],activeTreeId:active,error:null});
const planTree=(id='plan',title='Plan')=>({id,title,description:'',createdAt:NOW-3600000,tasks:treeTasks()});
const taskTreeProps=({view,state:patch={},running=true,segmented=true})=>(framework,log,React)=>{
  const viewStore=store(viewState(patch));
  const props={sessionId:'s',view,now:NOW,decimals:1,segmented,running,
    update:p=>{log.push(['update',Object.keys(p).sort()]);viewStore.set(v=>({...v,...p}));},
    toggle:(tree,id)=>{log.push(['toggle',tree,id]);viewStore.set(v=>({...v,collapsed:{...v.collapsed,[tree]:(v.collapsed[tree]??[]).includes(id)?v.collapsed[tree].filter(x=>x!==id):[...(v.collapsed[tree]??[]),id]}}));},
    openTask:(tree,id)=>log.push(['openTask',tree,id]),requestTask:r=>{log.push(['request',r.action]);return Promise.resolve();},
    playback:{annotations:[],trees:view.trees,now:NOW},importTree:()=>Promise.resolve({tree:'x',notified:true}),
    removeTree:id=>{log.push(['remove',id]);return Promise.resolve({removed:true,notified:false,draft:false});},t};
  return {...props,state:viewStore.getSnapshot(),__store:viewStore};
};
// TaskTree takes `state` as a plain prop: steps feed the store's latest value back as the owner (Panel) would.
const feed=async({update,log})=>{update({state:feedStore.current.getSnapshot()});};
const feedStore={current:null};
const treeSteps=[
  ['collapse root',async({query,dispatch})=>{const b=query('.timeline-disclosure');if(b) dispatch(()=>b.click());}],['feed',feed],
  ['open task',async({query,dispatch})=>{const b=query('[data-task-id=solo]');if(b) dispatch(()=>b.click());}],
  ['next tree',async({query,dispatch})=>{const b=query(`[aria-label="${t('nextTree')}"]`);if(b&&!b.disabled) dispatch(()=>b.click());}],['feed',feed],
  ['menu',async({query,dispatch})=>{const b=query(`[aria-label="${t('treeActions')}"]`);if(b) dispatch(()=>b.click());}],
  ['collapse all',async({queryAll,dispatch})=>{const b=queryAll('[role=menuitem]').find(x=>x.textContent.includes(t('collapseAll')));if(b) dispatch(()=>b.click());}],['feed',feed],
  ['menu again',async({query,dispatch})=>{const b=query(`[aria-label="${t('treeActions')}"]`);if(b) dispatch(()=>b.click());}],
  ['delete',async({queryAll,dispatch})=>{const b=queryAll('[role=menuitem]').find(x=>x.textContent.includes(t('deleteTree')));if(b&&!b.disabled) dispatch(()=>b.click());}],
  ['estimate help',async({query,dispatch})=>{const b=query('.timeline-estimate-help');if(b) dispatch(()=>b.click());}],
];
for(const [name,options] of [
  ['two trees, running',{view:treeView([planTree(),planTree('next','Next plan')])}],
  ['single tree idle, flat bars',{view:treeView([planTree()]),running:false,segmented:false}],
  ['missing selected tree',{view:treeView([planTree()]),state:{tree:'gone'}}],
  ['no trees',{view:treeView([],null),running:false}],
]) it(`TaskTree ${name}`,async()=>{
  vi.useFakeTimers({now:NOW,toFake:['Date']});
  const factory=taskTreeProps(options);
  const props=(f,log,React)=>{const p=factory(f,log,React);feedStore.current=p.__store;delete p.__store;return p;};
  const [expected,actual]=await both(OTaskTree,TaskTree,props,treeSteps);
  expect(comparable(actual)).toEqual(comparable(expected));
});

import {createTaskRequester as oCreateTaskRequester} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/actions.ts';
import {createTaskRequester} from '../../../app/src/experimental/timeline/actions.js';

/** Drive one requester method against scripted host replies; returns the calls made and the outcome. */
async function requesterRun(create,method,args,replies,{running=false,promptFails=false}={}) {
  const calls=[];let index=0;
  const session={getSnapshot:()=>({removed:false,openState:'open',running}),
    prompt:async(content,mode)=>{calls.push(['prompt',mode,content[0].text]);return promptFails?{ok:false,error:{message:'busy'}}:{ok:true};}};
  const sessions={using:(id,options,run)=>{calls.push(['using',id,options.source]);return run({ready:Promise.resolve({session})});}};
  const connection={rpc:{call:async(channel,name,value)=>{calls.push(['rpc',channel,name,{...value,id:typeof value.id}]);return replies[index++]??{ok:true,value:{action:'delivery'}};}}};
  const requester=create(sessions,connection,t);
  let outcome;
  try { outcome={ok:await requester[method](...args)}; }
  catch(error) { outcome={error:error.name,issues:error.issues?.map(issue=>[issue.path.join('.'),issue.code])??error.message}; }
  await requester.close();
  return {calls,outcome};
}
const noteId='note-0123456789abcdef';
const savedNote=(patch={})=>({id:noteId,target:{kind:'task',tree:'plan',task:'leaf'},text:'Pause this',createdAt:NOW,reply:null,
  control:{action:'pause',delivery:'sending',outcome:null},...patch});
const requesterCases=[
  ['send dispatches and records delivery','send',['s',{action:'pause',tree:{id:'plan',title:'Plan'},task:{id:'leaf',title:'Leaf'}}],
    [{ok:true,value:{action:'control',annotation:savedNote(),dispatch:true,context:{treeTitle:'Plan',taskTitle:'Leaf',status:'active',note:'n'.repeat(250)}}}]],
  ['send without dispatch','send',['s',{action:'resume',tree:{id:'plan',title:'Plan'}}],
    [{ok:true,value:{action:'control',annotation:savedNote({target:{kind:'tree',tree:'plan'}}),dispatch:false,context:null}}]],
  ['send prompt failure records unknown delivery','send',['s',{action:'pause',tree:{id:'plan',title:'Plan'}}],
    [{ok:true,value:{action:'control',annotation:savedNote({target:{kind:'tree',tree:'plan'}}),dispatch:true,context:{}}}],{promptFails:true,running:true}],
  ['malformed control reply (no dispatch) rejects','send',['s',{action:'pause',tree:{id:'plan',title:'Plan'}}],
    [{ok:true,value:{action:'control',annotation:savedNote(),context:{}}}]],
  ['unknown reply action rejects','setPriority',['s',{tree:'plan',task:'leaf',priority:'P1'}],[{ok:true,value:{action:'mystery'}}]],
  ['wrong reply kind rejects','setPriority',['s',{tree:'plan',task:'leaf',priority:'P1'}],[{ok:true,value:{action:'delivery'}}]],
  ['host error rejects','removeTree',['s','plan',true],[{ok:false,error:{message:'denied'}}]],
  ['remove defaults draft','removeTree',['s','plan'],[{ok:true,value:{action:'remove',removed:true,notified:false}}]],
  ['import','importTree',['s',{id:'req',content:'{}',copy:false,continue:true}],[{ok:true,value:{action:'import',tree:'t1',reused:false,notified:true}}]],
  ['annotate report notifies','annotate',['s',{id:noteId,target:{kind:'report',report:'r1'},text:'About it'}],
    [{ok:true,value:{action:'annotate',annotation:savedNote({target:{kind:'report',report:'r1'},control:undefined,text:'About it'}),
      context:{start:'a',end:'b',summary:{progress:['p'],uncertainties:['u'],userActions:[]}}}}]],
  ['annotate already answered','annotate',['s',{id:noteId,target:{kind:'tree',tree:'plan'},text:'x'}],
    [{ok:true,value:{action:'annotate',annotation:savedNote({target:{kind:'tree',tree:'plan'},control:undefined,reply:{text:'ok',createdAt:NOW}}),context:{}}}]],
  ['annotate with malformed annotation rejects','annotate',['s',{id:noteId,target:{kind:'tree',tree:'plan'},text:'x'}],
    [{ok:true,value:{action:'annotate',annotation:{id:'bad'},context:{}}}]],
];
for(const [name,method,args,replies,options] of requesterCases) it(`createTaskRequester ${name}`,async()=>{
  const expected=await requesterRun(oCreateTaskRequester,method,args,replies,options);
  const actual=await requesterRun(createTaskRequester,method,args,replies,options);
  expect(actual).toEqual(expected);
  if(name.includes('rejects')) expect(expected.outcome.ok).toBeUndefined();
  if(name.startsWith('malformed control')) expect(expected.outcome).toEqual({error:'ZodError',issues:[['dispatch','invalid_type']]});
});

// Plain-HTTP LAN preview: crypto has getRandomValues but no randomUUID (a secure-context API). The original mints ids
// with @deepseek-ai/dsh-util-crypto; the port uses the carried copy of that helper.
import {webcrypto} from 'node:crypto';
import {Checkpoint as OCheckpoint} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/checkpoint.ts';
import {newId as oNewId} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/records.ts';
import {Checkpoint} from '../../../app/src/experimental/timeline/model/checkpoint.ts';
import {newId as modelNewId} from '../../../app/src/experimental/timeline/model/records.ts';
import {newId} from '../../../app/src/experimental/timeline/records.js';
const insecureCrypto=()=>vi.stubGlobal('crypto',{getRandomValues:array=>webcrypto.getRandomValues(array)});
const uuid=/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/;
const noteIdPattern=/^note-[0-9a-f]{16}$/;

it('without crypto.randomUUID, TaskTree (TreeTransfer mode null) mounts in both frameworks',async()=>{
  insecureCrypto();
  try {
    expect(globalThis.crypto.randomUUID).toBeUndefined();
    vi.useFakeTimers({now:NOW,toFake:['Date']});
    const factory=taskTreeProps({view:treeView([planTree()]),running:false});
    const props=(f,log,React)=>{const p=factory(f,log,React);feedStore.current=p.__store;delete p.__store;return p;};
    const [expected,actual]=await both(OTaskTree,TaskTree,props,[['mounted',async({query})=>{if(!query('[data-task-id=root]')) throw new Error('task tree did not mount');}]]);
    expect(comparable(actual)).toEqual(comparable(expected));
  } finally { vi.unstubAllGlobals(); vi.useRealTimers(); }
});

it('without crypto.randomUUID, note ids, restored checkpoint note ids and the import request id are minted',async()=>{
  insecureCrypto();
  try {
    expect(globalThis.crypto.randomUUID).toBeUndefined();
    for(const mint of [oNewId,newId,modelNewId]) expect(mint('note')).toMatch(noteIdPattern);
    const restored=[OCheckpoint,Checkpoint].map(C=>C.fromString(checkpointText).restore('tree-0123456789abcdef',NOW));
    expect(restored[0].annotations.length).toBeGreaterThan(0);
    for(const {annotations} of restored) for(const note of annotations) expect(note.id).toMatch(noteIdPattern);
    expect(restored[1].annotations.length).toBe(restored[0].annotations.length);
    // The import request id (TreeTransfer's requestId) is a v4 UUID from the helper in both frameworks.
    const ids=[];
    const props=(f,log)=>({...transferProps({mode:'import'})(f,log),importTree:r=>{ids.push([f,uuid.test(r.id)]);return Promise.resolve({tree:'new',notified:false});}});
    const [expected,actual]=await both(OTreeTransfer,TreeTransfer,props,[['choose',chooseFile('plan.timeline.json',checkpointText)],['settled',settleAll],
      ['submit',footerButton(-1)],['settled',settleAll]]);
    expect(comparable(actual)).toEqual(comparable(expected));
    expect(ids).toEqual([['react',true],['svelte',true]]);
  } finally { vi.unstubAllGlobals(); }
});
