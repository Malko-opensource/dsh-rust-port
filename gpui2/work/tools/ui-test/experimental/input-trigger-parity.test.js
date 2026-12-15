// Parity: the original MenuView (packages/client/ui-input-trigger/src/client/MenuView.tsx, React) vs the Svelte port
// app/src/input-trigger/MenuView.svelte. Replays every case of the original menu-view.client.spec.tsx (24) with the
// same props on both sides and compares normalized DOM (portaled backing included) plus the callback log after each
// step; the spec's own assertions are then checked on the port's record.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both,run} from './experimental-ui-kit.js';
import {makeTranslate} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/translate.ts';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {zh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-input-trigger/src/client/locales.ts';
import {MenuView as OriginalMenuView} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-input-trigger/src/client/MenuView.tsx';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/index.ts';
import MenuView from '../../../app/src/input-trigger/MenuView.svelte';
import SvelteGlyph from './input-trigger/Glyph.svelte';
import StaticGlyph from './input-trigger/StaticGlyph.production.js';
import {PermissionIconFullAccessRegular} from '../../../app/src/projected-ui/packages/client/ui-primitives/src/client/PermissionIcon/index.js';
import {svelteGlyph,glyphRenderer} from '../../../app/src/input-trigger/glyph.js';
import {IconPlanOutlineRegular as ProductPlanIcon} from '../../../app/src/ported/packages/client/ui-primitives/src/client/icons/index.ts';
import {IconPlanOutlineRegular as OriginalPlanIcon} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/icons/index.tsx';

const t=makeTranslate(zh,commonZh);
const hit={trigger:'/',query:'g',quoted:false,position:'leading',span:{start:0,end:2,draftRev:1}};
const CLOSED={open:false,hit:null,generation:0,groups:[],highlight:null};
const openState=partial=>({open:true,hit,generation:1,groups:[
  {source:'command',status:'ready',items:[{name:'goal',description:'Set up a goal',icon:'file'},{name:'plan'}]},
  {source:'skill',status:'pending',items:[]},
],highlight:{source:'command',index:0},...partial});

let scrolled;
beforeEach(()=>{scrolled=[];Element.prototype.scrollIntoView=function(options){scrolled.push([this.id,options]);};});
afterEach(()=>{vi.restoreAllMocks();document.body.replaceChildren();});
// The only normalization beyond the kit's: MenuSurface's anchor name embeds a generated id (React useId `_r_0_`,
// Svelte $props.id() `c1`) in a style custom property, which the kit's id renaming does not reach.
const anchorIds=records=>JSON.parse(JSON.stringify(records).replace(/--dsh-menu-(?:_r_[0-9a-z]+_|c\d+)/g,'--dsh-menu-<id>'));
const same=([expected,actual])=>{expect(anchorIds(actual)).toEqual(anchorIds(expected));return actual;};

/** Props of one MenuView mount; `stores` exposes the live menu and header stores of the current framework run. */
let stores;
const props=(state,crumbs=new Map())=>(framework,log)=>{
  stores={menu:createSnapshotStore(state),headers:createSnapshotStore(crumbs)};
  return {menu:stores.menu,headers:stores.headers,t,
    onPick:(...args)=>log.push(['pick',...args]),onCrumb:(...args)=>log.push(['crumb',...args]),
    onHover:(...args)=>log.push(['hover',...args]),onDismiss:()=>log.push(['dismiss'])};
};
const setMenu=state=>async({dispatch})=>dispatch(()=>stores.menu.set(state));
/** Fire one event on the nth match of a selector; the log records whether default was prevented. */
const fire=(selector,type,n=0,Ctor=MouseEvent)=>async({queryAll,dispatch,log})=>{
  dispatch(()=>{
    const element=selector==='body' ? document.body : queryAll(selector)[n];
    const notPrevented=element.dispatchEvent(new Ctor(type,{bubbles:true,cancelable:true}));
    log.push([type,selector,n,notPrevented]);
  });
};
const pointerDown=(selector,n=0)=>fire(selector,'pointerdown',n,globalThis.PointerEvent ?? MouseEvent);
const scrolls=async({log})=>{log.push(['scrolled',...scrolled.splice(0)]);};
const find=(record,predicate)=>{
  const out=[];
  const walk=node=>{if(!node || typeof node==='string') return;if(predicate(node)) out.push(node);node.children.forEach(walk);};
  [...record.root,...record.portals].forEach(walk);
  return out;
};
const textOf=node=>typeof node==='string' ? node : node.children.map(textOf).join('');
const options=record=>find(record,node=>node.attributes.role==='option');
const shell=record=>find(record,node=>'data-trigger-menu' in node.attributes)[0];

