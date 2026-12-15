// Parity: original client-ui-stats StatsView (React; renders StatsTable) vs the existing port app/src/statistics/
// StatsView.svelte (StatsTable folded into table.js). Fixed snapshots from the original stats-view.client.spec.tsx
// builders, compared as normalized DOM after render and after row/footer clicks. The port is not edited here.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both,observe,store,translator} from './experimental-ui-kit.js';
import {BASE,call,compaction,statsEvent,step,tool,turn} from './client-ui-stats-helpers.js';
import {StatsView as OStatsView} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-stats/src/client/StatsView.tsx';
import {zh} from '../../../app/src/client-modules/packages/experimental/client-ui-stats/src/client/locales.js';
import StatsView from '../../../app/src/statistics/StatsView.svelte';

const t=translator(zh);
beforeEach(()=>{vi.useFakeTimers({now:BASE+60_000,toFake:['Date','setInterval','clearInterval']});});
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();});

const preferences={mode:'newest',showTotals:false,showEvents:false,showContextDelta:false,contextMode:'latest'};
function view(snapshot,stored={}) {
  return (framework,log,React)=>{
    const stats=store(snapshot),prefs=store({...preferences,...stored});
    return {useStats:observe(stats,framework,React),usePreferences:observe(prefs,framework,React),
      setPreferences:patch=>{log.push(['setPreferences',patch]);prefs.set(v=>({...v,...patch}));},t,
      loadOlder:async()=>(log.push(['loadOlder']),'exhausted'),consumeOlder:()=>true,loadImage:async()=>'blob:image',
      useProjection:()=>undefined,cancel:()=>log.push(['cancel'])};
  };
}
const clickRow=prefix=>async({queryAll,dispatch})=>{
  const row=queryAll('tbody tr').find(r=>(r.textContent??'').startsWith(prefix));if(!row)throw Error('no row '+prefix);dispatch(()=>row.click());};
const clickButton=name=>async({queryAll,dispatch})=>{
  const b=queryAll('button').find(n=>n.textContent===name||n.getAttribute('aria-label')===name);if(!b)throw Error('no button '+name);dispatch(()=>b.click());};
const say=(key,args)=>t(key,args);

/**
 * Known gaps of the existing port (reported, not fixed here): (1) the original's step rows carry an empty
 * class attribute (className=''), the port omits it; (2) the prompt-image HoverCard root gets role="presentation"
 * in the port and the prompt cell gains a trailing " " text node. `gaps` strips exactly those and counts them.
 */
function withoutGaps(records) {
  const found={emptyClass:0,presentation:0,space:0};
  const walk=node=>{
    if(Array.isArray(node)) return node.map(walk);
    if(!node||typeof node!=='object') return node;
    if(node.tag) {
      const attributes={...node.attributes};
      if(attributes.class===''){delete attributes.class;found.emptyClass++;}
      if(attributes.role==='presentation'&&attributes.class==='root inline'){delete attributes.role;found.presentation++;}
      let children=node.children.map(walk);
      if(node.tag==='td'&&children.at(-1)===' '&&children.length>1){children=children.slice(0,-1);found.space++;}
      return {...node,attributes,children};
    }
    return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
  };
  return {records:walk(records),found};
}
function compare(expected,actual,gaps={}) {
  const e=withoutGaps(expected),a=withoutGaps(actual);
  expect(a.records).toEqual(e.records);
  expect({original:e.found,port:a.found}).toEqual({original:{emptyClass:gaps.emptyClass??0,presentation:0,space:0},
    port:{emptyClass:0,presentation:gaps.presentation??0,space:gaps.presentation??0}});
}

it('StatsView parity: empty snapshot',async()=>{
  const [e,a]=await both(OStatsView,StatsView,view({turns:[],stepCount:0}));
  expect(a).toEqual(e);
});

it('StatsView parity: three settled turns, toggle one and expand/collapse all',async()=>{
  const [e,a]=await both(OStatsView,StatsView,view({turns:[turn({turn:1,prompt:'question'}),turn({turn:2}),turn({turn:3})],stepCount:0}),[
    ['toggle turn 1',clickRow(say('turn.label',{turn:1}))],['expand all',clickButton(say('expand.all'))],['collapse all',clickButton(say('collapse.all'))]]);
  expect(a).toEqual(e);
});

it('StatsView parity: turn header, prompt images, cache, pending markers and retries',async()=>{
  const image=id=>({attachmentId:id,mediaType:'image/png',bytes:12,width:2,height:2});
  const [e,a]=await both(OStatsView,StatsView,view({turns:[turn({prompt:'why?',promptImages:[image('sha256:a'),image('sha256:b')],
    cacheHit:0.2,cacheRead:100,cacheWrite:100,ttftPending:2,modelPending:1,toolPending:3,retries:2})],stepCount:0}));
  compare(e,a,{presentation:1});
});

it('StatsView parity: step rows with markers, tools, detail rows',async()=>{
  const steps=[
    step({step:1,toolErrors:1,retries:1,cacheHit:0.2,interrupted:true,tools:[tool('read',1)],calls:[call({callId:'c1',name:'read',lines:3})]}),
    step({step:2,startTime:null,endTime:null,wall:null,aborted:true}),
    step({step:3,running:true}),step({step:4}),step({step:5,tools:[tool('read',1)]}),
    step({step:6,tools:[tool('bash',1)],calls:[call({callId:'c6',name:'bash',text:'done'})]}),
  ];
  const [e,a]=await both(OStatsView,StatsView,view({turns:[turn({steps})],stepCount:steps.length}),[
    ['step 1 detail',clickRow(say('step.label',{step:1}))],['step 1 hide',clickRow(say('step.label',{step:1}))],
    ['step 6 detail',clickRow(say('step.label',{step:6}))]]);
  compare(e,a,{emptyClass:16});
});

it('StatsView parity: totals row, events and context deltas from stored preferences',async()=>{
  const steps=[step({step:1,context:1_000}),step({step:2,context:1_500,startTime:BASE+2_000,endTime:BASE+3_000})];
  const [e,a]=await both(OStatsView,StatsView,view({turns:[turn({steps,events:[statsEvent({kind:'request-header',step:2,time:BASE+1_500})],
    compactions:[compaction({startTime:BASE+1_100,endTime:BASE+1_900,wall:800})]})],stepCount:2},
  {showTotals:true,showEvents:true,showContextDelta:true}));
  compare(e,a,{emptyClass:2});
});
