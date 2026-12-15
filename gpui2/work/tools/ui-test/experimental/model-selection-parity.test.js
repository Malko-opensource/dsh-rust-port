// Parity: the original ModelSelect (packages/client/ui-model-selection/src/client/ModelSelect.tsx, React) vs the Svelte
// port app/src/model-selection/ModelSelect.svelte. Replays every case of the original model-select.client.spec.tsx (61,
// it.each rows counted) and model-menu-pane.client.spec.tsx (7) with one directory store per side, and compares
// normalized DOM (portals included) plus a log of each step's outcome (dispatch result, focused element, select/load
// calls); a few of the spec's own assertions are then checked on the port's record.
// Slots: the React side's renderSlot renders the anchors the product dispatcher emits for the seat's three child slots
// (app/src/slot-dispatch.js selectSlot, as the original scoped-slots.tsx: an inline span for the label, a div for the
// options list, unowned while it has items, and its items, a div for the keyed pane); the Svelte side runs the product dispatcher itself (boundRenderSlot over a fixture host). The
// occupants are the specs' probes (model-selection/*.svelte and the React elements below). Portal: the specs' default
// responsiveHooks portal renders in place (InlinePortal); the anchoring case uses each side's document portal.
import {afterEach,beforeEach,expect,it,onTestFinished,vi} from 'vitest';
import {flushSync} from 'svelte';
import {both,loadReact,normalize,stableIds} from './experimental-ui-kit.js';
import {mountComponent} from '../mount.svelte.js';
import {makeTranslate} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/translate.ts';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {en,zh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-model-selection/src/client/locales.ts';
import {ModelSelect as OriginalSelect} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-model-selection/src/client/ModelSelect.tsx';
import {createDocumentPortal as originalDocumentPortal} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-renderer/src/client/document-portal.tsx';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/index.ts';
import {boundRenderSlot} from '../../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../../app/src/slot-elements.js';
import {createDocumentPortal} from '../../../app/src/renderer-host.js';
import ModelSelect from '../../../app/src/model-selection/ModelSelect.svelte';
import InlinePortal from './model-selection/InlinePortal.svelte';
import OptionsProbe from './model-selection/OptionsProbe.svelte';
import PaneProbe from './model-selection/PaneProbe.svelte';
import LabelProbe from './model-selection/LabelProbe.svelte';
import {probe} from './model-selection/probes.js';

const MODULE='@deepseek-ai/dsh-client-ui-model-selection';
const LABEL='conversation.input.model.label',OPTIONS='conversation.input.model.options',PANE='conversation.input.model.pane';
const zhT=makeTranslate(zh,commonZh);
let scrolled;
beforeEach(()=>{scrolled=[];Element.prototype.scrollIntoView=function(options){scrolled.push([this.textContent,options]);};
  probe.autoFocus=true;probe.extra=false;probe.change=()=>{};});
afterEach(()=>{vi.restoreAllMocks();document.body.replaceChildren();});
// MenuSurface's and the trigger's anchor names embed a generated id (React useId, Svelte $props.id()) in a style
// custom property, which the kit's id renaming does not reach; that is the only normalization beyond the kit's.
const anchorIds=records=>JSON.parse(JSON.stringify(records).replace(/--dsh-(menu|model)-(?:_r_[0-9a-z]+_|c\d+)/g,'--dsh-$1-<id>'));
const same=([expected,actual])=>{expect(anchorIds(actual)).toEqual(anchorIds(expected));return actual;};

const reasoning={efforts:[{id:'off',name:'Off'},{id:'high',name:'High'},{id:'max',name:'Max',description:'Largest budget'}],defaultEffort:'high'};
function state(overrides={}) {
  return {current:{provider:'deepseek-official',model:'deepseek-v4-flash'},routable:true,
    groups:[{id:'deepseek-official',name:'DeepSeek',models:[{id:'deepseek-v4-flash',name:'DeepSeek-V4-Flash',description:'Fast catalog description',reasoning}]}],
    failures:[],status:'ready',pending:null,error:null,...overrides};
}
function modelGroups(count) {
  const group=state().groups[0];
  return [{...group,models:[...group.models,...Array.from({length:Math.max(0,count-1)},(_,index)=>({id:`model-${index+2}`,name:`Model ${index+2}`}))].slice(0,count)}];
}
const resolveText=text=>typeof text==='string'?text:text.en;

// ---- the slot fixture ------------------------------------------------------------------------------------------------
const SPECS={[LABEL]:{kind:'single',scope:'session',inline:true},[OPTIONS]:{kind:'list',scope:'session'},[PANE]:{kind:'keyed',scope:'session'}};
/** Occupants per slot: {label?: true, options?: true, pane?: true}. */
function svelteSlots(occupied,log) {
  const entries={
    [LABEL]:occupied.label?[{module:'probe',options:{id:'label'},component:LabelProbe}]:[],
    [OPTIONS]:occupied.options?[{module:'probe',options:{id:'options'},component:OptionsProbe}]:[],
    [PANE]:occupied.pane?[{module:'probe',options:{key:'fixture'},component:PaneProbe}]:[],
  };
  const standard={props:{},hooks:{},keyedHooks:{}};
  const host={root:{getSnapshot:()=>standard,subscribe:()=>()=>{}},storeOf:()=>undefined,specOf:key=>SPECS[key],
    getVersion:()=>0,isLive:()=>true,entriesOf:key=>entries[key],entriesOfSlot:key=>entries[key],subscribe:()=>()=>{},
    reportEntryError:(_key,_entry,error)=>{throw error;}};
  const render=boundRenderSlot(host,{module:MODULE,children:SPECS});
  return {renderSlot:(name,owner,opts)=>{log.push(['renderSlot',name]);return render(name,owner,opts);},
    context:()=>new Map([[slotEnvironment,{host,binding:{...standard,key:'s1'}}]])};
}
function reactSlots(occupied,log,React) {
  const h=React.createElement;
  const anchor=(tag,module,key,children)=>h(tag,{'data-plugin':module,'data-slot':key,style:{display:'contents'}},children);
  const Label=({provider,model,placement,selected})=>h('span',{'data-testid':`${placement}-${provider.id}`,'data-selected':selected,title:provider.name},`${provider.id}: ${model.name}`);
  const Options=({locked,openPane,dismiss})=>{probe.dismiss=()=>dismiss();return h(React.Fragment,null,
    h('button',{type:'button',role:'menuitem','data-model-menu-pane':'fixture',disabled:locked,onClick:()=>{openPane({key:'fixture',title:'Fixture settings'});}},'Fixture settings'),
    probe.extra?h(React.Fragment,null,h('div',{tabIndex:0,'data-testid':'tabbable'},h('span',null,'Tabbable option')),h('a',{href:'#fixture'},'Fixture link'),h('span',null,'Plain option text')):null);};
  const Pane=({locked})=>h(React.Fragment,null,h('button',{type:'button',role:'switch','aria-checked':'false',disabled:locked,autoFocus:probe.autoFocus,onClick:()=>{probe.change();}},'Fixture setting'),h('p',null,'Fixture explanation'));
  return (name,owner,opts)=>{
    log.push(['renderSlot',name]);
    if(name===LABEL) return occupied.label?anchor('span','probe',name,h(Label,owner)):anchor('span',MODULE,name,opts?.fallback);
    if(name===OPTIONS) return occupied.options
      ?anchor('div',undefined,name,[h('div',{key:'eoptions','data-plugin':'probe','data-slot-item':'',style:{display:'contents'}},h(Options,owner))])
      :anchor('div',MODULE,name,opts?.fallback);
    if(name===PANE) return occupied.pane && opts?.entryKey==='fixture'?anchor('div','probe',name,h(Pane,owner)):anchor('div',MODULE,name,opts?.fallback);
    throw new Error('unexpected slot '+name);
  };
}

