// Parity: the original PopupSelectView (packages/client/ui-commands/src/client/PopupSelectView.tsx, React) vs the
// Svelte port app/src/commands/PopupSelectView.svelte. Replays every case of the original popup-view.client.spec.tsx
// (27, the device table included) with one PopupSelectController per side: the React view drives the ORIGINAL
// controller (popup.ts), the Svelte view the product port (app/src/commands/popup.js, itself replayed against the
// original popup spec), so a controller regression shows as a record difference; it compares normalized DOM (portals included) plus a log of the
// controller callbacks, prevented defaults and focus after each step; the spec's own assertions are then checked on
// the port's record.
import {afterEach,beforeEach,expect,it,onTestFinished,vi} from 'vitest';
import {both,typeInto} from './experimental-ui-kit.js';
import {makeTranslate} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/translate.ts';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {zh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-commands/src/client/locales.ts';
import {PopupSelectView as OriginalView} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-commands/src/client/PopupSelectView.tsx';
import {PopupSelectController as OriginalController} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-commands/src/client/popup.ts';
import {PopupSelectController} from '../../../app/src/commands/popup.js';
import PopupSelectView from '../../../app/src/commands/PopupSelectView.svelte';

const t=makeTranslate(zh,commonZh);
let scrolled;
beforeEach(()=>{scrolled=[];Element.prototype.scrollIntoView=function(options){scrolled.push([this.textContent,options]);};});
afterEach(()=>{vi.restoreAllMocks();document.body.replaceChildren();});
// MenuSurface's anchor name embeds a generated id (React useId, Svelte $props.id()) in a style custom property, which
// the kit's id renaming does not reach; that is the only normalization beyond the kit's.
const anchorIds=records=>JSON.parse(JSON.stringify(records).replace(/--dsh-menu-(?:_r_[0-9a-z]+_|c\d+)/g,'--dsh-menu-<id>'));
const same=([expected,actual])=>{expect(anchorIds(actual)).toEqual(anchorIds(expected));return actual;};

const OPTIONS=[{id:'dark',label:'Dark'},{id:'light',label:'Light',active:true},{id:'sepia',label:'Sepia',detail:'warm'}];
const GATED={id:'full',label:'Full access',confirmation:{title:'Enable Full access?',description:'Sensitive operations.',
  acknowledgeLabel:'I understand the risks',cancelLabel:'Cancel',confirmLabel:'Enable Full access'}};
const SEGMENT={via:'enter',token:'/theme'};
const spec=(log,overrides={})=>({options:()=>Promise.resolve(OPTIONS),onSelect:(option,context)=>{log.push(['select',option.id,context]);},...overrides});

/** The current framework run's controller. */
let popup;
/** Props: a fresh controller whose consume/focusComposer calls are logged. */
const props=(consumeResult=true)=>(framework,log)=>{
  scrolled=[];
  const Controller=framework==='react'?OriginalController:PopupSelectController;
  popup=new Controller({consume:segment=>{log.push(['consume',segment]);return consumeResult;},
    focusComposer:()=>log.push(['focusComposer'])});
  return {popup,t};
};
const settle=async()=>{for(let i=0;i<4;i++) await Promise.resolve();};
const open=(overrides,command='theme')=>async({dispatch,log})=>{
  const options=typeof overrides==='function' ? overrides(log) : spec(log,overrides);
  await dispatch(async()=>{popup.open(command,options,'ctx-A',SEGMENT);await settle();});
};
const SEARCH='input[aria-label="筛选选项"]';
const focusLog=async({query,log})=>{log.push(['focus',document.activeElement===query(SEARCH)]);};
const key=(k,init={})=>async({query,dispatch,log})=>{
  await dispatch(async()=>{
    const ok=query(SEARCH).dispatchEvent(new KeyboardEvent('keydown',{key:k,bubbles:true,cancelable:true,...init}));
    log.push(['keydown',k,init.shiftKey===true,ok]);
    await settle();
  });
};
const search=value=>async(step)=>{await typeInto(SEARCH,value)(step);await step.dispatch(settle);};
const clickNth=(selector,n=0)=>async({queryAll,dispatch,framework})=>{await dispatch(async()=>{
  if(!queryAll(selector)[n]) throw new Error(`${framework}: no ${selector}[${n}] in ${document.body.innerHTML}`);
  queryAll(selector)[n].click();await settle();});};
