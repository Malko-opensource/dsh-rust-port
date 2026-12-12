// Parity: original session-inspector views (React) vs the Svelte port in app/src/experimental/session-inspector.
// Replays the original package's details, object-tree, type-filter-editor and presentation specs where they render
// without a live slot host.
import {afterEach,expect,it,vi} from 'vitest';
// Inspected values must keep their identity in the Svelte render (see session-inspector-mount.svelte.js).
vi.mock('../mount.svelte.js',()=>import('./session-inspector-mount.svelte.js'));
import {both,click,keydown,store,translator,typeInto} from './experimental-ui-kit.js';
import {fakeCapture,pointer,stubRect,toggleDetails} from './session-inspector-helpers.js';
import {InspectorDetails as OriginalDetails} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/src/client/views/InspectorDetails.tsx';
import * as originalTree from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/src/client/views/InspectorObjectTree.tsx';
import {en} from '../../../app/src/client-modules/packages/experimental/session-inspector/src/client/locales.js';
import InspectorDetails from '../../../app/src/experimental/session-inspector/InspectorDetails.svelte';
import InspectorJsonTree from '../../../app/src/experimental/session-inspector/InspectorJsonTree.svelte';
import InspectorObjectTree from '../../../app/src/experimental/session-inspector/InspectorObjectTree.svelte';

const t=translator(en);
afterEach(()=>{document.body.replaceChildren();vi.restoreAllMocks();});
const sep='[role="separator"]';

it('InspectorDetails drags the upper edge, keeps height across records, stops on cancel, keyboard resizes',async()=>{
  const close=vi.fn();
  const props=()=>({text:'first record',close,t});
  const captures=new Set();
  const steps=()=>[
    ['geometry',async env=>{captures.clear();await fakeCapture(sep,captures)(env);
      await stubRect(({query})=>query(sep).parentElement.parentElement,new DOMRect(0,0,500,500))(env);
      await stubRect(({query})=>query(sep).parentElement,new DOMRect(0,300,500,200))(env);}],
    ['down',pointer(sep,'pointerdown',{clientY:300})],
    ['move',pointer(sep,'pointermove',{clientY:250})],
    ['rerender',async({update,dispatch})=>dispatch(()=>update({text:'second record'}))],
    ['cancel',pointer(sep,'pointercancel',{clientY:250})],
    ['ignored move',pointer(sep,'pointermove',{clientY:100})],
    ['captures',async({log})=>{log.push(captures.size);}],
    ['ArrowUp',keydown(sep,'ArrowUp')],['End',keydown(sep,'End')],['Home',keydown(sep,'Home')],
    ['ArrowDown',keydown(sep,'ArrowDown')],['Tab',keydown(sep,'Tab')],
    ['close',click('button')],
  ];
  const [expected,actual]=await both(OriginalDetails,InspectorDetails,props,steps());
  expect(actual).toEqual(expected);
  expect(expected.find(s=>s.step==='move').root[0].attributes.style).toBe('flex-basis: 50%');
  expect(expected.find(s=>s.step==='Home').root[0].attributes.style).toBe('flex-basis: 15%');
  expect(close).toHaveBeenCalledTimes(2);
});

it('InspectorDetails ignores competing pointers and missing geometry, renders failed text as an alert',async()=>{
  const captures=new Set();
  const props=()=>({text:'record',failed:true,close:()=>{},t});
  const steps=[
    ['capture',fakeCapture(sep,captures)],
    ['no geometry',pointer(sep,'pointerdown')],
    ['geometry',async env=>{await stubRect(({query})=>query(sep).parentElement.parentElement,new DOMRect(0,0,500,500))(env);
      await stubRect(({query})=>query(sep).parentElement,new DOMRect(0,300,500,200))(env);}],
    ['secondary',pointer(sep,'pointerdown',{button:1})],
    ['down',pointer(sep,'pointerdown')],['other down',pointer(sep,'pointerdown',{pointerId:2})],
    ['other up',pointer(sep,'pointerup',{pointerId:2,clientY:100})],
    ['captured',async({log})=>{log.push([...captures]);captures.clear();}],
    ['up',pointer(sep,'pointerup',{clientY:250})],
    ['cancel',pointer(sep,'pointercancel')],['down again',pointer(sep,'pointerdown')],
    ['lost',pointer(sep,'lostpointercapture')],['move',pointer(sep,'pointermove',{clientY:100})],
  ];
  const [expected,actual]=await both(OriginalDetails,InspectorDetails,props,steps);
  expect(actual).toEqual(expected);
  expect(expected.at(-1).root[0].attributes.style).toBe('flex-basis: 50%');
});