// ---- one scenario on both sides --------------------------------------------------------------------------------------
/** The current framework run's directory store and spies. */
let dir;
let calls;
/**
 * @param o - {state, select(selection, dir) => result, mobile, portal: 'inline'|'document', available, locked, t,
 *   resolveText, slots: {label, options, pane}}
 */
function scenario(o={}) {
  const svelteSide={};
  const props=(framework,log,React)=>{
    scrolled=[];
    dir=createSnapshotStore(o.state??state());
    calls=[];
    const select=selection=>{log.push(['select',selection]);calls.push(selection);
      return Promise.resolve(o.select?o.select(selection,dir):{ok:true,value:undefined});};
    const load=()=>{log.push(['load']);};
    const common={locked:o.locked??false,available:o.available??true,directory:dir,load,select,
      resolveText:o.resolveText??resolveText,t:o.t??zhT,useMobile:()=>o.mobile??false};
    if(framework==='react') {
      const portal=o.portal==='document'?originalDocumentPortal(document):({children})=>children;
      return {...common,useDocumentPortal:()=>portal,renderSlot:reactSlots(o.slots??{},log,React)};
    }
    const slots=svelteSlots(o.slots??{},log);
    svelteSide.context=slots.context;
    const portal=o.portal==='document'?createDocumentPortal(document):InlinePortal;
    return {...common,useDocumentPortal:()=>portal,renderSlot:slots.renderSlot};
  };
  return {props,options:{svelte:{context:()=>svelteSide.context()}}};
}
async function run(o,steps) {
  const {props,options}=scenario(o);
  // renderSlot calls are framework-paced (React calls on every render); they are compared as the set of slots asked.
  const [expected,actual]=await both(OriginalSelect,ModelSelect,props,steps,options);
  const slotsAsked=record=>record.map(r=>({...r,log:r.log.filter(e=>e[0]!=='renderSlot'),asked:[...new Set(r.log.filter(e=>e[0]==='renderSlot').map(e=>e[1]))].sort()}));
  return same([slotsAsked(expected),slotsAsked(actual)]);
}

// ---- queries and steps -----------------------------------------------------------------------------------------------
const nameOf=element=>{
  const label=element.getAttribute('aria-label');
  if(label!==null) return label;
  const by=element.getAttribute('aria-labelledby');
  if(by!==null) return by.split(/\s+/).map(id=>element.ownerDocument.getElementById(id)?.textContent??'').join(' ');
  return element.textContent;
};
const roleOf=element=>element.getAttribute('role')??(element.tagName==='BUTTON'?'button':element.tagName==='A' && element.hasAttribute('href')?'link':'');
const matches=(element,name)=>name===undefined || (name instanceof RegExp?name.test(nameOf(element)):nameOf(element)===name);
const all=(role,name,root=document.body)=>[...root.querySelectorAll('*')].filter(e=>roleOf(e)===role && !e.closest('[hidden]') && matches(e,name));
/** A target getter: role + name (+ index), a selector, `document.body`, or the focused element. */
const R=(role,name,n=0)=>()=>{const found=all(role,name)[n];if(!found) throw new Error(`no ${role} ${name} [${n}] in ${document.body.innerHTML}`);return found;};
const S=selector=>()=>{const found=document.body.querySelector(selector);if(!found) throw new Error(`no ${selector} in ${document.body.innerHTML}`);return found;};
const TEXT=text=>()=>[...document.body.querySelectorAll('*')].find(e=>[...e.childNodes].some(c=>c.nodeType===3 && c.data===text));
const BODY=()=>document.body;
const FOCUSED=()=>document.activeElement;
const TRIGGER=R('button',/选择模型|当前|Select model|请选择模型|正在加载/);
const focusName=()=>{
  const e=document.activeElement;
  if(!e || e===document.body) return 'body';
  return [e.tagName.toLowerCase(),roleOf(e),nameOf(e)].join(':');
};
/** One step: run `action` inside the framework's dispatch, let timers and microtasks settle, then log its outcome. */
const step=(label,action,{focused=true}={})=>async({dispatch,log,framework})=>{
  let out;
  await dispatch(async()=>{out=action();});
  await dispatch(async()=>{await new Promise(resolve=>setTimeout(resolve,0));await new Promise(resolve=>setTimeout(resolve,0));});
  if(framework==='svelte') flushSync();
  log.push(focused?[label,out===undefined?null:out,focusName()]:[label,out===undefined?null:out]);
};
const fire=(target,type,init={})=>{
  const Kind=type.startsWith('key')?KeyboardEvent:type.startsWith('pointer')?(globalThis.PointerEvent??MouseEvent):type==='blur'||type==='focusout'?FocusEvent:MouseEvent;
  return target.dispatchEvent(new Kind(type,{bubbles:type!=='blur',cancelable:true,...init}));
};
const click=target=>['click',step('click',()=>{target().click();})];
const key=(target,k,init={})=>['key '+k,step('key',()=>fire(target(),'keydown',{key:k,...init}))];
const mouseDown=target=>['mousedown',step('mousedown',()=>fire(target(),'mousedown'))];
const mouseUp=target=>['mouseup',step('mouseup',()=>fire(target(),'mouseup'))];
const mouseMove=target=>['mousemove',step('mousemove',()=>fire(target(),'mousemove'))];
const pointerDown=target=>['pointerdown',step('pointerdown',()=>fire(target(),'pointerdown'))];
// fireEvent.blur of @testing-library/react dispatches blur and then focusout (React's onBlur listens to focusout).
const blur=(target,related=()=>null)=>['blur',step('blur',()=>{const t=target(),r=related();fire(t,'blur',{relatedTarget:r});fire(t,'focusout',{relatedTarget:r});})];
const focus=target=>['focus',step('focus',()=>{target().focus();})];
const change=(target,value)=>['change '+value,step('change',()=>{
  const input=target();
  Object.getOwnPropertyDescriptor(Object.getPrototypeOf(input),'value').set.call(input,value);
  input.dispatchEvent(new Event('input',{bubbles:true}));
  input.dispatchEvent(new Event('change',{bubbles:true}));
})];
const set=(label,update,options)=>[label,step(label,()=>{update(dir);},options)];
const look=(label,read)=>[label,step(label,read)];
const scrolls=look('scrolled',()=>scrolled.splice(0));