it('renders null while closed and appears when the store opens',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(CLOSED),[
    ['open',setMenu(openState())],['close',setMenu(CLOSED)],['reopen',setMenu(openState())]]));
  expect(record[0].root).toEqual([]);
  expect(find(record[1],node=>node.attributes.role==='listbox')).toHaveLength(1);
  expect(record[2].root).toEqual([]);
  expect(find(record[3],node=>node.attributes.role==='listbox')).toHaveLength(1);
});

it('renders ready groups as option rows and pending groups as two skeleton rows',async()=>{
  const [record]=same(await both(OriginalMenuView,MenuView,props(openState())));
  expect(options(record).map(textOf)).toEqual(['goalSet up a goal','plan']);
  expect(find({root:[options(record)[0]],portals:[]},node=>node.tag==='svg')).toHaveLength(1);
  expect(find({root:[options(record)[1]],portals:[]},node=>node.tag==='svg')).toHaveLength(0);
  const status=find(record,node=>node.attributes.role==='status');
  expect(status[0].attributes['aria-label']).toBe('正在加载…');
  expect(status[0].children).toHaveLength(2);
});

it('renders a localized label as the title with the name as its alias, an icon component, and the description',async()=>{
  const items=Glyph=>[{name:'plan',label:'计划',description:'进入或退出计划模式',icon:Glyph,section:'添加'},{name:'file',label:'File',section:'添加'}];
  const ReactGlyph=({size=16})=>globalThis.__React.createElement('svg',{'data-glyph':'plan',width:size,height:size});
  const base=props(openState());
  const withGlyph=(framework,log,React)=>{
    globalThis.__React=React;
    const value=base(framework,log,React);
    // Both sides receive the same original-style React glyph: the pinned candidate contract's icon component form.
    const state=openState({groups:[{source:'command',status:'ready',items:items(ReactGlyph)}]});
    stores.menu.set(state);
    return value;
  };
  const [record]=same(await both(OriginalMenuView,MenuView,withGlyph));
  expect(options(record).map(textOf)).toEqual(['计划plan进入或退出计划模式','File']);
  expect(find(record,node=>node.attributes['data-glyph']==='plan')[0].attributes.width).toBe('14');
  expect(options(record)[1].children.filter(node=>node.tag==='span')).toHaveLength(1);
  expect(find(record,node=>node.children.length===1 && node.children[0]==='添加')).toHaveLength(1);
});

it('renders the original icon set\'s React glyphs, memo-wrapped glyphs and glyph fragments contributed to the menu',async()=>{
  const base=props(openState());
  const withGlyphs=(framework,log,React)=>{
    const value=base(framework,log,React);
    const Memo=React.memo(({size=16})=>React.createElement(React.Fragment,null,
      React.createElement('svg',{'data-glyph':'memo',width:size,height:size,viewBox:'0 0 16 16',className:'glyph'},
        React.createElement('path',{d:'M1 1H15',strokeWidth:1.5,strokeLinecap:'round',style:{opacity:0.5}}))));
    stores.menu.set(openState({groups:[{source:'command',status:'ready',items:[
      {name:'plan',label:'计划',icon:OriginalPlanIcon,section:'添加'},{name:'memo',icon:Memo,section:'添加'}]}]}));
    return value;
  };
  const [record]=same(await both(OriginalMenuView,MenuView,withGlyphs));
  const planIcon=find(record,node=>node.attributes['data-icon']!==undefined);
  expect(planIcon).toHaveLength(1);
  expect(planIcon[0].attributes.height).toBe('14');
  expect(find({root:[planIcon[0]],portals:[]},node=>node.tag==='use')).toHaveLength(1);
  expect(find(record,node=>node.attributes['data-glyph']==='memo')[0].attributes['class']).toBe('glyph');
  expect(find(record,node=>node.tag==='path')[0].attributes['stroke-width']).toBe('1.5');
});