it('InspectorJsonTree expands every container, collapses/re-expands, keeps collapsed fields, renders undefined',async()=>{
  const text=JSON.stringify({data:{items:Array.from({length:75},(_,index)=>({value:index}))}});
  const [expected,actual]=await both(originalTree.InspectorJsonTree,InspectorJsonTree,()=>({text,t}),[
    ['collapse',toggleDetails(list=>list[0],false)],['expand',toggleDetails(list=>list[0],true)],
    ['collapse',toggleDetails(list=>list[0],false)],
    ['update',async({update,dispatch})=>dispatch(()=>update({text:'{"data":{"text":"after"}}'}))],
    ['expand',toggleDetails(list=>list[0],true)],
    ['undefined',async({update,dispatch})=>dispatch(()=>update({text:''}))],
  ]);
  expect(actual).toEqual(expected);
  expect(JSON.stringify(expected[0])).toContain('74');
});

function fixture(framework) {
  const index=new WeakMap();
  const updates=store({});
  const navigate=vi.fn();
  return {index,updates,navigate,props:{objects:{sessionId:'tree-session',updates,reference:value=>index.get(value),row:()=>undefined},navigate,t}};
}

it('InspectorObjectTree renders registered nested objects as links and navigates',async()=>{
  const target={secret:'not traversed'};
  const reference={id:'turn:1',kind:'turn',identity:'1',target:{turn:1},read:()=>target};
  const calls=[];
  const props=(framework)=>{const f=fixture(framework);f.index.set(target,reference);calls.push(f.navigate);return {...f.props,value:{owner:target}};};
  const [expected,actual]=await both(originalTree.InspectorObjectTree,InspectorObjectTree,props,[
    ['navigate',click('button')],
    ['root',async({update,dispatch})=>dispatch(()=>update({value:target}))],
  ]);
  expect(actual).toEqual(expected);
  for(const navigate of calls) expect(navigate).toHaveBeenCalledWith(reference);
});

it('InspectorObjectTree expands Node data inline, keeps its title navigable and cycles closed',async()=>{
  const data={text:'inline node data'};data.self=data;
  const reference={id:'node-data:1',kind:'nodeData',identity:'1',target:{nodeKey:'node-1'},read:()=>data};
  const calls=[];
  const props=(framework)=>{const f=fixture(framework);f.index.set(data,reference);calls.push(f.navigate);return {...f.props,value:{data}};};
  const [expected,actual]=await both(originalTree.InspectorObjectTree,InspectorObjectTree,props,[
    ['expand',toggleDetails(list=>list[1])],['navigate',click('details details button')],
  ]);
  expect(actual).toEqual(expected);
  for(const navigate of calls) expect(navigate).toHaveBeenCalledTimes(1);
});

it('InspectorObjectTree expands Maps, pages collections, terminates cycles, refreshes on updates',async()=>{
  const root={};root.self=root;
  let updates;
  const props=(framework)=>{const f=fixture(framework);updates=f.updates;return {...f.props,value:root};};
  const [expected,actual]=await both(originalTree.InspectorObjectTree,InspectorObjectTree,props,[
    ['map',async({update,dispatch})=>dispatch(()=>update({value:new Map([[{name:'object key'},'kept value']])}))],
    ['entry',toggleDetails(list=>list[1])],['key',toggleDetails(list=>list[2])],
    ['revision',async({dispatch})=>dispatch(()=>updates.set({}))],
    ['array',async({update,dispatch})=>dispatch(()=>update({value:Array.from({length:75},(_,index)=>index)}))],
    ['more',click('ul ul > li:last-child button')],
  ]);
  expect(actual).toEqual(expected);
  expect(JSON.stringify(expected[0])).toContain('↩ $');
});

it('InspectorObjectTree contains enumeration failures, marks accessors, discloses non-index properties and sparse slots',async()=>{
  const read=vi.fn();
  const array=new Array(3);array[1]=undefined;
  Object.defineProperty(array,'note',{value:'custom field'});
  const recursive={};recursive.self=recursive;
  Object.defineProperty(array,'recursive',{value:recursive});
  const props=(framework)=>({...fixture(framework).props,value:new Proxy({},{ownKeys(){throw new Error('object unavailable');}})});
  const [expected,actual]=await both(originalTree.InspectorObjectTree,InspectorObjectTree,props,[
    ['string error',async({update,dispatch})=>dispatch(()=>update({value:new Proxy({},{ownKeys(){throw 'object unavailable';}})}))],
    ['accessor',async({update,dispatch})=>dispatch(()=>update({value:Object.defineProperty({},'accessor',{get:read,enumerable:true})}))],
    ['array',async({update,dispatch})=>dispatch(()=>update({value:array}))],
    ['properties',toggleDetails(list=>list.at(-1))],
    ['recursive',toggleDetails(list=>list.at(-1))],
  ]);
  expect(actual).toEqual(expected);
  expect(read).not.toHaveBeenCalled();
  expect(JSON.stringify(expected.at(-1))).toContain('↩ $.recursive');
});