// ---- record readers --------------------------------------------------------------------------------------------------
const find=(record,predicate)=>{
  const out=[];
  const walk=node=>{if(!node || typeof node==='string') return;if(predicate(node)) out.push(node);node.children.forEach(walk);};
  [...record.root,...record.portals].forEach(walk);
  return out;
};
const textOf=node=>typeof node==='string'?node:node.children.map(textOf).join('');
const radios=record=>find(record,node=>node.attributes.role==='menuitemradio').map(textOf);
const outcome=(record)=>record.log.at(-1);
const triggerOf=record=>find(record,node=>node.tag==='button' && node.attributes['aria-haspopup']==='menu')[0];

// =====================================================================================================================
// model-select.client.spec.tsx
// =====================================================================================================================
it('label slot: distinguishes identical model names by provider across placements; unoccupied, the names return',async()=>{
  const groups=['trusted','external'].map(id=>({id,name:`${id} gateway`,models:[{id:'same-model',name:'Same model'}]}));
  const walk=[click(TRIGGER),click(R('menuitem',/^模型/)),key(R('menuitemradio',/trusted/),'ArrowDown'),key(FOCUSED,'Tab')];
  const select=(selection,d)=>{d.update(s=>{s.current=selection;});return {ok:true,value:undefined};};
  const r=await run({state:state({groups,current:{provider:'trusted',model:'same-model'}}),select,slots:{label:true,options:true}},walk);
  expect(textOf(triggerOf(r[0]))).toBe('trusted: Same model');
  expect(find(r[2],node=>node.attributes['data-testid']==='option-external')[0].attributes['data-selected']).toBe('false');
  expect(outcome(r[3])[2]).toBe('button:menuitemradio:external: Same model');
  expect(r[4].log).toContainEqual(['select',{provider:'external',model:'same-model'}]);
  expect(textOf(triggerOf(r[4]))).toBe('external: Same model');
  const plain=await run({state:state({groups,current:{provider:'external',model:'same-model'}})},[click(TRIGGER),click(R('menuitem',/^模型/))]);
  expect(textOf(triggerOf(plain[0]))).toBe('Same model');
  expect(radios(plain[2])).toEqual(['Same model','Same model']);
});

it('does not decorate loading or missing selections with a stale provider',async()=>{
  const r=await run({state:state({groups:[],status:'loading'})},[set('ready',d=>d.set(state({groups:[]})))]);
  expect(r[0].asked).toEqual([]);
  expect(r[1].asked).toEqual([]);
  expect(triggerOf(r[1]).attributes['aria-label']).toBe('请选择模型');
});

const BADGE={text:{en:'New',zh:'新'},tone:'info'};
const badged=()=>state({current:{provider:'deepseek-official',model:'deepseek-flash'},
  groups:[{id:'deepseek-official',name:'DeepSeek',models:[{id:'deepseek-flash',name:'DeepSeek-V4.1-Flash',badge:BADGE},{id:'deepseek-v4-pro',name:'DeepSeek-V4-Pro'}]}]});
const chinese=text=>typeof text==='string'?text:text.zh??text.en;
it('places the badge before the trigger name and after names in the menus',async()=>{
  const r=await run({state:badged(),resolveText:chinese},[click(TRIGGER),click(R('menuitem',/^模型/))]);
  expect(textOf(triggerOf(r[0]))).toBe('新 DeepSeek-V4.1-Flash');
  expect(radios(r[2])).toEqual(['DeepSeek-V4.1-Flash 新','DeepSeek-V4-Pro']);
});
it('hands the badge to a label contribution, which replaces the default rendering',async()=>{
  const r=await run({state:badged(),resolveText:chinese,slots:{label:true}},[]);
  expect(textOf(triggerOf(r[0]))).toBe('deepseek-official: DeepSeek-V4.1-Flash');
});