/** Menu props whose ready `command` group carries the given items (built per framework). */
const glyphMenu=itemsOf=>{
  const base=props(openState());
  return (framework,log,React)=>{
    const value=base(framework,log,React);
    stores.menu.set(openState({groups:[{source:'command',status:'ready',items:itemsOf(framework,React)}]}));
    return value;
  };
};

it('routes glyphs by an explicit marker, not by arity: a two-parameter React glyph renders as React output',async()=>{
  // Collision 1: a React function component that declares a second (unused) parameter has the arity of a compiled
  // Svelte component; the pinned menu renders it with React.
  function TwoParameterGlyph(props,unused) { return globalThis.__React.createElement('svg',{'data-glyph':'two',width:props.size??16,height:props.size??16}); }
  expect(TwoParameterGlyph.length).toBe(2);
  expect(glyphRenderer(TwoParameterGlyph)).toBe('element');
  const [record]=same(await both(OriginalMenuView,MenuView,glyphMenu((framework,React)=>{globalThis.__React=React;
    return [{name:'two',icon:TwoParameterGlyph}];})));
  expect(find(record,node=>node.attributes['data-glyph']==='two')[0].attributes.width).toBe('14');
});

it('routes glyphs by an explicit marker, not by arity: a one-parameter static Svelte glyph renders through Svelte once tagged',async()=>{
  // Collision 2: the Svelte compiler emits a one-parameter function for a static-SVG component, the arity of a React
  // function component. Tagged with svelteGlyph() it renders through Svelte; the product icon set is tagged already.
  const {compile}=await import('svelte/compiler');
  const {readFileSync}=await import('node:fs');
  const production=compile(readFileSync(import.meta.dirname+'/input-trigger/StaticGlyph.svelte','utf8'),
    {generate:'client',dev:false,filename:'StaticGlyph.svelte'}).js.code;
  // The fixture module is exactly the production compiler's output for StaticGlyph.svelte (this test's dev build
  // would compile it with two parameters).
  expect(readFileSync(import.meta.dirname+'/input-trigger/StaticGlyph.production.js','utf8')).toBe(production);
  expect(production).toMatch(/export default function StaticGlyph\(\$\$anchor\)/);
  expect(StaticGlyph.length).toBe(1);
  expect(glyphRenderer(StaticGlyph)).toBe('element');
  svelteGlyph(StaticGlyph);
  svelteGlyph(SvelteGlyph);
  expect([glyphRenderer(StaticGlyph),glyphRenderer(SvelteGlyph),glyphRenderer(ProductPlanIcon),glyphRenderer('file')])
    .toEqual(['svelte','svelte','svelte','token']);
  // The product's own contribution outside the icon set (the /permission row's glyph) is tagged where it is contributed.
  const {builtinRowFace}=await import('../../../app/src/commands/presentation.js');
  const face=builtinRowFace({name:'permission',definitionId:'@deepseek-ai/dsh-permission-presets'},key=>key);
  expect(face?.icon).toBe(PermissionIconFullAccessRegular);
  expect(glyphRenderer(face.icon)).toBe('svelte');
  const ReactStatic=()=>globalThis.__React.createElement('svg',{'data-glyph':'static',width:'14',height:'14',viewBox:'0 0 16 16'},
    globalThis.__React.createElement('path',{d:'M1 1H15'}));
  const ReactSized=({size=16})=>globalThis.__React.createElement('svg',{'data-glyph':'plan',width:size,height:size});
  const [record]=same(await both(OriginalMenuView,MenuView,glyphMenu((framework,React)=>{globalThis.__React=React;
    return [{name:'static',icon:framework==='react'?ReactStatic:StaticGlyph},{name:'sized',icon:framework==='react'?ReactSized:SvelteGlyph}];})));
  expect(find(record,node=>node.attributes['data-glyph']==='static')).toHaveLength(1);
  expect(find(record,node=>node.attributes['data-glyph']==='plan')[0].attributes.width).toBe('14');
});