// fireEvent.mouseEnter of @testing-library/react dispatches mouseenter and mouseover (React derives onMouseEnter from
// mouseover/mouseout); both are dispatched here for both sides.
const mouseEnter=(selector,n=0)=>async({queryAll,dispatch})=>{dispatch(()=>{
  const element=queryAll(selector)[n];
  element.dispatchEvent(new MouseEvent('mouseenter',{bubbles:false}));
  element.dispatchEvent(new MouseEvent('mouseover',{bubbles:true}));
});};
const pointerDown=selector=>async({queryAll,dispatch})=>{
  dispatch(()=>(selector==='body'?document.body:queryAll(selector)[0]).dispatchEvent(new (globalThis.PointerEvent ?? MouseEvent)('pointerdown',{bubbles:true,cancelable:true})));
};
const scrolls=async({log})=>{log.push(['scrolled',...scrolled.splice(0)]);};

const find=(record,predicate)=>{
  const out=[];
  const walk=node=>{if(!node || typeof node==='string') return;if(predicate(node)) out.push(node);node.children.forEach(walk);};
  [...record.root,...record.portals].forEach(walk);
  return out;
};
const textOf=node=>typeof node==='string' ? node : node.children.map(textOf).join('');
const rowLabels=record=>find(record,node=>node.attributes.role==='option').map(node=>textOf(node.children[0].children[0]));
const selected=record=>find(record,node=>node.attributes.role==='option').map(node=>node.attributes['aria-selected']);
const hasText=(record,text)=>find(record,node=>node.children.includes(text)).length>0;
const closed=record=>record.root.length===0;

it('renders provider groups and selects the same fuzzy-ranked row the user sees',async()=>{
  const alpha={name:'alpha',label:'Alpha provider'},beta={name:'beta',label:'Beta provider'};
  const options=[{id:'a-deep',label:'DeepSeek Flash',group:alpha},{id:'b-flash',label:'Flash Beta',group:beta},
    {id:'a-prefix',label:'Flash Lite',group:alpha,active:true},{id:'other',label:'Unmatched',group:{name:'other',label:'Other provider'}}];
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open(log=>spec(log,{options:()=>Promise.resolve(options)}))],['filter',search('flash')],['focus',focusLog],
    ['up',key('ArrowUp')],['enter',key('Enter')]]));
  expect(find(r[1],node=>node.attributes.role==='group').map(group=>textOf(group.children[1]))).toEqual(['Alpha provider','Beta provider','Other provider']);
  expect(rowLabels(r[1])).toEqual(['DeepSeek Flash','Flash Lite','Flash Beta','Unmatched']);
  expect(rowLabels(r[2])).toEqual(['Flash Lite','DeepSeek Flash','Flash Beta']);
  expect(r[3].log.at(-1)).toEqual(['focus',true]);
  expect(selected(r[4])).toEqual(['false','false','true']);
  expect(r[5].log).toContainEqual(['select','b-flash','ctx-A']);
});

it('uses command-owned search copy and resets to generic copy for the next popup',async()=>{
  const labels={placeholder:'搜索模型…',empty:'没有可用的模型。',noResults:'没有匹配的模型。'};
  let calls=0;
  const searchLabels=()=>{calls++;return labels;};
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({searchLabels})],['no match',search('no-match')],
    ['empty models',open(log=>spec(log,{searchLabels,options:()=>Promise.resolve([])}),'empty-models')],
    ['generic',open({})],['generic no match',search('no-match')]]));
  expect(find(r[1],node=>node.tag==='input')[0].attributes.placeholder).toBe(labels.placeholder);
  expect(hasText(r[2],labels.noResults) && !hasText(r[2],labels.empty)).toBe(true);
  expect(hasText(r[3],labels.empty) && !hasText(r[3],labels.noResults)).toBe(true);
  expect(find(r[4],node=>node.tag==='input')[0].attributes.placeholder).toBe(zh['search.placeholder']);
  expect(hasText(r[5],zh['status.empty'])).toBe(true);
  expect(popup.state.getSnapshot().searchLabels).toBeNull();
  expect(calls).toBe(4);
});