it('renders effort names without descriptions and submits the effort as part of the session selection',async()=>{
  const select=(selection,d)=>{d.set(state({current:selection}));return {ok:true,value:undefined};};
  const r=await run({select},[click(TRIGGER),click(R('menuitem',/推理等级/)),click(R('menuitemradio',/Max/))]);
  expect(radios(r[2])).toEqual(['Off','High','Max']);
  expect(r[3].log).toContainEqual(['select',{provider:'deepseek-official',model:'deepseek-v4-flash',reasoningEffort:'max'}]);
  expect(triggerOf(r[3]).attributes['aria-label']).toBe('选择模型，当前 DeepSeek-V4-Flash，推理等级 Max');
  expect(outcome(r[3])[2]).toMatch(/^button:button:选择模型/);
});
it('offers provider default only when the adapter does not configure a model default',async()=>{
  const r=await run({state:state({groups:[{id:'provider',name:'Provider',models:[{id:'model',name:'Model',reasoning:{efforts:[{id:'standard',name:'Standard'}]}}]}],
    current:{provider:'provider',model:'model'}})},[click(TRIGGER),click(R('menuitem',/推理等级/))]);
  expect(radios(r[2])).toEqual(['Default','Standard']);
});
it('opens model choices without exposing a saved route absent from the catalog',async()=>{
  const r=await run({state:state({current:{provider:'deepseek-official',model:'removed-model'}})},
    [click(TRIGGER),key(R('menuitemradio','DeepSeek-V4-Flash'),'Escape')]);
  expect(radios(r[1])).toEqual(['DeepSeek-V4-Flash']);
  expect(r[2].root[0].children.length).toBe(1);
});
it.each(['model','provider'])('hides the saved id and effort when the selected %s disappears',async(removed)=>{
  const r=await run({state:state({retainedEffort:'High'})},[
    set('remove',d=>d.update(s=>{s.groups=removed==='provider'?[]:s.groups.map(group=>({...group,models:[]}));s.routable=false;})),
    click(TRIGGER),key(TRIGGER,'Tab',{shiftKey:true})]);
  expect(textOf(triggerOf(r[1]))).toBe('请选择模型');
  expect(find(r[2],node=>node.attributes.role==='status').map(textOf)).toEqual([zh['empty.models']]);
  expect(find(r[3],node=>node.attributes['data-model-menu']!==undefined)).toEqual([]);
});
it.each([null,state().current])('shows loading until the catalog and Session projection are both ready (%j)',async(current)=>{
  const r=await run({state:state({current,routable:null,groups:[],status:'loading'})},[set('ready',d=>d.set(state()))]);
  expect(triggerOf(r[0]).attributes['aria-label']).toBe('正在加载模型…');
  expect(triggerOf(r[1]).attributes['aria-label']).toBe('选择模型，当前 DeepSeek-V4-Flash，推理等级 High');
});
it.each([false,true])('announces rejected selections with ownership guidance only for held writers (%s)',async(sessionInUse)=>{
  const groups=[{id:'deepseek-official',name:'DeepSeek',models:[{id:'deepseek-v4-flash',name:'DeepSeek-V4-Flash',reasoning},{id:'deepseek-v4-pro',name:'DeepSeek-V4-Pro'}]}];
  const select=(_selection,d)=>{
    const error=sessionInUse?{code:'session/writer-held',message:'writer held'}:{code:'session/model-unavailable',message:'session already contains images'};
    d.set(state({groups,status:'error',error:'unrelated catalog refresh'}));
    return {ok:false,error};
  };
  const r=await run({state:state({groups}),select},[click(TRIGGER),click(R('menuitem',/模型/)),mouseMove(R('menuitemradio',/DeepSeek-V4-Pro/)),
    click(R('menuitemradio',/DeepSeek-V4-Pro/)),key(TRIGGER,'Tab')]);
  expect(find(r[4],node=>node.attributes.role==='alert').map(textOf)).toEqual([sessionInUse?zh['error.sessionInUse']:'模型操作失败：session/model-unavailable: session already contains images']);
  expect(outcome(r[4])[2]).toMatch(/^button:button:/);
  expect(find(r[4],node=>node.tag==='button' && textOf(node)==='重试')).toEqual([]);
  expect(outcome(r[5])[2]).toBe('button:menuitemradio:DeepSeek-V4-Flash');
});
it('spins on the trigger and the chosen model row until the selection settles, across pane changes',async()=>{
  const groups=[{id:'deepseek-official',name:'DeepSeek',models:[{id:'deepseek-v4-flash',name:'DeepSeek-V4-Flash',reasoning},{id:'deepseek-v4-pro',name:'DeepSeek-V4-Pro'}]}];
  let settle;
  const select=(selection,d)=>{d.set(state({groups,status:'selecting',pending:selection}));
    return new Promise(resolve=>{settle=()=>{d.set(state({groups,current:selection}));resolve({ok:true,value:undefined});};});};
  const spinners=record=>find(record,node=>node.attributes['data-state']==='ongoing').length;
  const r=await run({state:state({groups}),select},[click(TRIGGER),click(R('menuitem',/模型/)),click(R('menuitemradio',/DeepSeek-V4-Pro/)),
    key(TRIGGER,'Escape'),['settle',step('settle',()=>{settle();})]]);
  expect(spinners(r[3])).toBe(2);
  expect(triggerOf(r[3]).attributes['aria-busy']).toBe('true');
  expect(spinners(r[4])).toBe(1);
  expect(spinners(r[5])).toBe(0);
  expect(triggerOf(r[5]).attributes['aria-busy']).toBe('false');
});
it('spins on the chosen effort row only',async()=>{
  const select=(selection,d)=>{d.set(state({status:'selecting',pending:selection}));return new Promise(()=>{});};
  const r=await run({select},[click(TRIGGER),click(R('menuitem',/推理等级/)),click(R('menuitemradio',/Max/))]);
  expect(find(r[3],node=>node.attributes.role==='menuitemradio' && find({root:[node],portals:[]},n=>n.attributes['data-state']==='ongoing').length>0).map(textOf)).toEqual(['Max']);
});
it('anchors the body portal with CSS and closes only on truly-outside mousedown',async()=>{
  const r=await run({portal:'document'},[click(TRIGGER),
    look('anchored',()=>{const menu=all('menu')[0],trigger=TRIGGER();
      return [menu.closest('[data-document-portal]')!==null,trigger.style.getPropertyValue('--dsh-model-anchor')===menu.style.getPropertyValue('--dsh-model-anchor'),menu.style.left,menu.style.top];}),
    mouseDown(R('menu')),mouseDown(TRIGGER),blur(TRIGGER,R('menu')),mouseDown(BODY)]);
  expect(outcome(r[2])[1]).toEqual([true,true,'','']);
  expect(outcome(r[3])[1]).toBe(false);
  expect(outcome(r[4])[1]).toBe(false);
  expect(find(r[5],node=>node.attributes.role==='menu')).toHaveLength(1);
  expect(find(r[6],node=>node.attributes.role==='menu')).toHaveLength(0);
});
it('renders no Agent-bound control for an addressed subagent session',async()=>{
  const r=await run({available:false},[]);
  expect(r[0].root).toEqual([]);
  expect(r[0].log).toEqual([]);
});