// --- TypeFilter (type-filter-editor.client.spec.tsx) ---
import {createDocumentPortal} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-renderer/src/client/document-portal.tsx';
import {TypeFilter as OriginalTypeFilter} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/src/client/views/TypeFilter.tsx';
import DocumentPortal from '../../../app/src/primitives/DocumentPortal.svelte';
import TypeFilter from '../../../app/src/experimental/session-inspector/TypeFilter.svelte';
import {focusOut,settle,stableAnchors} from './session-inspector-helpers.js';

const reactPortal=createDocumentPortal(document);
const portalFor=framework=>framework==='react'?reactPortal:DocumentPortal;
const trigger='button[aria-label="Filter types"]';
const combo='[role="combobox"]';
async function compareFilter(props,steps) {
  const [expected,actual]=await both(OriginalTypeFilter,TypeFilter,props,steps);
  expect(stableAnchors(actual)).toEqual(stableAnchors(expected));
  return expected;
}
const pointerDownOn=pick=>async({query,dispatch})=>dispatch(()=>pick(query).dispatchEvent(new Event('pointerdown',{bubbles:true,cancelable:true})));

it('TypeFilter discards out-of-order responses, ignores IME Enter, confirms the typed fragment',async()=>{
  const applied=[],queries=[];
  const props=(framework)=>{
    const empty=Promise.withResolvers(),earlier=Promise.withResolvers(),later=Promise.withResolvers();
    props.r={empty,earlier,later};
    return {value:'',t,Portal:portalFor(framework),apply:q=>applied.push(q),
      suggest:q=>{queries.push(q);return q===''?empty.promise:q==='d'?earlier.promise:later.promise;}};
  };
  const expected=await compareFilter(props,[
    ['open',click(trigger)],['d',typeInto(combo,'d')],['delta',typeInto(combo,'delta')],
    ['later',async(env)=>{props.r.later.resolve(['reasoning-delta','tool-call-delta']);await settle(env);}],
    ['stale',async(env)=>{props.r.earlier.resolve(['block-end']);props.r.empty.resolve(['assistant/message']);await settle(env);}],
    ['composing',keydown(combo,'Enter',{isComposing:true})],['229',keydown(combo,'Enter',{keyCode:229})],
    ['enter',keydown(combo,'Enter')],
  ]);
  expect(applied).toEqual(['delta','delta']);
  expect(queries).toEqual(['','d','delta','','d','delta']);
  expect(expected.at(-1).portals.some(p=>JSON.stringify(p).includes('dialog'))).toBe(false);
});

it('TypeFilter confirms candidates by keyboard or click and scrolls the active option',async()=>{
  const applied=[];
  const props=(framework,log)=>({value:'delta',t,Portal:portalFor(framework),apply:q=>applied.push(q),suggest:async()=>['reasoning-delta','tool-call-delta']});
  const scrollLog=async({queryAll,log})=>{for(const [index,option] of queryAll('[role="option"]').entries()) option.scrollIntoView=arg=>log.push(['scroll',index,arg]);};
  await compareFilter(props,[
    ['open',click(trigger)],['settle',settle],['spy',scrollLog],['up',keydown(combo,'ArrowUp')],['down',keydown(combo,'ArrowDown')],
    ['enter',keydown(combo,'Enter')],['reopen',click(trigger)],['settle',settle],['option',click('[role="option"][title="tool-call-delta"]')],
  ]);
  expect(applied).toEqual(['reasoning-delta','tool-call-delta','reasoning-delta','tool-call-delta']);
});

it('TypeFilter discards drafts on Escape, outside pointer, Cancel and window blur; Clear needs confirmation',async()=>{
  const applied=[];
  const props=(framework)=>({value:'tool',t,Portal:portalFor(framework),apply:q=>applied.push(q),suggest:async()=>[]});
  const focus=async({log})=>{log.push(document.activeElement?.getAttribute('aria-label'));};
  await compareFilter(props,[
    ['open',click(trigger)],['type',typeInto(combo,'delta')],['escape',keydown(combo,'Escape')],['focus',focus],
    ['open',click(trigger)],['outside',pointerDownOn(()=>document.body)],
    ['open',click(trigger)],['cancel',click('[role="dialog"] button:nth-child(2)')],
    ['open',click(trigger)],['blur',async({dispatch})=>dispatch(()=>window.dispatchEvent(new Event('blur')))],
    ['open',click(trigger)],['settle',settle],['clear',click('[role="dialog"] div:last-child > button:first-child')],
    ['apply',click('[role="dialog"] div:last-child > button:last-child')],
  ]);
  expect(applied).toEqual(['','']);
});

