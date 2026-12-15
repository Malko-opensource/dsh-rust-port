// Parity: original timeline Schedule, TimeScale and Panel (React) vs app/src/experimental/timeline. Both sides import
// d3-time (the product dependency d3-time 3.1.0, the version the original resolves).
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both,fixed,observe,store} from './experimental-ui-kit.js';
import {t,task,stubHoverApis,comparable} from './timeline-helpers.js';
import {TimeScale as OTimeScale} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/TimeScale.ts';
import {Schedule as OSchedule} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/Schedule.tsx';
import {Panel as OPanel} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/timeline/src/client/Panel.tsx';
import {TimeScale} from '../../../app/src/experimental/timeline/TimeScale.js';
import Schedule from '../../../app/src/experimental/timeline/Schedule.svelte';
import Panel from '../../../app/src/experimental/timeline/Panel.svelte';
import {createViewStore} from '../../../app/src/client-modules/packages/experimental/timeline/src/client/store.js';

const NOW=Date.parse('2026-10-21T12:00:00Z');
beforeEach(()=>{stubHoverApis(vi);vi.useFakeTimers({now:NOW,toFake:['Date']});});
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();vi.unstubAllGlobals();});

/** Click a control that must exist and be enabled. */
const press=(selector,index=0)=>async({queryAll,dispatch})=>{
  const control=queryAll(selector)[index];
  if(control===undefined) throw new Error(`missing control ${selector}[${index}]`);
  if(control.disabled) throw new Error(`disabled control ${selector}[${index}]`);
  dispatch(()=>control.click());
};
const key=(selector,value,init={})=>async({query,dispatch})=>{
  const node=query(selector);if(!node) throw new Error(`missing ${selector}`);
  dispatch(()=>node.dispatchEvent(new KeyboardEvent('keydown',{key:value,bubbles:true,cancelable:true,...init})));
};

it('TimeScale matches the original: positions, inverse and ticks',()=>{
  for(const density of [24,3600,25200]) {
    const o=new OTimeScale(NOW,density),p=new TimeScale(NOW,density);
    expect(p.height).toBe(o.height);
    for(const time of [NOW,NOW-27,NOW-5000,NOW-3600000,NOW-7*86400000,NOW+3600000]) expect(p.position(time)).toBe(o.position(time));
    for(const position of [-100,0,3600,p.height+100]) expect(p.time(position)).toBe(o.time(position));
    for(const offset of [0,3600,4*3600]) expect(p.ticks(offset,500,40).map(Number)).toEqual(o.ticks(offset,500,40).map(Number));
  }
});

const report=(id,level,start,end,patch={})=>({id,level,start,end,policy:'[60000,2,12,24]',children:[],source:'model',toolCount:1,covered:1,contextSeq:1,
  summary:{progress:[`${id} progress`],uncertainties:[],userActions:[]},...patch});
const reports=[report('base',0,NOW-60000,NOW),report('rollup',1,NOW-120000,NOW,{children:['base']}),
  report('older',0,NOW-3*3600000,NOW-3*3600000+60000),report('quiet',0,NOW-7200000,NOW-7140000,{source:'no-activity'})];
const scheduleView=(list=reports)=>({annotations:[],trees:[],activeTreeId:null,error:null,reports:list});
const scheduleState=patch=>({tree:null,collapsed:{},drafts:{},zoom:5,level:null,scrollMs:0,scrollLeft:0,anchor:null,historyReport:undefined,
  tab:'timeline',historyOpen:false,details:{tasks:[],timeline:[]},...patch});
let owner;
/** Schedule takes `state` as a prop; `feed` hands the owner's latest state back, as Panel does. */
const scheduleProps=({view=scheduleView(),state={},cadence={intervalMs:60000,rollupFactors:[2,12,24]}}={})=>(_f,log)=>{
  owner=store(scheduleState(state));
  return {view,cadence,state:owner.getSnapshot(),now:NOW,locale:'en',t,
    update:patch=>{log.push(['update',Object.keys(patch).sort()]);owner.set(v=>({...v,...patch}));},openReport:id=>log.push(['open',id])};
};
const feed=['feed',async({update})=>{update({state:owner.getSnapshot()});}];
for(const [name,options,steps,check] of [
  ['live window, open and focus reports',{},[[ 'open base',press('[data-report-id=base]')],
    ['focus rollup column',press('.timeline-column-headers button',1)],feed,['equal columns',press('.timeline-column-headers button',1)],feed,
    ['zoom in',key('.timeline-scroll','+')],feed,['zoom out',key('.timeline-scroll','-')],feed]],
  ['fits once when zoom is unset',{state:{zoom:null}},[feed]],
  ['empty current window jumps to the last report',{view:scheduleView([report('last',0,NOW-8*86400000-60000,NOW-8*86400000)]),state:{level:1}},
    [['jump',press('.timeline-empty button')],feed,['return now',press('.timeline-return-now')],feed],
    // Original Schedule.tsx: the jump button (:427) sets zoom: null, so once the owner feeds that state back the
    // fit-once effect (:195-197) refits the now-visible report, and "return now" (:413-415) is the third update.
    log=>expect(log.filter(entry=>entry[0]==='update')).toEqual([
      ['update',['anchor','historyReport','level','scrollMs','zoom']],
      ['update',['scrollMs','zoom']],
      ['update',['anchor','historyReport','scrollMs','zoom']]])],
  ['history anchor with new reports',{state:{anchor:NOW-3600000,historyReport:'older'}},[['return now',press('.timeline-return-now')],feed]],
  ['saved levels beyond the cadence',{cadence:{intervalMs:60000,rollupFactors:[]}},[['focus saved level',press('.timeline-column-headers button',1)],feed]],
]) it(`Schedule ${name}`,async()=>{
  const [expected,actual]=await both(OSchedule,Schedule,scheduleProps(options),steps);
  expect(comparable(actual)).toEqual(comparable(expected));
  check?.(expected.at(-1).log);
});