// ---- keyboard walk ---------------------------------------------------------------------------------------------------
it.each([1,5])('retains menu keyboard focus on a mobile device with %i models without automatically focusing search',async(count)=>{
  const steps=[click(TRIGGER),key(TRIGGER,'ArrowDown'),key(R('menuitem',/^模型/),'ArrowDown'),key(R('menuitem',/推理等级/),'Tab'),
    key(R('menuitemradio','High'),'ArrowDown'),key(R('menuitemradio',/Max/),'Escape'),key(R('menuitem',/推理等级/),'ArrowUp'),
    key(R('menuitem',/^模型/),'Tab')];
  if(count>4) steps.push(key(R('menuitemradio','DeepSeek-V4-Flash'),'ArrowDown'));
  steps.push(key(FOCUSED,'Escape'),key(FOCUSED,'Escape'));
  const r=await run({mobile:true,state:state({groups:modelGroups(count)})},steps);
  expect(outcome(r[1])[2]).toMatch(/^button:button:/);
  expect(outcome(r[3])[2]).toMatch(/^button:menuitem:推理等级/);
  expect(outcome(r[8])[2]).toBe('button:menuitemradio:DeepSeek-V4-Flash');
  if(count>4) expect(outcome(r[9])[2]).toMatch(/^input:searchbox/);
  expect(r.at(-1).log.filter(e=>e[0]==='select')).toEqual([]);
  expect(outcome(r.at(-1))[2]).toMatch(/^button:button:/);
});
it.each(['model','effort'])('prevents button mousedown defaults in the %s pane without selecting it',async(pane)=>{
  const cell=R('menuitem',pane==='model'?/^模型/:/推理等级/);
  const r=await run({},[click(TRIGGER),mouseDown(()=>cell().firstElementChild),click(cell),
    mouseDown(()=>all('menuitemradio')[0].firstElementChild),mouseUp(R('menu')),key(FOCUSED,'Escape')]);
  expect(outcome(r[2])[1]).toBe(false);
  expect(outcome(r[4])[1]).toBe(false);
  expect(r.at(-1).log.filter(e=>e[0]==='select')).toEqual([]);
  expect(outcome(r[6])[2]).toMatch(pane==='model'?/^button:menuitem:模型/:/^button:menuitem:推理等级/);
});
it('keeps focus and the card open when non-focusable model pane content is pressed',async()=>{
  const r=await run({state:state({groups:modelGroups(5)})},[click(TRIGGER),click(R('menuitem',/^模型/)),
    mouseDown(S('[data-menu-group-heading]')),mouseDown(R('menu')),mouseDown(R('searchbox'))]);
  expect([outcome(r[3])[1],outcome(r[4])[1],outcome(r[5])[1]]).toEqual([false,false,true]);
});
it('keeps presses and search acceptance working on a page of another window',async()=>{
  // The pinned case (model-select.client.spec.tsx:602): a script-isolated plugin runs in its own window while its menu
  // belongs to the page. Each side renders into an iframe page with that page's document portal; the steps use the
  // page's own event constructors, as @testing-library's fireEvent does.
  const sides={};
  for(const framework of ['react','svelte']) sides[framework]=await iframeSide(framework);
  // The original: the heading press keeps its default prevented and ArrowDown + Enter accepts model 2.
  expect(sides.react.outcomes).toEqual([['click',true],['click',true],['mousedown',false],['key',false],['key',false]]);
  expect(sides.react.log).toContainEqual(['select',{provider:'deepseek-official',model:'model-2'}]);
  expect(sides.svelte.outcomes).toEqual(sides.react.outcomes);
  expect(sides.svelte.log).toEqual(sides.react.log);
  expect(anchorIds(sides.svelte.pages)).toEqual(anchorIds(sides.react.pages));
});
async function iframeSide(framework) {
  const frame=document.createElement('iframe');
  document.body.append(frame);
  onTestFinished(()=>{frame.remove();});
  const page=frame.contentDocument,view=page.defaultView;
  expect(view.Element).not.toBe(Element);
  // jsdom implements no scrolling; the page's elements need the same stub as this window's.
  Object.defineProperty(view.Element.prototype,'scrollIntoView',{configurable:true,value(){}});
  const log=[],outcomes=[],pages=[];
  const directory=createSnapshotStore(state({groups:modelGroups(5)}));
  const select=selection=>{log.push(['select',selection]);return Promise.resolve({ok:true,value:undefined});};
  const common={locked:false,available:true,directory,load:()=>{log.push(['load']);},select,resolveText,t:zhT,useMobile:()=>false};
  const container=page.body.appendChild(page.createElement('div'));
  const {React,createRoot,act}=await loadReact();
  let destroy;
  if(framework==='react') {
    const portal=originalDocumentPortal(page);
    const root=createRoot(container);
    act(()=>root.render(React.createElement(OriginalSelect,{...common,useDocumentPortal:()=>portal,renderSlot:reactSlots({},[],React)})));
    destroy=()=>act(()=>root.unmount());
  } else {
    const slots=svelteSlots({},[]);
    const instance=mountComponent(ModelSelect,container,{...common,useDocumentPortal:()=>createDocumentPortal(page),renderSlot:slots.renderSlot},
      slots.context());
    destroy=()=>instance.destroy();
  }
  const settle=async()=>{
    if(framework==='react') await act(async()=>{await new Promise(resolve=>setTimeout(resolve,0));await new Promise(resolve=>setTimeout(resolve,0));});
    else {for(let i=0;i<3;i++){await new Promise(resolve=>setTimeout(resolve,0));flushSync();}}
  };
  const within=(role,name)=>[...page.body.querySelectorAll('*')].find(e=>roleOf(e)===role && matches(e,name));
  const dispatch=async(label,action)=>{
    let out;
    if(framework==='react') act(()=>{out=action();}); else flushSync(()=>{out=action();});
    await settle();
    outcomes.push([label,out]);
    // Known primitive difference (not ModelSelect's): the original MenuSurface appends its backing to this window's
    // document.body (MenuSurface.tsx:34), the product primitive to the surface's own document (popup-dom.svelte.js
    // createBodyPortal). The page is compared without backings.
    pages.push(stableIds([...page.body.childNodes].filter(node=>!node.matches?.('[data-menu-backing]')).map(normalize)));
  };
  const fireIn=(target,type,init={})=>{
    const Kind=type.startsWith('key')?view.KeyboardEvent:view.MouseEvent;
    if(!target) throw new Error(`${framework}: no ${type} target in ${page.body.innerHTML.length} chars of the page`);
    return target.dispatchEvent(new Kind(type,{bubbles:true,cancelable:true,...init}));
  };
  await settle();
  await dispatch('click',()=>fireIn(within('button',/选择模型/),'click'));
  await dispatch('click',()=>fireIn(within('menuitem',/^模型/),'click'));
  await dispatch('mousedown',()=>fireIn(page.querySelector('[data-menu-group-heading]'),'mousedown'));
  await dispatch('key',()=>fireIn(within('searchbox'),'keydown',{key:'ArrowDown'}));
  await dispatch('key',()=>fireIn(within('searchbox'),'keydown',{key:'Enter'}));
  await destroy();
  return {log,outcomes,pages};
}
it('↑↓ walk the rows of the shown pane, wrapping, and stay open',async()=>{
  const r=await run({},[click(TRIGGER),key(R('menuitem',undefined,0),'ArrowDown'),click(R('menuitem',/推理等级/)),
    key(R('menuitemradio','High'),'ArrowDown'),key(R('menuitemradio',/Max/),'ArrowDown'),key(R('menuitemradio','Off'),'ArrowUp')]);
  expect(outcome(r[2])).toEqual(['key',false,expect.stringMatching(/^button:menuitem:模型/)]);
  expect(outcome(r[3])[2]).toBe('button:menuitemradio:High');
  expect([outcome(r[4])[2],outcome(r[5])[2],outcome(r[6])[2]]).toEqual(['button:menuitemradio:Max','button:menuitemradio:Off','button:menuitemradio:Max']);
});
it('Tab settles the focused row like Enter and closes the menu',async()=>{
  const r=await run({},[click(TRIGGER),click(R('menuitem',/推理等级/)),key(R('menuitemradio','High'),'ArrowDown'),key(R('menuitemradio',/Max/),'Tab')]);
  expect(outcome(r[4])[1]).toBe(false);
  expect(r[4].log).toContainEqual(['select',{provider:'deepseek-official',model:'deepseek-v4-flash',reasoningEffort:'max'}]);
  expect(find(r[4],node=>node.attributes['data-model-menu']!==undefined)).toEqual([]);
});
it('Shift+Tab leaves a drilled pane and then closes, like Escape',async()=>{
  const r=await run({},[click(TRIGGER),click(R('menuitem',/推理等级/)),key(R('menuitemradio','Off'),'Tab',{shiftKey:true}),key(R('menuitem',/推理等级/),'Tab',{shiftKey:true})]);
  expect(outcome(r[3])).toEqual(['key',false,expect.stringMatching(/^button:menuitem:推理等级/)]);
  expect(find(r[4],node=>node.attributes.role==='menu')).toEqual([]);
});
it('Tab with the keyboard still on the trigger enters the menu at the value in use',async()=>{
  const r=await run({},[click(TRIGGER),key(TRIGGER,'Tab')]);
  expect(outcome(r[2])).toEqual(['key',false,expect.stringMatching(/^button:menuitem:模型/)]);
});
it('a backward step from outside the list enters at the last row, and a closed menu leaves Tab native',async()=>{
  const r=await run({},[click(TRIGGER),key(R('menuitem',undefined,0),'ArrowUp'),key(TRIGGER,'Escape'),key(TRIGGER,'Tab')]);
  expect(outcome(r[2])).toEqual(['key',false,expect.stringMatching(/^button:menuitem:推理等级/)]);
  expect(outcome(r[4])[1]).toBe(true);
});
it('hands a drilled pane the focus its unmounted cell left behind, on the value in use',async()=>{
  const r=await run({},[click(TRIGGER),click(R('menuitem',/推理等级/)),key(FOCUSED,'ArrowDown')]);
  expect(outcome(r[2])[2]).toBe('button:menuitemradio:High');
  expect(outcome(r[3])[2]).toBe('button:menuitemradio:Max');
});
it('keeps the card navigable when a pane has no rows, and leaves a retry its Tab',async()=>{
  const r=await run({state:state({groups:[],failures:[],status:'error',error:'catalog down'})},[click(TRIGGER),
    mouseDown(R('button','重试')),click(R('button','重试')),focus(R('button','重试')),key(R('button','重试'),'Tab'),key(R('button','重试'),'Escape')]);
  expect(outcome(r[1])[2]).toMatch(/^button:button:/);
  expect(outcome(r[2])[1]).toBe(false);
  expect(r[3].log.filter(e=>e[0]==='load')).toHaveLength(2);
  expect(outcome(r[5])[1]).toBe(true);
  expect(find(r[6],node=>node.attributes['data-model-menu']!==undefined)).toEqual([]);
});
it('focuses the checked model in a small catalog',async()=>{
  const r=await run({},[click(TRIGGER),click(R('menuitem',/^模型/))]);
  expect(outcome(r[2])[2]).toBe('button:menuitemradio:DeepSeek-V4-Flash');
});
it('Escape returns to the root pane with the keyboard on the cell that drilled in',async()=>{
  const r=await run({},[click(TRIGGER),click(R('menuitem',/推理等级/)),key(R('menuitemradio','Off'),'Escape'),key(R('menuitem',/推理等级/),'Escape')]);
  expect(outcome(r[3])[2]).toMatch(/^button:menuitem:推理等级/);
  expect(find(r[4],node=>node.attributes.role==='menu')).toEqual([]);
});
it('Escape from the model list lands back on the model cell',async()=>{
  const r=await run({},[click(TRIGGER),click(R('menuitem',/^模型/)),key(R('menuitemradio',undefined,0),'Escape')]);
  expect(outcome(r[3])[2]).toMatch(/^button:menuitem:模型/);
});
it('focuses the first row when no model is checked in a small catalog',async()=>{
  const r=await run({state:state({current:{provider:'gone',model:'gone'}})},[click(TRIGGER)]);
  expect(find(r[1],node=>node.attributes.role==='menuitemradio').map(node=>node.attributes['aria-checked'])).toEqual(['false']);
  expect(outcome(r[1])[2]).toBe('button:menuitemradio:DeepSeek-V4-Flash');
});