it('TypeFilter contains candidate failures and ignores results after closing',async()=>{
  const props=(framework)=>{
    const failed=Promise.withResolvers(),closed=Promise.withResolvers();
    props.r={failed,closed};const queue=[failed.promise,closed.promise];
    return {value:'',t,Portal:portalFor(framework),apply:()=>{throw new Error('applied');},suggest:()=>queue.shift()??new Promise(()=>{})};
  };
  await compareFilter(props,[
    ['open',click(trigger)],['fail',async(env)=>{props.r.failed.reject(new Error('candidate source failed'));await settle(env);}],
    ['escape',keydown(combo,'Escape')],['open',click(trigger)],['outside',pointerDownOn(()=>document.body)],
    ['late',async(env)=>{props.r.closed.resolve(['reasoning-delta']);await settle(env);}],
  ]);
});

it('TypeFilter keeps focus inside the panel until focus leaves it; the trigger closes an open editor',async()=>{
  const props=(framework)=>({value:'',t,Portal:portalFor(framework),apply:()=>{},suggest:async()=>['first','second']});
  await compareFilter(props,[
    ['open',click(trigger)],['settle',settle],
    ['spy',async({queryAll})=>{for(const option of queryAll('[role="option"]')) option.scrollIntoView=()=>{};}],
    ['inside',pointerDownOn(q=>q(combo))],['window',pointerDownOn(()=>window)],
    ['down',keydown(combo,'ArrowDown')],['up',keydown(combo,'ArrowUp')],
    ['press',async({query,dispatch,log})=>{const press=new Event('pointerdown',{bubbles:true,cancelable:true});dispatch(()=>query('[title="second"]').dispatchEvent(press));log.push(press.defaultPrevented);}],
    ['blur to option',focusOut(combo,q=>q('[title="second"]'))],['blur out',focusOut(combo,()=>document.body)],
    ['open',click(trigger)],['press trigger',pointerDownOn(q=>q(trigger))],['toggle',click(trigger)],
  ]);
});

it('TypeFilter keeps an empty list unselected, renders non-Error failures and keeps the draft',async()=>{
  const applied=[];
  const props=(framework)=>({value:'fragment',t,Portal:portalFor(framework),apply:q=>applied.push(q),suggest:async()=>[]});
  await compareFilter(props,[['open',click(trigger)],['settle',settle],['down',keydown(combo,'ArrowDown')],['up',keydown(combo,'ArrowUp')],['enter',keydown(combo,'Enter')]]);
  expect(applied).toEqual(['fragment','fragment']);
  await compareFilter(framework=>({value:'kept',t,Portal:portalFor(framework),apply:()=>{},suggest:async()=>{throw 'candidate failure';}}),
    [['open',click(trigger)],['settle',settle]]);
});

// --- InspectorTable (table.client.spec.tsx) ---
import {InspectorTable as OriginalTable} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/src/client/views/InspectorTable.tsx';
import {installInspectorTableGeometry} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/tests/table-geometry.client.ts';
import InspectorTable from '../../../app/src/experimental/session-inspector/InspectorTable.svelte';
import {observe} from './experimental-ui-kit.js';

const sessionValue=(extra={})=>({hasMore:false,loadingOlder:false,openError:null,...extra});
function tableProps(framework,React,{rows,records,session=store(sessionValue()),...rest}) {
  return {flash:false,reducedMotion:false,showTime:true,useRows:observe(rows,framework,React),
    useRecord:key=>records.get(key),typeOf:key=>records.get(key)?.type,useSession:observe(session,framework,React),
    // Every optional prop is listed so the Svelte mount's per-key boxes exist before the component reads them.
    pickedRow:undefined,notice:undefined,objects:undefined,navigation:undefined,
    loadOlder:async()=>{},t,Portal:portalFor(framework),...rest};
}
const clickText=(text,tag='button')=>async({queryAll,dispatch})=>{
  const match=queryAll(tag).find(node=>node.textContent===text);
  if(!match) throw new Error('no '+tag+' '+text);
  dispatch(()=>match.click());
};
const clickLabel=label=>click(`button[aria-label="${label}"]`);
async function compareTable(props,steps) {
  const [expected,actual]=await both(OriginalTable,InspectorTable,props,steps);
  expect(stableAnchors(actual)).toEqual(stableAnchors(expected));
  return expected;
}