const panelTree={id:'plan',title:'Plan',description:'',createdAt:NOW-3600000,tasks:[task('root',{status:'active',updatedAt:NOW-60000}),
  task('leaf',{parent:'root',status:'active',done:[1,2],updatedAt:NOW-30000})]};
const panelView={annotations:[{id:'n1',target:{kind:'tree',tree:'plan'},createdAt:NOW-1000,text:'Hi',reply:null}],trees:[panelTree],activeTreeId:'plan',error:null,reports};
// `view` is read with `in`, so an explicit `view: undefined` reaches the panel (the loading branch) instead of the default.
const panelProps=(options={})=>panelPropsWith({...options,view:'view' in options?options.view:panelView});
const panelPropsWith=({view,state={},selection=null,settings={progressDecimals:1,segmentedProgress:true,reportsEnabled:false,intervalMs:60000,rollupFactors:[2,12,24]}}={})=>(framework,log,React)=>{
  const viewStore=createViewStore();
  const instance=viewStore.create?viewStore.create():viewStore;
  const source=store(scheduleState({tab:'tasks',zoom:null,...state}));
  const act=name=>(...args)=>{log.push([name,...args.map(a=>typeof a==='object'&&a!==null?Object.keys(a).sort():a)]);source.set(v=>{
    const next=structuredClone(v);
    if(name==='update') Object.assign(next,args[0]);
    if(name==='forgetTree'&&next.tree===args[0]) next.tree=null;
    if(name==='draft') next.drafts={...next.drafts,[args[0]]:{open:false,text:'',id:null,busy:false,messageKey:null,...next.drafts[args[0]],...args[1]}};
    if(name==='toggle'){const list=next.collapsed[args[0]]??[];next.collapsed[args[0]]=list.includes(args[1])?list.filter(x=>x!==args[1]):[...list,args[1]];}
    return next;});};
  const selected=store(selection);
  void instance;
  return {sessionId:'s',useProjection:()=>view,useStore:observe(source,framework,React),
    actions:{update:act('update'),forgetTree:act('forgetTree'),draft:act('draft'),toggle:act('toggle'),open:act('open')},
    useClock:fixed(NOW),useLocale:fixed({active:'en'}),useSettings:fixed({value:settings}),useSession:fixed({running:false}),
    useTabInfo:()=>({sidebar:{expanded:true},tab:{visible:true}}),useSelection:observe(selected,framework,React),
    consumeSelection:()=>{log.push('consume');selected.set(null);},
    requestTask:()=>Promise.resolve(),setPriority:()=>Promise.resolve(),annotate:()=>Promise.resolve({notified:true}),
    importTree:()=>Promise.resolve({tree:'x',notified:true}),removeTree:id=>Promise.resolve({removed:true,notified:true,draft:false}),t};
};
for(const [name,options,steps] of [
  ['task tab, open a task and come back',{},[['open task',press('[data-task-id=leaf]')],['back',press('[data-detail-back]')],['history',async({query,dispatch})=>{
    const node=query('.timeline-discussion-history');if(!node) throw new Error('missing history');node.open=true;await new Promise(r=>setTimeout(r,5));dispatch(()=>{});}]]],
  ['tab keyboard and the reports tab',{},[['reports tab',press('[data-tab=timeline]')],['End',key('[data-tab=timeline]','End')],['Home',key('[data-tab=tasks]','Home')],
    ['arrow',key('[data-tab=tasks]','ArrowRight')],['open report',press('[data-report-id=base]')],['back',press('[data-detail-back]')]]],
  ['selection resets to the task tree',{selection:'s',state:{tab:'timeline',details:{tasks:[],timeline:[{target:{kind:'report',report:'base'},scrollTop:0}]}}},[]],
  ['loading',{view:undefined},[['loading status',async({queryAll})=>{
    const status=queryAll('[role=status]');
    if(status.length!==1||status[0].textContent!==t('loading')) throw new Error(`expected one loading status, got ${status.map(node=>node.textContent)}`);
    if(queryAll('[role=tabpanel]').length!==0) throw new Error('tabpanel rendered while loading');}]]],
]) it(`Panel ${name}`,async()=>{
  const [expected,actual]=await both(OPanel,Panel,panelProps(options),steps);
  expect(comparable(actual)).toEqual(comparable(expected));
});