// ---- catalog size ----------------------------------------------------------------------------------------------------
it.each([0,1,4,5])('shows search only above four models (%i models)',async(count)=>{
  const current={provider:'deepseek-official',model:count>1?'model-2':'deepseek-v4-flash'};
  const steps=[click(TRIGGER)];
  if(count>0) steps.push(click(R('menuitem',/^模型/)));
  const r=await run({state:state({groups:modelGroups(count),current})},steps);
  const last=r.at(-1);
  expect(radios(last)).toHaveLength(count);
  if(count>4) expect(outcome(last)[2]).toMatch(/^input:searchbox/);
  else expect(outcome(last)[2]).toMatch(count===0?/^button:button:/:count>1?/^button:menuitemradio:Model 2/:/^button:menuitemradio:DeepSeek-V4-Flash/);
  expect(find(last,node=>node.attributes.role==='menuitemradio').every(node=>node.attributes.tabindex===(count>4?'-1':'0'))).toBe(true);
  if(count===0) expect(find(last,node=>node.attributes.role==='status').map(textOf)).toEqual([zh['empty.models']]);
});
it.each([0,1,4,5])('opens an unselected %i-model catalog on search or its first row',async(count)=>{
  const r=await run({state:state({groups:modelGroups(count),current:null})},[click(TRIGGER)]);
  expect(radios(r[1])).toHaveLength(count);
  expect(outcome(r[1])[2]).toMatch(count>4?/^input:searchbox/:count===0?/^button:button:/:/^button:menuitemradio:DeepSeek-V4-Flash/);
});
it.each([true,false])('clears search and restores focus across 5 → 4 → 5 models (checked: %s)',async(checked)=>{
  const current={provider:'deepseek-official',model:checked?'model-3':'removed'};
  const steps=[click(TRIGGER)];
  if(checked) steps.push(click(R('menuitem',/^模型/)));
  steps.push(change(R('searchbox'),'Model 5'),set('four',d=>d.set(state({groups:modelGroups(4),current}))),set('five',d=>d.set(state({groups:modelGroups(5),current}))));
  const r=await run({state:state({groups:modelGroups(5),current})},steps);
  const [typed,four,five]=r.slice(-3);
  expect(radios(typed)).toHaveLength(1);
  expect(outcome(typed)[2]).toMatch(/^input:searchbox/);
  expect(find(four,node=>node.attributes.role==='searchbox')).toEqual([]);
  expect(outcome(four)[2]).toBe(checked?'button:menuitemradio:Model 3':'button:menuitemradio:DeepSeek-V4-Flash');
  expect(find(five,node=>node.attributes.role==='searchbox')[0].attributes.value).toBe('');
  expect(outcome(five)[2]).toMatch(/^input:searchbox/);
});
it('moves actual row focus with arrows, leaves Enter native, and selects with Tab in a small catalog',async()=>{
  const r=await run({state:state({groups:modelGroups(4),current:{provider:'deepseek-official',model:'model-2'}})},[click(TRIGGER),click(R('menuitem',/^模型/)),
    key(FOCUSED,'ArrowDown'),key(FOCUSED,'ArrowDown'),key(FOCUSED,'ArrowDown'),key(FOCUSED,'ArrowUp'),key(FOCUSED,'ArrowUp'),
    key(FOCUSED,'Enter'),key(FOCUSED,'ArrowLeft'),key(FOCUSED,'Tab')]);
  expect(r.slice(3,8).map(record=>outcome(record)[2])).toEqual(['Model 3','Model 4','DeepSeek-V4-Flash','Model 4','Model 3'].map(name=>'button:menuitemradio:'+name));
  expect([outcome(r[8])[1],outcome(r[9])[1],outcome(r[10])[1]]).toEqual([true,true,false]);
  expect(r[10].log).toContainEqual(['select',{provider:'deepseek-official',model:'model-3'}]);
  expect(triggerOf(r[10]).attributes['data-selection-focus']).toBe('');
});
it('keeps Tab selection available after hovering a small-catalog row',async()=>{
  const r=await run({state:state({groups:modelGroups(4)})},[click(TRIGGER),click(R('menuitem',/^模型/)),mouseMove(R('menuitemradio','Model 3')),key(R('menuitemradio','Model 3'),'Tab')]);
  expect(outcome(r[3])[2]).toBe('button:menuitemradio:Model 3');
  expect(outcome(r[4])[1]).toBe(false);
  expect(r[4].log).toContainEqual(['select',{provider:'deepseek-official',model:'model-3'}]);
});
it.each(['Escape','Tab'])('leaves a small model pane with %s and returns to its root cell',async(k)=>{
  const r=await run({state:state({groups:modelGroups(4)})},[click(TRIGGER),click(R('menuitem',/^模型/)),
    key(R('menuitemradio',undefined,0),k,{shiftKey:k==='Tab'}),key(R('menuitem',/^模型/),k,{shiftKey:k==='Tab'})]);
  expect(outcome(r[3])).toEqual(['key',false,expect.stringMatching(/^button:menuitem:模型/)]);
  expect(find(r[4],node=>node.attributes.role==='menu')).toEqual([]);
});