it('InspectorTable uses the merged preview only when folded and preserves raw fields',async()=>{
  installInspectorTableGeometry();
  const records=new Map([
    ['block',{type:'block-start',identity:'0',location:'1/1',value:{type:'block-start',index:7,blockType:'reasoning'},collapsedSummary:'blockType: reasoning · merged deltas'}],
    ['delta',{type:'reasoning-delta',identity:'1',location:'1/1',value:{type:'reasoning-delta',index:7,text:'merged deltas'}}],
  ]);
  const props=(framework,log,React)=>tableProps(framework,React,{title:'Session Log',records,
    rows:store([{key:'block',depth:0,disclosure:'closed'},{key:'delta',depth:1,parent:'block'}])});
  await compareTable(props,[
    ['select',clickText('blockType: reasoning · merged deltas')],['expand',clickLabel('Expand children')],
    ['collapse',clickLabel('Collapse children')],
  ]);
});

it('InspectorTable omits type and sequence fields only from the preview and shows the time column',async()=>{
  installInspectorTableGeometry();
  const record={type:'assistant/message',identity:'9',location:'',time:123,value:{type:'assistant/message',seq:9,sequence:10,time:123,
    data:{type:'reasoning',seq:2,sequence:3,text:'delta'}}};
  const records=new Map([['event',record]]);
  const props=(framework,log,React)=>tableProps(framework,React,{title:'Session Log',records,rows:store([{key:'event',depth:0}])});
  await compareTable(props,[['select',clickText('delta')]]);
});

it('InspectorTable virtualizes 1000 rows and updates the selected row in place, animating unless motion is reduced',async()=>{
  installInspectorTableGeometry();
  const animations=[];
  const previous=Object.getOwnPropertyDescriptor(Element.prototype,'animate');
  Object.defineProperty(Element.prototype,'animate',{configurable:true,value(){animations.push(this.tagName);return {cancel:()=>{}};}});
  try {
    const base=()=>new Map(Array.from({length:1000},(_,index)=>[String(index),{type:`node-${index}`,identity:String(index),location:'1/1',value:{text:`original-${index}`}}]));
    let records;
    const props=(framework,log,React)=>(records=base(),animations.length=0,tableProps(framework,React,{title:'Chat Node',flash:true,showTime:false,records,
      rows:store(Array.from({length:1000},(_,index)=>({key:String(index),depth:0})))}));
    let key;
    const expected=await compareTable(props,[
      ['select',async({queryAll,dispatch,log})=>{const button=queryAll('button').find(b=>b.textContent.startsWith('node-'));key=button.textContent.slice(5);log.push(animations.length,key);dispatch(()=>button.click());log.push(animations.length);}],
      ['update',async({update,dispatch,log})=>{records.set(key,{type:`node-${key}`,identity:key,location:'1/1',value:{text:'updated'}});
        const map=records;dispatch(()=>update({useRecord:k=>map.get(k)}));log.push(animations.length);}],
      ['quiet',async({update,dispatch,log})=>{records.set(key,{type:`node-${key}`,identity:key,location:'1/1',value:{text:'quiet'}});
        const map=records;dispatch(()=>update({reducedMotion:true,useRecord:k=>map.get(k)}));log.push(animations.length);}],
    ]);
    expect(JSON.stringify(expected[0]).match(/"tag":"tr"/g).length).toBeLessThan(100);
    expect(expected.at(-1).log).toEqual([0,'0',0,1,1]);
    expect(animations).toEqual(['TR']);
  } finally {
    if(previous===undefined) Reflect.deleteProperty(Element.prototype,'animate'); else Object.defineProperty(Element.prototype,'animate',previous);
  }
});

it('InspectorTable opens cyclic raw values, contains formatter errors, closes and reopens details',async()=>{
  installInspectorTableGeometry();
  const cyclic={text:'node content'};cyclic.self=cyclic;
  const records=new Map([['node',{type:'assistant',identity:'n',location:'1/1',value:cyclic}],
    ['error',{type:'unserializable',identity:'error',location:'',value:{toJSON(){throw new Error('unavailable value');}}}]]);
  const props=(framework,log,React)=>tableProps(framework,React,{title:'Chat Node',showTime:false,records,rows:store([{key:'node',depth:0},{key:'error',depth:0}])});
  await compareTable(props,[
    ['node',clickText('assistant')],['error',clickText('unserializable')],['back',clickText('assistant')],
    ['close',clickText('Close')],['reopen',clickText('assistant')],
  ]);
});