it('writes an original-style glyph\'s DOM as react-dom does (booleanish, tabindex, namespaces, styles, URLs)',async()=>{
  const glyph=()=>{
    const h=globalThis.__React.createElement;
    return h('svg',{'data-glyph':'dom',focusable:false,tabIndex:0,width:14,height:14,style:{'--glyph-tone':' red ',strokeWidth:2,marginLeft:3}},
      h('a',{xlinkHref:'javascript:alert(1)'},h('path',{d:'M0 0',fillRule:'evenodd'})),
      h('foreignObject',null,h('div',{draggable:false,hidden:true,'data-flag':true,'aria-hidden':false,unknownFlag:true},'text')),
      h('use',{href:' javascript:void 0'}));
  };
  const math=()=>globalThis.__React.createElement('math',{'data-glyph':'math'},globalThis.__React.createElement('mi',null,'x'));
  const [record]=same(await both(OriginalMenuView,MenuView,glyphMenu((framework,React)=>{globalThis.__React=React;
    return [{name:'dom',icon:glyph},{name:'math',icon:math}];})));
  const svg=find(record,node=>node.attributes['data-glyph']==='dom')[0];
  expect(svg.attributes).toMatchObject({focusable:'false',tabindex:'0'});
  expect(find({root:[svg],portals:[]},node=>node.tag==='div')[0].attributes).toMatchObject({draggable:'false',hidden:''});
  // The namespaces the kit's snapshot does not show are checked on the port's live DOM directly.
  const seats=await (async()=>{
    const host=document.body.appendChild(document.createElement('div'));
    const {mountComponent}=await import('../mount.svelte.js');
    const view=mountComponent(MenuView,host,glyphMenu((framework,React)=>[{name:'dom',icon:glyph},{name:'math',icon:math}])('svelte',[],undefined));
    const found={math:host.querySelector('[data-glyph="math"]')?.namespaceURI,div:host.querySelector('foreignObject div')?.namespaceURI,
      path:host.querySelector('path')?.namespaceURI,link:host.querySelector('a')?.getAttributeNS('http://www.w3.org/1999/xlink','href')};
    await view.destroy();host.remove();
    return found;
  })();
  expect(seats).toEqual({math:'http://www.w3.org/1998/Math/MathML',div:'http://www.w3.org/1999/xhtml',path:'http://www.w3.org/2000/svg',
    link:"javascript:throw new Error('React has blocked a javascript: URL as a security precaution.')"});
});

it('rejects a glyph that needs React (a hook) loudly: console, reportError and a marked seat (known difference: React renders it)',async()=>{
  const {React}=await (await import('./experimental-ui-kit.js')).loadReact();
  const HookGlyph=({size=16})=>{const id=React.useId();return React.createElement('svg',{'data-glyph':'hook','data-id':id,width:size});};
  // The pinned menu renders it.
  const expected=await run('react',OriginalMenuView,glyphMenu(()=>[{name:'hook',icon:HookGlyph}]));
  expect(find(expected[0],node=>node.attributes['data-glyph']==='hook')).toHaveLength(1);
  const errors=vi.spyOn(console,'error').mockImplementation(()=>{});
  const reported=[];
  const onError=event=>{reported.push(event.error);event.preventDefault();};
  window.addEventListener('error',onError);
  try {
    const host=document.body.appendChild(document.createElement('div'));
    const {mountComponent}=await import('../mount.svelte.js');
    const view=mountComponent(MenuView,host,glyphMenu(()=>[{name:'hook',icon:HookGlyph}])('svelte',[],undefined));
    expect(host.querySelector('[data-glyph="hook"]')).toBeNull();
    expect(host.querySelectorAll('[data-glyph-rejected]')).toHaveLength(1);
    expect(errors.mock.calls.some(call=>String(call[0]?.message ?? call[0]).includes('candidate icon rejected'))).toBe(true);
    expect(reported.map(error=>error?.message)).toEqual([expect.stringContaining('candidate icon rejected')]);
    await view.destroy();host.remove();
  } finally {window.removeEventListener('error',onError);}
});

it('keeps an opted-out source title hidden while its candidates are pending',async()=>{
  const [record]=same(await both(OriginalMenuView,MenuView,props(openState({
    groups:[{source:'reference',showGroupTitle:false,status:'pending',items:[]}],highlight:null}))));
  expect(find(record,node=>textOf(node)==='reference')).toHaveLength(0);
  expect(find(record,node=>node.attributes.role==='status')).toHaveLength(1);
});

it('renders retained items instead of skeletons while a refinement is pending',async()=>{
  const [record]=same(await both(OriginalMenuView,MenuView,props(openState({
    groups:[{source:'command',status:'pending',items:[{name:'goal'}]}],highlight:null}))));
  expect(options(record).map(textOf)).toEqual(['goal']);
  expect(find(record,node=>node.attributes.role==='status')).toHaveLength(0);
});