// ---- search ----------------------------------------------------------------------------------------------------------
it('clears search when reopening an unselected large catalog',async()=>{
  const r=await run({state:state({groups:modelGroups(5),current:null})},[click(TRIGGER),change(R('searchbox'),'zzzz'),key(R('searchbox'),'Escape'),click(TRIGGER)]);
  expect(outcome(r[1])[2]).toMatch(/^input:searchbox/);
  expect(find(r[4],node=>node.attributes.role==='searchbox')[0].attributes.value).toBe('');
  expect(radios(r[4])).toHaveLength(5);
});
it('hides empty provider headings and announces an empty catalog',async()=>{
  const r=await run({state:state({groups:[...state().groups,{id:'empty',name:'Empty Provider',models:[]}]})},
    [click(TRIGGER),click(R('menuitem',/模型/)),set('empty',d=>d.set(state({groups:[]})))]);
  expect(find(r[2],node=>node.attributes['data-menu-group']!==undefined)).toHaveLength(1);
  expect(find(r[3],node=>node.attributes.role==='status').map(textOf)).toEqual([zh['empty.models']]);
});
it.each(['Enter','Tab'])('returns focus silently after %s accepts the current model, without suppressing later focus',async(k)=>{
  const outside=()=>{let button=document.getElementById('outside');if(!button){button=document.createElement('button');button.id='outside';button.textContent='Outside';document.body.prepend(button);}return button;};
  const r=await run({state:state({groups:modelGroups(5)})},[look('outside',()=>{outside();}),click(TRIGGER),click(R('menuitem',/模型/)),key(R('searchbox'),k),
    focus(outside),focus(TRIGGER)]);
  expect(outcome(r[4])[2]).toMatch(/^button:button:/);
  expect(triggerOf(r[4]).attributes['data-selection-focus']).toBe('');
  expect(r[4].log.filter(e=>e[0]==='select')).toEqual([]);
  expect(triggerOf(r[5]).attributes['data-selection-focus']).toBeUndefined();
  expect(triggerOf(r[6]).attributes['data-selection-focus']).toBeUndefined();
});
it.each(['Enter','Tab'])('keeps typing focus while arrows wrap across groups and %s accepts the highlight',async(k)=>{
  const groups=[{id:'deepseek-official',name:'DeepSeek',models:[{id:'alpha',name:'Alpha'},{id:'beta',name:'Beta'}]},
    {id:'other',name:'Other',models:[{id:'delta',name:'Delta'},{id:'epsilon',name:'Epsilon'},{id:'gamma',name:'Gamma'}]}];
  const search=R('searchbox');
  const r=await run({state:state({current:{provider:'deepseek-official',model:'beta'},groups})},[click(TRIGGER),click(R('menuitem',/模型/)),
    key(search,'ArrowDown'),key(search,'ArrowDown'),key(search,'ArrowDown'),key(search,'ArrowDown'),key(search,'ArrowUp'),scrolls,
    key(search,'ArrowLeft'),key(search,'ArrowRight'),key(search,'ArrowDown',{isComposing:true}),change(search,'alp'),change(search,'zzzz'),
    key(search,'Enter'),key(search,'Tab'),click(R('button','清除搜索')),mouseMove(R('menuitemradio','Gamma')),key(search,k)]);
  const active=record=>find(record,node=>node.attributes.role==='searchbox')[0]?.attributes['aria-activedescendant'];
  const idOf=(record,name)=>find(record,node=>node.attributes.role==='menuitemradio' && textOf(node)===name)[0].attributes.id;
  expect(active(r[2])).toBe(idOf(r[2],'Beta'));
  expect([3,4,5,6,7].map(i=>active(r[i]))).toEqual(['Delta','Epsilon','Gamma','Alpha','Gamma'].map((name,i)=>idOf(r[i+3],name)));
  expect(outcome(r[8])[1].at(-1)).toEqual(['Gamma',{block:'nearest'}]);
  expect([outcome(r[9])[1],outcome(r[10])[1]]).toEqual([true,true]);
  expect(active(r[11])).toBe(idOf(r[11],'Gamma'));
  expect(active(r[12])).toBe(idOf(r[12],'Alpha'));
  expect(active(r[13])).toBeUndefined();
  expect(r[14].log.filter(e=>e[0]==='select')).toEqual([]);
  expect(outcome(r[15])[1]).toBe(true);
  expect(r[18].log).toContainEqual(['select',{provider:'other',model:'gamma'}]);
  expect(outcome(r[18])[2]).toMatch(/^button:button:/);
  expect(triggerOf(r[18]).attributes['data-selection-focus']).toBe('');
});
it('filters model names fuzzily, hides empty groups, clears on reopening, and selects a result',async()=>{
  const search=R('searchbox');
  const r=await run({state:state({groups:[...modelGroups(4),{id:'other',name:'Other',models:[{id:'gemini',name:'Gemini Flash'}]}]})},[click(TRIGGER),
    click(R('menuitem',/模型/)),key(search,'ArrowDown',{isComposing:true}),change(search,'  GMFL  '),change(search,'zzzz'),key(search,'ArrowDown'),
    click(R('button','清除搜索')),change(search,'gmfl'),key(search,'Escape'),click(R('menuitem',/模型/)),change(search,'gmfl'),key(search,'ArrowDown'),key(search,'Tab')]);
  expect(outcome(r[3])[1]).toBe(true);
  expect(radios(r[4])).toEqual(['Gemini Flash']);
  expect(find(r[5],node=>node.attributes.role==='status').map(textOf)).toEqual(['没有匹配的模型。']);
  expect(outcome(r[6])[1]).toBe(false);
  expect(radios(r[7])).toHaveLength(5);
  expect(find(r[10],node=>node.attributes.role==='searchbox')[0].attributes.value).toBe('');
  expect(r[13].log).toContainEqual(['select',{provider:'other',model:'gemini'}]);
  expect(find(r[13],node=>node.attributes.role==='menu')).toEqual([]);
});