it('InspectorTable handles empty history, pagination retry, loading, picked rows and removal of the selected record',async()=>{
  installInspectorTableGeometry();
  let rows,session,records,retried;
  const props=(framework,log,React)=>{
    rows=store([]);session=store(sessionValue({hasMore:true}));records=new Map();retried=Promise.withResolvers();
    let calls=0;
    return tableProps(framework,React,{title:'Session Log',reducedMotion:true,records,rows,session,
      loadOlder:()=>{calls++;log.push(['loadOlder',calls]);return calls===1?Promise.reject(new Error('page unavailable')):retried.promise;}});
  };
  await compareTable(props,[
    ['older',clickText(en['table.older'])],['settle',settle],['retry',clickText(en['table.older'])],
    ['loading',async({dispatch})=>dispatch(()=>session.set({...session.getSnapshot(),loadingOlder:true}))],
    ['loaded',async(env)=>{retried.resolve(undefined);env.dispatch(()=>session.set({...session.getSnapshot(),loadingOlder:false,hasMore:false}));await settle(env);}],
    ['row',async({dispatch})=>{records.set('row',{type:'kept-type',identity:'row',location:'',time:0,value:{text:'kept'}});dispatch(()=>rows.set([{key:'row',parent:'unloaded-parent',depth:1}]));}],
    ['picked',async({update,dispatch})=>dispatch(()=>update({pickedRow:{key:'row'}}))],
    ['removed',async({update,dispatch})=>{records.delete('row');const map=records;dispatch(()=>update({pickedRow:undefined,useRecord:k=>map.get(k)}));}],
    ['open error',async({dispatch})=>dispatch(()=>session.set({...session.getSnapshot(),openError:new Error('Session unavailable')}))],
  ]);
});

it('InspectorTable keeps reference details navigable after their row disappeared (breadcrumbs)',async()=>{
  installInspectorTableGeometry();
  const child={text:'reference value'};
  const reference={id:'retired',kind:'node',identity:'retired',rowKey:'removed-row',target:{},read:()=>child};
  const record={type:'node',identity:'original',location:'',value:{linked:child}};
  const reveals=[];
  const props=(framework,log,React)=>tableProps(framework,React,{title:'Chat Node',showTime:false,reducedMotion:true,
    records:new Map([['original',record]]),typeOf:()=>'node',rows:store([{key:'original',depth:0}]),
    objects:{sessionId:'s',updates:store({}),reference:value=>value===child?reference:undefined,row:()=>undefined},
    navigation:{reveal:target=>log.push(['reveal',target]),target:key=>({nodeKey:key})}});
  await compareTable(props,[
    ['select',clickText('node')],['link',clickText('↗ Node · retired')],['crumb',clickText('node · original')],
  ]);
});

it('InspectorTable filters by type with context rows and clears the filter for a picked row outside it',async()=>{
  installInspectorTableGeometry();
  const records=new Map([['a',{type:'alpha',identity:'a',location:'',value:{v:1}}],['b',{type:'beta',identity:'b',location:'',value:{v:2}}],
    ['c',{type:'alpha-child',identity:'c',location:'',value:{v:3}}]]);
  const props=(framework,log,React)=>tableProps(framework,React,{title:'Session Log',reducedMotion:true,records,
    rows:store([{key:'a',depth:0,disclosure:'open'},{key:'c',depth:1,parent:'a'},{key:'b',depth:0}])});
  await compareTable(props,[
    ['open',click(trigger)],['settle',settle],['type',typeInto(combo,'child')],['settle',settle],['apply',keydown(combo,'Enter')],
    ['picked',async({update,dispatch})=>dispatch(()=>update({pickedRow:{key:'b'}}))],
  ]);
});

// --- SessionInspectorView (presentation.client.spec.tsx) ---
import {SessionInspectorView as OriginalView} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/src/client/views/View.tsx';
import SessionInspectorView from '../../../app/src/experimental/session-inspector/View.svelte';

async function compareView(props,steps) {
  const [expected,actual]=await both(OriginalView,SessionInspectorView,props,steps);
  expect(stableAnchors(actual)).toEqual(stableAnchors(expected));
  return expected;
}