it('renders null while closed, opens with focus in the search input',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[['open',open({})],['focus',focusLog]]));
  expect(closed(r[0])).toBe(true);
  expect(r[2].log.at(-1)).toEqual(['focus',true]);
  expect(rowLabels(r[1])).toEqual(['Dark','Light','Sepia']);
});

const DEVICES=[
  {name:'iPhone',userAgent:'Mozilla/5.0 (iPhone; CPU iPhone OS 18_6 like Mac OS X) AppleWebKit/605.1.15 Version/18.6 Mobile/15E148 Safari/604.1',platform:'iPhone',maxTouchPoints:5,automatic:false},
  {name:'Android phone',userAgent:'Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 Chrome/119.0.0.0 Mobile Safari/537.36',platform:'Linux armv8l',maxTouchPoints:0,automatic:false},
  {name:'Android tablet',userAgent:'Mozilla/5.0 (Linux; Android 10; K) AppleWebKit/537.36 Chrome/119.0.0.0 Safari/537.36',platform:'Linux armv8l',maxTouchPoints:5,automatic:false},
  {name:'desktop-mode iPad',userAgent:'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/18.6 Safari/605.1.15',platform:'MacIntel',maxTouchPoints:5,automatic:false},
  {name:'Mac',userAgent:'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/18.6 Safari/605.1.15',platform:'MacIntel',maxTouchPoints:0,automatic:true},
  {name:'Windows touchscreen',userAgent:'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 Chrome/119.0.0.0 Safari/537.36',platform:'Win32',maxTouchPoints:5,automatic:true},
];
// Both sides cache the device answer at module level (ui-primitives focus.ts and its product copy), so each case
// re-imports both views after stubbing navigator, as the original spec re-imports focus.ts; the kit is re-imported
// with them so the Svelte side mounts through the same fresh Svelte runtime as the re-imported component.
for(const device of DEVICES) it(`automatic search focus respects device classification: ${device.name}`,async()=>{
  for(const [name,value] of Object.entries({userAgent:device.userAgent,platform:device.platform,maxTouchPoints:device.maxTouchPoints})) {
    const descriptor=Object.getOwnPropertyDescriptor(navigator,name);
    Object.defineProperty(navigator,name,{configurable:true,value});
    onTestFinished(()=>{if(descriptor===undefined) Reflect.deleteProperty(navigator,name); else Object.defineProperty(navigator,name,descriptor);});
  }
  vi.resetModules();
  const Original=(await import('../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-commands/src/client/PopupSelectView.tsx')).PopupSelectView;
  const Port=(await import('../../../app/src/commands/PopupSelectView.svelte')).default;
  const kit=await import('./experimental-ui-kit.js');
  const r=same(await kit.both(Original,Port,props(),[
    ['open',open({})],['focus',focusLog],
    ['focus search',async({query,dispatch})=>dispatch(()=>query(SEARCH).focus())],['filter',search('dark')],['focus',focusLog],
    ['dismiss',async({dispatch})=>dispatch(()=>popup.dismiss())],['reopen',open({})],['focus',focusLog]]));
  expect(r[2].log.at(-1)).toEqual(['focus',device.automatic]);
  expect(r[5].log.at(-1)).toEqual(['focus',true]);
  expect(rowLabels(r[4])).toEqual(['Dark']);
  expect(r[8].log.at(-1)).toEqual(['focus',device.automatic]);
});

it('renders an optional option badge as a superscript marker',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[['open',open({options:()=>Promise.resolve([{id:'auto',label:'Auto review',badge:'EXP'}])})]]));
  const [row]=find(r[1],node=>node.attributes.role==='option');
  expect(row.attributes['aria-label']).toBe('Auto review EXP');
  expect(textOf(find({root:[row],portals:[]},node=>node.tag==='sup')[0])).toBe('EXP');
});

it('typing filters rows locally and rebases the highlight',async()=>{
  let loads=0;
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({options:()=>{loads++;return Promise.resolve(OPTIONS);}})],['li',search('li')],['zzz',search('zzz')]]));
  expect(rowLabels(r[2])).toEqual(['Light']);
  expect(selected(r[2])).toEqual(['true']);
  expect(rowLabels(r[3])).toEqual([]);
  expect(hasText(r[3],'无选项')).toBe(true);
  expect(loads).toBe(2);
});