it('titles each group with the localized source name, raw name for unknown sources, none for empty ready groups',async()=>{
  const [record]=same(await both(OriginalMenuView,MenuView,props(openState({groups:[
    {source:'command',status:'ready',items:[{name:'goal'}]},{source:'hollow',status:'ready',items:[]},
    {source:'mystery',status:'ready',items:[{name:'x'}]},{source:'skill',status:'pending',items:[]}]}))));
  expect(find(record,node=>node.tag==='div' && node.attributes.role==='presentation' && 'data-source' in node.attributes)
    .map(textOf)).toEqual(['指令','mystery','技能']);
});

it('renders contiguous candidate sections once without changing option indexes',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState({groups:[{source:'reference',status:'ready',items:[
    {name:'Folder · src/',section:'文件与文件夹'},{name:'File · README.md',section:'文件与文件夹'},{name:'Session · Research',section:'对话'}]}],
  highlight:{source:'reference',index:0}})),[['pick third',fire('[role="option"]','mousedown',2)]]));
  expect(options(record[0]).map(textOf)).toEqual(['Folder · src/','File · README.md','Session · Research']);
  expect(find(record[0],node=>textOf(node)==='文件与文件夹' && node.attributes.role==='presentation')).toHaveLength(1);
  expect(record[1].log).toContainEqual(['pick','reference',2]);
});

it('renders the drill chevron only on drillable rows and routes its own action',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState({groups:[{source:'reference',status:'ready',items:[
    {name:'Folder · src/',drill:true},{name:'File · README.md'}]}],highlight:{source:'reference',index:0}})),[
    ['chevron',fire('[role="button"][aria-label="进入目录"]','mousedown')],['row',fire('[role="option"]','mousedown')]]));
  expect(find(record[0],node=>node.attributes.role==='button')).toHaveLength(1);
  expect(record[2].log.filter(entry=>entry[0]==='pick')).toEqual([['pick','reference',0,'drill'],['pick','reference',0]]);
});

it('exposes the highlight via aria-activedescendant and aria-selected; omits it without a highlight',async()=>{
  const [record]=same(await both(OriginalMenuView,MenuView,props(openState({highlight:{source:'command',index:1}}))));
  const listbox=find(record,node=>node.attributes.role==='listbox')[0];
  expect(listbox.attributes['aria-activedescendant']).toBe(options(record)[1].attributes.id);
  expect(options(record).map(node=>node.attributes['aria-selected'])).toEqual(['false','true']);
  const [none]=same(await both(OriginalMenuView,MenuView,props(openState({highlight:null}))));
  expect('aria-activedescendant' in find(none,node=>node.attributes.role==='listbox')[0].attributes).toBe(false);
});

it('scrolls the highlighted option into view when the highlight moves',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState()),[
    ['initial',scrolls],['move',setMenu(openState({highlight:{source:'command',index:1}}))],['after',scrolls],
    ['same highlight object',setMenu(state=>({...state,generation:2}))],['after',scrolls]]));
  expect(record[1].log.at(-1)).toEqual(['scrolled',['dsh-slash-option-command-0',{block:'nearest'}]]);
  expect(record[3].log.at(-1)).toEqual(['scrolled',['dsh-slash-option-command-1',{block:'nearest'}]]);
  expect(record[5].log.at(-1)).toEqual(['scrolled']);
});

for(const [bottom,height] of [[800,'400px'],[200,'116px']])
  it(`clamps the list height (composer bottom ${bottom} -> ${height})`,async()=>{
    vi.spyOn(Element.prototype,'getBoundingClientRect').mockReturnValue({bottom});
    const [record]=same(await both(OriginalMenuView,MenuView,props(openState())));
    expect(shell(record).attributes.style).toContain('max-height: '+height);
  });

it('re-fits the height when the window resizes',async()=>{
  const rect=vi.spyOn(Element.prototype,'getBoundingClientRect');
  const record=same(await both(OriginalMenuView,MenuView,(framework,log)=>{rect.mockReturnValue({bottom:800});return props(openState())(framework,log);},[
    ['resize',async({dispatch})=>{rect.mockReturnValue({bottom:100});dispatch(()=>window.dispatchEvent(new Event('resize')));}]]));
  expect(shell(record[0]).attributes.style).toContain('max-height: 400px');
  expect(shell(record[1]).attributes.style).toContain('max-height: 16px');
});