it('hides the inherited effort until a listed model is selected',async()=>{
  const r=await run({state:state({current:null,routable:false,retainedEffort:'High'})},[click(TRIGGER),key(R('menuitemradio','DeepSeek-V4-Flash'),'Escape'),click(TRIGGER)]);
  expect(textOf(triggerOf(r[0]))).toBe('请选择模型');
  expect(triggerOf(r[0]).attributes.disabled).toBeUndefined();
  expect(outcome(r[1])[2]).toBe('button:menuitemradio:DeepSeek-V4-Flash');
  expect(find(r[2],node=>node.attributes.role==='menu')).toEqual([]);
  expect(outcome(r[3])[2]).toBe('button:menuitemradio:DeepSeek-V4-Flash');
});
it('places account and official models before third-party models',async()=>{
  const groups=['custom','deepseek-official','deepseek-account','another'].map(id=>({id,name:id,models:[1,2].map(index=>({id:`${id}-${index}`,name:`${id}-${index}`}))}));
  const r=await run({state:state({current:null,groups})},[click(TRIGGER)]);
  expect(radios(r[1])).toEqual(['deepseek-account-1','deepseek-account-2','deepseek-official-1','deepseek-official-2','custom-1','custom-2','another-1','another-2']);
});
it.each([['en',en],['zh',zh]])('localizes the account group while preserving external names (%s)',async(_name,copy)=>{
  const groups=['deepseek-account','custom'].map(id=>({id,name:id==='deepseek-account'?'DeepSeek Account':'My Gateway',models:[{id:'model',name:'Model'}]}));
  const r=await run({state:state({current:null,groups}),t:k=>k in copy?copy[k]:k},[click(R('button',copy['trigger.selectAria']))]);
  expect(find(r[1],node=>node.attributes['data-menu-group-heading']!==undefined).map(textOf)).toEqual([copy['provider.account'],'My Gateway']);
});
it('restores the account model name after login without changing the saved route',async()=>{
  const groups=[{id:'deepseek-account',name:'DeepSeek Account',models:[{id:'deepseek-flash',name:'DeepSeek Flash',reasoning}]}];
  const selected={provider:'deepseek-account',model:'deepseek-flash',reasoningEffort:'high'};
  const r=await run({state:state({current:selected,groups,retainedEffort:'High'})},[set('logout',d=>d.update(s=>{s.groups=[];s.routable=false;})),
    set('login',d=>d.update(s=>{s.groups=groups;s.routable=true;}))]);
  expect([r[0],r[1],r[2]].map(record=>textOf(triggerOf(record)))).toEqual(['DeepSeek FlashHigh','请选择模型','DeepSeek FlashHigh']);
});
it('dismisses contributed options with focus on the trigger before opening another overlay',async()=>{
  // The spec reads the owner from its renderSlot spy; here the options probe hands its owner's dismiss over (probe.dismiss).
  const r=await run({slots:{options:true}},[click(TRIGGER),
    ['dismiss',step('dismiss',()=>{all('menuitem')[0].focus();probe.dismiss();return focusName();})]]);
  expect(outcome(r[2])[1]).toMatch(/^button:button:/);
  expect(find(r[2],node=>node.attributes.role==='menu')).toEqual([]);
});

// =====================================================================================================================
// model-menu-pane.client.spec.tsx
// =====================================================================================================================
const fixture=()=>({state:state({current:{provider:'fixture',model:'fixture'},
  groups:[{id:'fixture',name:'Fixture',models:[{id:'fixture',name:'Fixture'}]}]}),t:makeTranslate(en),slots:{options:true,pane:true}});
const OPEN=click(R('button',/^Select model/));
it('menu pane: dispatches a keyed page and returns focus to its invoking summary on Escape',async()=>{
  const r=await run(fixture(),[OPEN,click(R('menuitem','Fixture settings')),blur(R('switch')),mouseDown(TEXT('Fixture explanation')),
    key(R('switch'),'Escape'),key(FOCUSED,'Escape')]);
  expect(outcome(r[2])[2]).toBe('button:switch:Fixture setting');
  expect(find(r[2],node=>node.attributes.role==='group' && node.attributes['aria-label']==='Fixture settings')).toHaveLength(1);
  expect(outcome(r[4])[1]).toBe(true);
  expect(outcome(r[5])[2]).toBe('button:menuitem:Fixture settings');
  expect(triggerOf(r[6]).attributes['aria-expanded']).toBe('false');
});
it('menu pane: keeps focus on the page surface when the page places none, so Escape still returns',async()=>{
  probe.autoFocus=false;
  const r=await run(fixture(),[OPEN,click(R('menuitem','Fixture settings')),key(R('group','Fixture settings'),'Escape')]);
  expect(outcome(r[2])[2]).toBe('div:group:Fixture settings');
  expect(outcome(r[3])[2]).toBe('button:menuitem:Fixture settings');
});
it('menu pane: closes a detail pane on an outside touch press that dispatches no mousedown',async()=>{
  const r=await run(fixture(),[OPEN,click(R('menuitem','Fixture settings')),blur(R('switch')),pointerDown(TEXT('Fixture explanation')),pointerDown(BODY)]);
  expect(triggerOf(r[4]).attributes['aria-expanded']).toBe('true');
  expect(triggerOf(r[5]).attributes['aria-expanded']).toBe('false');
});
it.each([false,true])('menu pane: closes a detail pane on Tab without changing its setting (shift: %s)',async(shiftKey)=>{
  const changed=[];
  probe.change=()=>changed.push(1);
  const r=await run(fixture(),[OPEN,click(R('menuitem','Fixture settings')),key(R('switch'),'Tab',{shiftKey})]);
  expect(triggerOf(r[3]).attributes['aria-expanded']).toBe('false');
  expect(outcome(r[3])[2]).toMatch(/^button:button:Select model/);
  expect(changed).toEqual([]);
});
it('menu pane: keeps the default press on focusable plugin options that are not buttons',async()=>{
  probe.extra=true;
  const r=await run(fixture(),[OPEN,mouseDown(TEXT('Tabbable option')),mouseDown(R('link','Fixture link')),mouseDown(TEXT('Plain option text')),
    focus(S('[data-testid="tabbable"]'))]);
  expect([outcome(r[2])[1],outcome(r[3])[1],outcome(r[4])[1]]).toEqual([true,true,false]);
  expect(outcome(r[5])[2]).toBe('div::Tabbable option');
  expect(triggerOf(r[5]).attributes['aria-expanded']).toBe('true');
});
it('menu pane: keeps the baseline model-save lock on both summary and detail controls',async()=>{
  const r=await run(fixture(),[OPEN,set('pending',d=>d.update(s=>{s.pending={provider:'fixture',model:'fixture'};})),
    set('settled',d=>d.update(s=>{s.pending=null;})),click(R('menuitem','Fixture settings')),
    // Whether jsdom's focus fixup has dropped focus from the switch it just disabled varies by run on either side
    // (the spec asserts only the disabled state), so this step does not log focus.
    set('pending',d=>d.update(s=>{s.pending={provider:'fixture',model:'fixture'};}),{focused:false})]);
  expect(find(r[2],node=>node.attributes['data-model-menu-pane']==='fixture')[0].attributes.disabled).toBe('');
  expect(find(r[5],node=>node.attributes.role==='switch')[0].attributes.disabled).toBe('');
});