it('ArrowUp/Down move the filtered highlight; ArrowLeft/Right are left to the native caret; the highlight scrolls into view',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({})],['clear',scrolls],['down',key('ArrowDown')],['scrolled',scrolls],['up',key('ArrowUp')],
    ['left',key('ArrowLeft')],['right',key('ArrowRight')]]));
  expect(selected(r[1])).toEqual(['false','true','false']);
  expect(selected(r[3])).toEqual(['false','false','true']);
  expect(r[4].log.at(-1)).toEqual(['scrolled',['Sepiawarm',{block:'nearest'}]]);
  expect(selected(r[5])).toEqual(['false','true','false']);
  expect(r[7].log.slice(-2)).toEqual([['keydown','ArrowLeft',false,true],['keydown','ArrowRight',false,true]]);
});

it('Tab accepts the highlighted row like Enter; Shift+Tab dismisses like Escape',async()=>{
  const leaving=same(await both(OriginalView,PopupSelectView,props(),[['open',open({})],['shift+tab',key('Tab',{shiftKey:true})]]));
  expect(leaving[2].log).toEqual([['focusComposer'],['keydown','Tab',true,false]]);
  expect(closed(leaving[2])).toBe(true);
  const settling=same(await both(OriginalView,PopupSelectView,props(),[['open',open({})],['tab',key('Tab')]]));
  expect(settling[2].log).toEqual([['select','light','ctx-A'],['keydown','Tab',false,false],['consume',SEGMENT],['focusComposer']]);
  expect(closed(settling[2])).toBe(true);
});

it('Tab stays the browser\'s while the rows are still loading, and on a failed load (the retry stays reachable)',async()=>{
  const loading=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({options:()=>new Promise(()=>{})})],['tab',key('Tab')],['focus',focusLog]]));
  expect(loading[2].log.at(-1)).toEqual(['keydown','Tab',false,true]);
  expect(loading[3].log.at(-1)).toEqual(['focus',true]);
  expect(hasText(loading[3],'正在加载选项…')).toBe(true);
  const failed=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({options:()=>Promise.reject(new Error('directory down'))})],['tab',key('Tab')]]));
  expect(failed[2].log.at(-1)).toEqual(['keydown','Tab',false,true]);
  expect(find(failed[2],node=>node.tag==='button' && textOf(node)==='重试')).toHaveLength(1);
});

for(const [bottom,height] of [[800,'320px'],[200,'188px']])
  it(`clamps the card height (composer bottom ${bottom} -> ${height})`,async()=>{
    vi.spyOn(Element.prototype,'getBoundingClientRect').mockReturnValue({bottom});
    const r=same(await both(OriginalView,PopupSelectView,props(),[['open',open({})]]));
    const card=find(r[1],node=>node.attributes['aria-label']==='/theme 选项')[0];
    expect(card.attributes.style).toContain('max-height: '+height);
  });

it('Enter accepts the parked highlight — the current value on open — then consumes, closes, and refocuses',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[['open',open({})],['enter',key('Enter')]]));
  expect(r[2].log).toEqual([['select','light','ctx-A'],['keydown','Enter',false,false],['consume',SEGMENT],['focusComposer']]);
  expect(closed(r[2])).toBe(true);
});

it('click selects a row; mouseenter moves the highlight',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({})],['enter row',mouseEnter('[role="option"]',2)],['click',clickNth('[role="option"]',2)]]));
  expect(selected(r[2])).toEqual(['false','false','true']);
  expect(r[3].log[0]).toEqual(['select','sepia','ctx-A']);
  expect(closed(r[3])).toBe(true);
});