it('SessionInspectorView switches presentation in one table and follows a linked node through its collapsed parent',async()=>{
  installInspectorTableGeometry();
  const step={text:'step content'};const turn={step};const target={text:'linked content',turn};const source={linked:target};
  const references=new WeakMap();
  const linked={id:'node:target',kind:'node',identity:'target',rowKey:'target',target:{nodeKey:'target'},read:()=>target};
  references.set(target,linked);
  references.set(turn,{id:'turn:1',kind:'turn',identity:'1',target:{turn:1},read:()=>turn});
  references.set(step,{id:'step:1/1',kind:'step',identity:'1/1',target:{turn:1,step:1},read:()=>step});
  const records=new Map([['source',{type:'source-type',identity:'source',location:'',value:source}],
    ['group',{type:'group-type',identity:'group',location:'',value:{}}],['target',{type:'target-type',identity:'target',location:'',value:target}]]);
  const logRecord={type:'session/event',identity:'1',location:'',value:{text:'log data'}};
  const props=(framework,log,React)=>({
    useChatRows:observe(store([{key:'source',depth:0},{key:'group',depth:0},{key:'target',parent:'group',depth:1}]),framework,React),
    useLogRows:observe(store([{key:'event',depth:0}]),framework,React),
    useChatRecord:key=>records.get(key),useLogRecord:()=>logRecord,
    useSession:observe(store(sessionValue()),framework,React),
    objects:{sessionId:'s',updates:store({}),reference:value=>references.get(value),row:key=>key==='target'?linked:undefined},
    pickRow:(_target,mode)=>mode==='chat-node'?'target':'event',
    recordType:(key,mode)=>mode==='chat-node'?records.get(key)?.type:'session/event',
    logChatTarget:key=>(log.push(['logChatTarget',key]),{nodeKey:'target',turn:1,step:1}),
    chatRoot:()=>undefined,resolveChatTargets:target=>(log.push(['resolve',target]),[target]),
    pickChat:()=>undefined,loadOlder:async()=>{},t,useDocumentPortal:()=>portalFor(framework),useMediaQuery:()=>true,
  });
  const select=value=>async({query,dispatch})=>dispatch(()=>{const node=query('select');node.value=value;node.dispatchEvent(new Event('change',{bubbles:true}));});
  const expected=await compareView(props,[
    ['chat',select('chat-node')],['collapse',clickLabel('Collapse children')],['source',clickText('source-type')],
    ['linked',clickText('↗ Node · target')],['turn',clickText('↗ Turn · 1')],['step',clickText('↗ Step · 1/1')],
    ['crumb turn',clickText('Turn · 1')],['crumb node',clickText('Node · target')],['crumb root',clickText('source-type · source')],
    ['target row',clickText('target-type')],['log',select('session-log')],['event',clickText('session/event')],
  ]);
  expect(expected.at(-1).log).toContainEqual(['logChatTarget','event']);
  expect(expected.at(-1).log).toContainEqual(['resolve',{nodeKey:'target',turn:1,step:1}]);
});

it('SessionInspectorView reports an unavailable Chat when picking, then a no-match notice while picking',async()=>{
  installInspectorTableGeometry();
  let pickedCallback;
  const props=(framework,log,React)=>({
    useChatRows:observe(store([{key:'a',depth:0}]),framework,React),useLogRows:observe(store([{key:'event',depth:0}]),framework,React),
    useChatRecord:()=>({type:'chat',identity:'a',location:'',value:{}}),useLogRecord:()=>({type:'session/event',identity:'1',location:'',value:{}}),
    useSession:observe(store(sessionValue()),framework,React),objects:{sessionId:'s',updates:store({}),reference:()=>undefined,row:()=>undefined},
    pickRow:(_target,mode)=>(log.push(['pickRow',mode]),undefined),recordType:()=>'x',logChatTarget:()=>undefined,
    chatRoot:()=>undefined,resolveChatTargets:()=>[],loadOlder:async()=>{},t,useDocumentPortal:()=>portalFor(framework),useMediaQuery:()=>false,
    pickChat:(owner,picked,cancelled)=>{log.push(['pickChat',owner.tagName]);if(log.filter(e=>e[0]==='pickChat').length===1) return undefined;
      pickedCallback={picked,cancelled};return()=>log.push('stop');},
  });
  const expected=await compareView(props,[
    ['pick unavailable',click('button[aria-pressed]')],['pick again',click('button[aria-pressed]')],
    ['no match',async({dispatch,log})=>dispatch(()=>log.push(['picked',pickedCallback.picked({nodeKey:'x'})]))],
    ['cancelled',async({dispatch})=>dispatch(()=>pickedCallback.cancelled())],
  ]);
  expect(expected.at(-1).log.filter(entry=>entry[0]==='pickChat')).toEqual([['pickChat','BUTTON'],['pickChat','BUTTON']]);
});

// --- register.js (client index.ts + views/index.ts) ---
import * as originalPlugin from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/src/client/index.ts';
import * as plugin from '../../../app/src/experimental/session-inspector/register.js';
import {fakePluginContext} from './session-inspector-helpers.js';

it('register.js keeps the original inject list, effect labels, tab and slot registration',()=>{
  expect(plugin.inject).toEqual(originalPlugin.inject);
  expect(plugin.name).toBe('@deepseek-ai/dsh-experimental-session-inspector');
  const expected=fakePluginContext(),actual=fakePluginContext();
  originalPlugin.apply(expected.ctx);plugin.apply(actual.ctx);
  expect(actual.calls).toEqual(expected.calls);
  expect(actual.slot.component).toBe(SessionInspectorView);
});