it('shows the bottom overflow hint until the list reaches its final row',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState()),[
    ['overflowing',async({query,dispatch})=>{
      const listbox=query('[role="listbox"]');
      Object.defineProperties(listbox,{clientHeight:{configurable:true,value:320},scrollHeight:{configurable:true,value:392},
        scrollTop:{configurable:true,value:0,writable:true}});
      dispatch(()=>listbox.dispatchEvent(new Event('scroll')));
    }],
    ['at end',async({query,dispatch})=>{const listbox=query('[role="listbox"]');listbox.scrollTop=72;dispatch(()=>listbox.dispatchEvent(new Event('scroll')));}],
  ]));
  expect(shell(record[1]).attributes['data-overflow-below']).toBe('true');
  expect('data-overflow-below' in shell(record[2]).attributes).toBe(false);
});

it('pointerdown outside dismisses, inside the list does not, and closing removes the listener',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState()),[
    ['inside',pointerDown('[role="option"]')],['outside',pointerDown('body')],
    ['close',setMenu(CLOSED)],['outside after close',pointerDown('body')]]));
  expect(record[4].log.filter(entry=>entry[0]==='dismiss')).toHaveLength(1);
  expect(record[1].log.filter(entry=>entry[0]==='dismiss')).toHaveLength(0);
});

it('pointerdown inside the surrounding composer card does not dismiss; outside it does',async()=>{
  const card=async({target})=>{
    target.setAttribute('data-composer-card','');
    const button=document.createElement('button');
    button.type='button';button.setAttribute('data-testid','composer-button');
    target.append(button);
  };
  const record=same(await both(OriginalMenuView,MenuView,props(openState()),[
    ['card',card],['inside card',pointerDown('[data-testid="composer-button"]')],['outside',pointerDown('body')]]));
  expect(record[2].log.filter(entry=>entry[0]==='dismiss')).toHaveLength(0);
  expect(record[3].log.filter(entry=>entry[0]==='dismiss')).toHaveLength(1);
});

it('mousedown on a row picks (source, index) and prevents the focus steal; pointer motion routes hover',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState()),[
    ['pick',fire('[role="option"]','mousedown',1)],['hover other',fire('[role="option"]','mousemove',1)],
    ['hover highlighted',fire('[role="option"]','mousemove',0)]]));
  expect(record[1].log).toEqual([['pick','command',1],['mousedown','[role="option"]',1,false]]);
  expect(record[3].log.slice(2)).toEqual([['hover','command',1],['mousemove','[role="option"]',1,true],['mousemove','[role="option"]',0,true]]);
});

const CRUMBS=new Map([['command',[{label:'Workspace',value:'root'},{label:'src',value:'src'},{label:'module1',value:'module1',current:true}]]]);
it('renders a source header as a breadcrumb above the list, current step last; crumbs route without stealing focus, the current step is inert',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState(),CRUMBS),[
    ['crumb 0',fire('nav button','mousedown',0)],['current crumb',fire('nav button','mousedown',2)]]));
  const nav=find(record[0],node=>node.tag==='nav')[0];
  expect(nav.attributes['aria-label']).toBe('目录导航');
  expect(find({root:[nav],portals:[]},node=>node.tag==='button').map(textOf)).toEqual(['Workspace','src','module1']);
  expect(find({root:[find(record[0],node=>node.attributes.role==='listbox')[0]],portals:[]},node=>node.tag==='nav')).toHaveLength(0);
  expect(record[2].log).toEqual([['crumb','command',0],['mousedown','nav button',0,false],['mousedown','nav button',2,true]]);
});

it('renders no header for a source that published no crumbs; a header store change re-renders',async()=>{
  const record=same(await both(OriginalMenuView,MenuView,props(openState()),[
    ['publish',async({dispatch})=>dispatch(()=>stores.headers.set(CRUMBS))],
    ['withdraw',async({dispatch})=>dispatch(()=>stores.headers.set(new Map()))]]));
  expect(find(record[0],node=>node.tag==='nav')).toHaveLength(0);
  expect(find(record[1],node=>node.tag==='nav')).toHaveLength(1);
  expect(find(record[2],node=>node.tag==='nav')).toHaveLength(0);
});