it('renders a gated option as an in-page modal and requires the checkbox before onSelect',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({options:()=>Promise.resolve([GATED])})],['pick',clickNth('[role="option"]')],
    ['acknowledge',clickNth('input[type="checkbox"]')],
    ['confirm',async({queryAll,dispatch})=>{await dispatch(async()=>{queryAll('button').find(b=>b.textContent==='Enable Full access').click();await settle();});}]]));
  expect(find(r[2],node=>node.attributes['aria-label']==='/theme 选项')).toHaveLength(0);
  expect(find(r[2],node=>node.attributes.role==='dialog')).toHaveLength(1);
  const enable=record=>find(record,node=>node.tag==='button' && textOf(node)==='Enable Full access')[0];
  expect('disabled' in enable(r[2]).attributes).toBe(true);
  expect(r[2].log).toEqual([]);
  expect('disabled' in enable(r[3]).attributes).toBe(false);
  expect(r[4].log).toEqual([['select','full','ctx-A'],['consume',SEGMENT],['focusComposer']]);
  expect(popup.state.getSnapshot().open).toBe(false);
});

it('canceling a gated option returns to the picker with acknowledgement reset',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({options:()=>Promise.resolve([GATED])})],['pick',clickNth('[role="option"]')],
    ['acknowledge',clickNth('input[type="checkbox"]')],
    ['cancel',async({queryAll,dispatch})=>{await dispatch(async()=>{queryAll('button').find(b=>b.textContent==='Cancel').click();await settle();});}],
    ['pick again',clickNth('[role="option"]')],
    ['checked',async({query,log})=>{log.push(['checked',query('input[type="checkbox"]').checked]);}]]));
  expect(find(r[4],node=>node.attributes['aria-label']==='/theme 选项')).toHaveLength(1);
  expect(r[6].log.at(-1)).toEqual(['checked',false]);
});

it('submitting shows pending, locks the search input, and further Enter/click no-op',async()=>{
  let release;
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open(log=>spec(log,{onSelect:option=>{log.push(['select',option.id]);return new Promise(resolve=>{release=resolve;});}}))],
    ['enter',key('Enter')],['enter again',key('Enter')],['click',clickNth('[role="option"]',1)],
    ['release',async({dispatch})=>{await dispatch(async()=>{release();await settle();});}]]));
  expect(hasText(r[2],'正在应用…')).toBe(true);
  expect('readonly' in find(r[2],node=>node.tag==='input')[0].attributes).toBe(true);
  expect(r[5].log.filter(entry=>entry[0]==='select')).toHaveLength(1);
  expect(r[5].log.filter(entry=>entry[0]==='consume')).toHaveLength(1);
});

it('a failed options load shows the error with a retry button that reloads',async()=>{
  let attempts=0;
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({options:()=>{attempts+=1;return attempts%2===1 ? Promise.reject(new Error('directory down')) : Promise.resolve(OPTIONS);}})],
    ['retry',async({queryAll,dispatch})=>{await dispatch(async()=>{queryAll('button').find(b=>b.textContent==='重试').click();await settle();});}]]));
  expect(textOf(find(r[1],node=>node.attributes.role==='alert')[0])).toContain('directory down');
  expect(rowLabels(r[2])).toEqual(['Dark','Light','Sepia']);
  expect(attempts).toBe(4);
});

it('an onSelect failure keeps the shell open with the error strip and no retry button (re-select is the retry)',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({onSelect:()=>Promise.reject(new Error('host rejected'))})],['enter',key('Enter')]]));
  expect(textOf(find(r[2],node=>node.attributes.role==='alert')[0])).toContain('host rejected');
  expect(find(r[2],node=>node.tag==='button' && textOf(node)==='重试')).toHaveLength(0);
  expect(r[2].log.filter(entry=>entry[0]==='consume')).toHaveLength(0);
  expect(rowLabels(r[2])).toHaveLength(3);
});

it('Escape dismisses and restores composer focus',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[['open',open({})],['escape',key('Escape')]]));
  expect(closed(r[2])).toBe(true);
  expect(r[2].log).toEqual([['focusComposer'],['keydown','Escape',false,false]]);
});

it('an outside pointerdown dismisses without focusComposer; an inside one does not dismiss',async()=>{
  const r=same(await both(OriginalView,PopupSelectView,props(),[
    ['open',open({})],['inside',pointerDown('[role="option"]')],['outside',pointerDown('body')]]));
  expect(closed(r[2])).toBe(false);
  expect(closed(r[3])).toBe(true);
  expect(r[3].log).toEqual([]);
});