// --- Session log over durable Assistant streams (session-log.client.spec.ts shapes) ---
import {MutableSessionEventSource} from '../../../../dsh-rust-port-checks/original-841f76d/packages/api/session-controller/src/client/contract/events.ts';
import {SessionLogModel as OriginalSessionLogModel} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/session-inspector/src/client/views/session-log/model.ts';
import {expandAssistantStream as originalExpand} from '../../../../dsh-rust-port-checks/original-841f76d/packages/llm/llm/src/assistant-stream.ts';
import {expandAssistantStream} from '../../../app/src/experimental/session-inspector/assistant-stream.js';

const durableHistory=()=>[
  {type:'event',event:{type:'turn/start',seq:1,time:1,data:{turn:1}}},
  {type:'event',event:{type:'assistant/attempt',seq:2,time:20,data:{turn:1,step:1,stream:[
    {type:'chunk',time:10,chunk:{type:'block-start',index:0,blockType:'reasoning'}},
    {type:'reasoning-chunks',index:0,time0:11,dt:[1,2],texts:['th','in','k']},
    {type:'chunk',time:15,chunk:{type:'block-end',index:0,block:{type:'reasoning',text:'think'}}},
    {type:'chunk',time:16,chunk:{type:'finish',reason:'error'}},
  ]}}},
  {type:'event',event:{type:'assistant/message',seq:3,time:40,data:{turn:1,step:1,stream:[
    {type:'chunk',time:30,chunk:{type:'block-start',index:0,blockType:'text'}},
    {type:'text-chunks',index:0,time0:31,dt:[2],texts:['Hel','lo']},
    {type:'chunk',time:34,chunk:{type:'block-end',index:0,block:{type:'text',text:'Hello'}}},
    {type:'chunk',time:35,chunk:{type:'block-start',index:1,blockType:'tool-call'}},
    {type:'tool-call-chunks',index:1,time0:36,dt:[1],id:'call-1',name:'read',args:['{"pa','th":"a"}']},
    {type:'tool-call-chunks',index:1,time0:38,dt:[],id:'call-1',args:['']},
    {type:'chunk',time:39,chunk:{type:'finish',reason:'tool-calls'}},
  ]}}},
  {type:'event',event:{type:'turn/end',seq:4,time:50,data:{turn:1}}},
];
const outcome=(fn,value)=>{try{return {ok:fn(value)};}catch(error){return {error:`${error.name}: ${error.message}`};}};
const logRows=model=>model.getSnapshot().map(row=>({...row,record:model.row(row.key)?.getSnapshot()}));

it('expandAssistantStream matches the original for valid and invalid durable streams',()=>{
  const streams=[...durableHistory().filter(e=>e.event.data.stream).map(e=>e.event.data.stream),
    [{type:'text-chunks',index:0,time0:1,dt:[1],texts:['a']}],[{type:'text-chunks',index:-1,time0:1,dt:[],texts:['a']}],
    [{type:'tool-call-chunks',index:0,time0:1,dt:[],id:'',args:['a']}],[{type:'chunk',time:1.5,chunk:{}}],
    [{type:'chunk',time:1,chunk:{value:()=>1}}],[{type:'mystery'}],[null],[{type:'reasoning-chunks',index:0,time0:1,dt:[],texts:[],extra:1}]];
  for(const stream of streams) expect(outcome(expandAssistantStream,stream)).toEqual(outcome(originalExpand,stream));
});

it('register.js opens the Session log tab over durable assistant/message and assistant/attempt history like the original model',()=>{
  const source=new MutableSessionEventSource();
  source.replace(durableHistory(),false);
  const f=fakePluginContext();
  Object.assign(f.ctx,{
    sessions:{binding:id=>id==='s'?{eventSource:source,session:{loadOlder:async()=>{}}}:undefined},
    uiConversation:{binding:()=>({snapshot:store({views:{get:()=>undefined,grouped:()=>undefined}})})},
    uiSession:{adapter:{current:store({key:'s'})}},
  });
  plugin.apply(f.ctx);
  const sources=f.slot.options.inject('s');
  const ported={getSnapshot:sources.hooks.logRows.getSnapshot,row:sources.keyedHooks.logRecord};
  const stop=sources.hooks.logRows.subscribe(()=>{});
  const original=new OriginalSessionLogModel(source);
  const stopOriginal=original.subscribe(()=>{});
  try {
    const expected=logRows(original);
    expect(logRows(ported)).toEqual(expected);
    expect(expected.map(row=>row.record?.type)).toEqual(expect.arrayContaining(['assistant/attempt','assistant/message','text-delta','tool-call-delta','reasoning-delta']));
    expect(sources.recordType('event:3','session-log')).toBe('assistant/message');
  } finally { stop(); stopOriginal(); }
});
