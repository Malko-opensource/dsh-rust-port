// Parity: the original `workspace.picker` Factory component (React, packages/client/ui-workspace/src/client/
// WorkspacePicker.tsx WorkspacePickerFactory) vs the Svelte port in app/src/workspace-picker. Both render with the
// same caller input, injected share, root hook and locale seat, and their DOM (Menu portal included) is compared after
// every step. The cases replay the original WorkspacePickFlow spec (tests/workspace-picker.client.spec.tsx — it drives
// the hero surface, which renders the same flow) through the Factory surface, and the menu cases of
// tests/workspace-picker-factory.client.spec.tsx; the end-to-end factory spec over a real registry lives in
// chat-import-picker-registration.test.js. The directory-flow hole holds a probe occupant on both sides: the React
// side stands in for the original dispatcher's slot anchor, the Svelte side renders the real ForwardSlot over a host
// whose hole holds the probe entry.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {both,keydown,observe,store,typeInto} from './experimental-ui-kit.js';
import {WorkspacePickerFactory as OFactory} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-workspace/src/client/WorkspacePicker.tsx';
import WorkspacePickerFactory from '../../../app/src/workspace-picker/WorkspacePickerFactory.svelte';
import FlowProbe from './workspace-picker-flow-probe.svelte';
import {zh} from '../../../app/src/ported/packages/client/ui-workspace/src/client/locales.ts';
import {zh as commonZh} from '../../../app/src/ported/packages/client/locale/src/locales/zh.ts';
import {boundRenderSlot} from '../../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../../app/src/slot-elements.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/client/index.ts';

afterEach(()=>{document.body.replaceChildren();});

// The seat's key domain is workspace ∪ common, as the product seat and the spec's makeTranslate(zh, commonZh).
const t=key=>zh[key] ?? commonZh[key] ?? key;
const ADD='添加工作区…';
const MODULE='@deepseek-ai/dsh-client-ui-workspace';
const HOLE='workspace.picker.directoryFlow';

const workspace=(id,title=id)=>({workspaceId:id,path:`/projects/${id}`,title,sessionIds:[],
  createdAt:'2026-01-01T00:00:00.000Z',updatedAt:'2026-01-01T00:00:00.000Z'});
const workspaceState=(items,extra={})=>({items,archivedSessionIds:[],pinnedSessionIds:[],state:'idle',phase:'ready',error:null,...extra});

/**
 * The menu anchors to CSS anchor names that carry generated ids (React `_r_<n>_`, Svelte `c<n>`): rename by first use.
 * One primitive difference is dropped, and only there: the ported Menu's root <span class="root"> writes an empty
 * `style=""` when the caller supplies anchorRef (app/src/primitives/Menu.svelte root span), where React's Menu.tsx
 * style object with only undefined members writes no attribute. Any other empty style still fails the comparison.
 */
const styleToken=/_r_[0-9a-z]+_|\bc\d+\b/g;
function styleIds(records) {
  return records.map(record=>{
    const seen=new Map();
    const walk=node=>{
      if(typeof node==='string'||!node) return node;
      if(Array.isArray(node)) return node.map(walk);
      if(node.tag) {
        const attributes={...node.attributes};
        if(node.tag==='span'&&attributes.class==='root'&&attributes.style==='') delete attributes.style;
        if(attributes.style!==undefined) attributes.style=attributes.style.replace(styleToken,token=>{
          if(!seen.has(token)) seen.set(token,'<style-id'+seen.size+'>');return seen.get(token);});
        return {...node,attributes,children:node.children.map(walk)};
      }
      return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
    };
    return {...record,root:walk(record.root),portals:walk(record.portals)};
  });
}

/**
 * One picker occurrence per framework. `items`/`occupied`/`snapshot` are live sources (rerender = set); createWorkspace
 * settles as `create` says ('resolve' | 'reject' | 'reject-string' | 'pending'); onPick / onClose / create are logged.
 */
function bench({items=[workspace('alpha','Alpha')],occupied=true,create='resolve',created=workspace('adopted'),
  snapshot,anchored=true}={}) {
  const sources={};
  const probes={};
  const pending={};
  const props=(framework,log,React)=>{
    const list=store(snapshot ?? workspaceState(items));
    const occupancy=store(occupied);
    const anchor=document.createElement('button');
    anchor.getBoundingClientRect=()=>({top:10,left:20,width:30,height:40,right:50,bottom:50,x:20,y:10,toJSON:()=>({})});
    document.body.append(anchor);
    sources[framework]={list,occupancy,anchor};
    probes[framework]={owner:undefined};
    const createWorkspace=input=>{
      log.push(['create',input]);
      if(create==='reject') return Promise.reject(new Error('adoption failed'));
      if(create==='reject-string') return Promise.reject('permission denied');
      if(create==='pending') return new Promise(resolve=>{pending[framework]=resolve;});
      return Promise.resolve(created);
    };
    let renderSlot;
    if(framework==='react') renderSlot=(name,owner)=>{
      probes.react.owner=owner;
      return React.createElement('div',{'data-plugin':'probe','data-slot':name,style:{display:'contents'}},
        owner.open ? React.createElement('button',{type:'button','data-testid':'directory-flow','data-busy':String(owner.busy),
          disabled:owner.busy,onClick:()=>{owner.onPicked('/tmp/project');}},'probe pick') : null);
    };
    else renderSlot=boundRenderSlot(svelteHost(probes),{module:MODULE,children:{[HOLE]:{kind:'single',scope:'root'}}});
    return {t,open:true,...anchored?{anchorRef:{current:anchor}}:{},
      useWorkspaces:observe(list,framework,React),useDirectoryFlow:observe(occupancy,framework,React),
      createWorkspace,renderSlot,onPick:id=>log.push(['pick',id]),onClose:()=>log.push(['close'])};
  };
  let host;
  function svelteHost(probes) {
    const entry={module:'probe',options:{id:'flow'},component:FlowProbe,inject:()=>({record:owner=>{probes.svelte.owner=owner;}})};
    host={root:createSnapshotStore({props:{},hooks:{},keyedHooks:{}}),getVersion:()=>0,subscribe:()=>()=>{},
      specOf:key=>key===HOLE?{kind:'single',scope:'root'}:undefined,entriesOf:key=>key===HOLE?[entry]:[],
      entriesOfSlot:key=>key===HOLE?[entry]:[],isLive:()=>true,storeOf:()=>undefined};
    return host;
  }
  const svelte={context:()=>new Map([[slotEnvironment,{get host(){return host;},binding:{key:undefined,props:{},hooks:{},keyedHooks:{}}}]])};
  // Steps over the live sources / the probe owner / the pending adoption, per framework.
  const set=(label,fn)=>[label,async({framework,dispatch})=>dispatch(()=>fn(sources[framework],framework))];
  const owner=(label,fn)=>[label,async({framework,dispatch,React})=>{
    if(framework==='react') await React.act(async()=>{fn(probes.react.owner);for(let i=0;i<6;i++) await Promise.resolve();});
    else {fn(probes.svelte.owner);for(let i=0;i<6;i++){await Promise.resolve();flushSync();}}
  }];
  const settle=(label,value)=>[label,async({framework,React})=>{
    if(framework==='react') await React.act(async()=>{pending.react(value);for(let i=0;i<6;i++) await Promise.resolve();});
    else {pending.svelte(value);for(let i=0;i<6;i++){await Promise.resolve();flushSync();}}
  }];
  const reopen=(label,open)=>[label,async({update,dispatch})=>dispatch(()=>update({open}))];
  const record=(label,fn)=>[label,async(step)=>{step.log.push([label,fn(step,probes[step.framework].owner,sources[step.framework])]);}];
  return {props,svelte,probes,set,owner,settle,reopen,record};
}
async function compare(b,steps) {
  const [e,a]=await both(OFactory,WorkspacePickerFactory,b.props,steps,{svelte:b.svelte});
  const expected=styleIds(e),actual=styleIds(a);
  expect(actual).toEqual(expected);
  return expected;
}
// Readers over a record: menu item texts, disabled flags, the probe, dialogs.
const find=(node,test,out=[])=>{
  if(!node||typeof node==='string') return out;
  if(Array.isArray(node)) {for(const child of node) find(child,test,out);return out;}
  if(node.tag===undefined) {for(const value of Object.values(node)) find(value,test,out);return out;}
  if(test(node)) out.push(node);
  for(const child of node.children) find(child,test,out);
  return out;
};
const text=node=>typeof node==='string'?node:node.children.map(text).join('');
const menuItems=record=>find(record,n=>n.attributes.role==='menuitem').map(text);
const disabledItems=record=>find(record,n=>n.attributes.role==='menuitem').map(n=>n.attributes.disabled!==undefined);
const hasFlow=record=>find(record,n=>n.attributes['data-testid']==='directory-flow').length>0;
const statusText=record=>find(record,n=>n.attributes.role==='status').map(text);
const alertText=record=>find(record,n=>n.attributes.role==='alert').map(text);
const dialogs=record=>find(record,n=>n.attributes.role==='dialog').length;
const search='input';
const menuitem=label=>async({queryAll,dispatch})=>{
  const node=queryAll('[role="menuitem"]').find(n=>n.textContent===label);if(!node) throw Error('no menuitem '+label);dispatch(()=>node.click());};
const button=label=>async({queryAll,dispatch})=>{
  const node=queryAll('button').find(n=>n.textContent===label);if(!node) throw Error('no button '+label);dispatch(()=>node.click());};
const focusName=(_step,_owner,sources)=>{const active=document.activeElement;
  return active===sources.anchor?'anchor':active?.getAttribute('role') ?? active?.tagName.toLowerCase();};

it('shows the sole workspace without search and clears a query when the list shrinks',async()=>{
  const alpha=workspace('alpha','Alpha'),beta=workspace('beta','Beta');
  const b=bench({items:[alpha]});
  const e=await compare(b,[b.set('two',s=>s.list.set(workspaceState([alpha,beta]))),['type Beta',typeInto(search,'Beta')],
    b.set('one',s=>s.list.set(workspaceState([alpha]))),b.set('two again',s=>s.list.set(workspaceState([alpha,beta])))]);
  expect(menuItems(e[0])).toEqual(['Alpha',ADD]);
  expect(find(e[0],n=>n.tag==='input')).toEqual([]);
  expect(menuItems(e[2])).toEqual(['Beta',ADD]);
  expect(menuItems(e[3])).toEqual(['Alpha',ADD]);
  expect(find(e[4],n=>n.tag==='input')[0].attributes.value ?? '').toBe('');
  expect(menuItems(e[4])).toEqual(['Alpha','Beta',ADD]);
});

it('leaves search unfocused on touch and focuses it on mouse and keyboard reopen',async()=>{
  const b=bench({items:[workspace('alpha','Alpha'),workspace('beta','Beta')]});
  const pointer=pointerType=>async({dispatch})=>{const anchor=document.body.querySelector('body > button');
    dispatch(()=>anchor.dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,pointerType})));};
  const e=await compare(b,[b.reopen('close',false),['touch',pointer('touch')],b.reopen('open touch',true),b.record('focus touch',focusName),
    b.reopen('close 2',false),['mouse',pointer('mouse')],b.reopen('open mouse',true),b.record('focus mouse',focusName),
    b.reopen('close 3',false),['touch 2',pointer('touch')],['enter',keydown('body > button','Enter')],b.reopen('open keyboard',true),
    b.record('focus keyboard',focusName)]);
  expect(e.at(-1).log.filter(x=>x[0].startsWith('focus'))).toEqual([['focus touch','body'],['focus mouse','searchbox'],['focus keyboard','searchbox']]);
});

it('filters the full list by displayed title and keeps matching workspaces in order',async()=>{
  const b=bench({items:[workspace('late','Later Release'),...Array.from({length:5},(_,i)=>workspace(`workspace-${i}`,`Other ${i}`)),
    workspace('early','Earlier release'),workspace('default-workspace')]});
  const e=await compare(b,[b.record('focus',focusName),['release',typeInto(search,'  rElEaSe  ')],['default',typeInto(search,'默认')],
    ['blank',typeInto(search,'  ')],['release again',typeInto(search,'release')],['down',keydown(search,'ArrowDown')],
    b.record('focus after down',({queryAll})=>queryAll('[role="menuitem"]').indexOf(document.activeElement)),
    ['pick',menuitem('Earlier release')]]);
  expect(e[1].log).toEqual([['focus','searchbox']]);
  expect(menuItems(e[2])).toEqual(['Later Release','Earlier release',ADD]);
  expect(menuItems(e[3])).toEqual(['默认工作区',ADD]);
  expect(menuItems(e[4])).toContain('Other 0');
  expect(e.at(-1).log).toEqual([['focus','searchbox'],['focus after down',0],['pick','early']]);
});

it('keeps the search and Add workspace available on a miss and clears the query on reopen',async()=>{
  const b=bench({items:[workspace('alpha','Alpha'),workspace('beta','Beta')]});
  const e=await compare(b,[['miss',typeInto(search,'missing')],['composing escape',keydown(search,'Escape',{isComposing:true})],
    ['enter',keydown(search,'Enter')],['tab',keydown(search,'Tab')],b.record('focus',focusName),
    ['escape on add',async({queryAll,dispatch})=>{const add=queryAll('[role="menuitem"]').find(n=>n.textContent===ADD);
      dispatch(()=>add.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})));}],
    b.record('focus after escape',focusName),b.reopen('close',false),b.reopen('reopen',true)]);
  expect(statusText(e[1])).toEqual(['未找到匹配的工作区']);
  expect(menuItems(e[1])).toEqual([ADD]);
  expect(hasFlow(e[3])).toBe(false);
  expect(e.at(-1).log).toEqual([['focus','menuitem'],['close'],['focus after escape','anchor']]);
  expect(menuItems(e.at(-1))).toEqual(['Alpha','Beta',ADD]);
  expect(statusText(e.at(-1))).toEqual([]);
});

it('shows the no-match status when the directory flow is unavailable',async()=>{
  const b=bench({items:[workspace('alpha','Alpha'),workspace('beta','Beta')],occupied:false});
  const e=await compare(b,[['miss',typeInto(search,'missing')],['tab',keydown(search,'Tab')],b.record('focus',focusName),['clear',typeInto(search,'')]]);
  expect(statusText(e[1])).toEqual(['未找到匹配的工作区']);
  expect(menuItems(e[1])).toEqual([]);
  expect(e.at(-1).log).toEqual([['focus','searchbox']]);
  expect(menuItems(e.at(-1))).toEqual(['Alpha','Beta']);
});

it('ranks name prefixes, substrings and fuzzy hits ahead of path matches',async()=>{
  const b=bench({items:[{...workspace('path','Archive'),path:'/projects/dsh/Archive'},workspace('fuzzy','deepseek-harness'),
    workspace('substring','Team DSH'),workspace('prefix','DSH release')]});
  const e=await compare(b,[['dsh',typeInto(search,'ＤＳＨ')],['enter',keydown(search,'Enter')]]);
  expect(find(e[0],n=>n.attributes['aria-label']==='清除搜索')).toEqual([]);
  expect(menuItems(e[1])).toEqual(['DSH release','Team DSH','deepseek-harness','Archive',ADD]);
  expect(e.at(-1).log).toEqual([['pick','prefix']]);
});

it('matches every query term across names and paths while ignoring accents',async()=>{
  const b=bench({items:[{...workspace('first','Café'),path:'/projects/first/Café'},{...workspace('second','Café'),path:'/checkouts/second/Café'}]});
  const e=await compare(b,[['terms',typeInto(search,'Cafe /checkouts/')],['enter',keydown(search,'Enter')]]);
  expect(menuItems(e[1])).toEqual(['Café second/Café',ADD]);
  expect(e.at(-1).log).toEqual([['pick','second']]);
});

it('filters same-title workspaces by a visible suffix or an undisplayed parent path',async()=>{
  const b=bench({items:[{...workspace('alpha','Shared'),path:'/projects/first/Shared'},{...workspace('beta','Shared'),path:'/checkouts/second/Shared'}]});
  const e=await compare(b,[['suffix',typeInto(search,'  SECOND/SH  ')],['parent',typeInto(search,'/checkouts/')],['pick',menuitem('Shared second/Shared')]]);
  expect(menuItems(e[1])).toEqual(['Shared second/Shared',ADD]);
  expect(menuItems(e[2])).toEqual(['Shared second/Shared',ADD]);
  expect(e.at(-1).log).toEqual([['pick','beta']]);
});

it('labels same-title Workspaces with distinguishing path suffixes and forwards the selected id',async()=>{
  const b=bench({items:[{...workspace('alpha','Shared'),path:'/one/a/Shared'},{...workspace('beta','Shared'),path:'/two/a/Shared'},workspace('gamma','Alone')]});
  const selected=bench({items:[workspace('alpha','Alpha'),workspace('beta','Beta')]});
  const e=await compare(b,[['pick',menuitem('Shared two/a/Shared')]]);
  expect(menuItems(e[0])).toEqual(['Shared one/a/Shared','Shared two/a/Shared','Alone',ADD]);
  expect(find(e[0],n=>n.attributes.title==='/two/a/Shared').map(text)).toEqual(['Shared two/a/Shared']);
  expect(e.at(-1).log).toEqual([['pick','beta']]);
  // selectedId marks one row (caller input forwarded to the Menu).
  const props=selected.props;
  selected.props=(...args)=>({...props(...args),selectedId:'beta'});
  const s=await compare(selected,[]);
  expect(find(s[0],n=>n.attributes.role==='menuitem'&&/selected/.test(n.attributes.class??'')).map(text)).toEqual(['Beta']);
});

it('opens the composed directory flow, adopts its picked path, and selects the returned Workspace',async()=>{
  const b=bench({created:{...workspace('adopted'),path:'/tmp/project',title:'project'}});
  const e=await compare(b,[['add',menuitem(ADD)],b.owner('picked',o=>o.onPicked('/tmp/project'))]);
  expect(hasFlow(e[0])).toBe(false);
  expect(hasFlow(e[1])).toBe(true);
  expect(e[1].log).toEqual([['close']]);
  expect(e.at(-1).log).toEqual([['close'],['create',{path:'/tmp/project'}],['pick','adopted']]);
  expect(hasFlow(e.at(-1))).toBe(false);
});

it('raises the flow straight from the anchor gesture when adding is the only entry',async()=>{
  const b=bench({items:[]});
  const e=await compare(b,[]);
  expect(find(e[0],n=>n.attributes.role==='menu')).toEqual([]);
  expect(menuItems(e[0])).toEqual([]);
  expect(e[0].log).toEqual([['close']]);
  expect(hasFlow(e[0])).toBe(true);
});

it('treats flow cancellation as a silent no-op',async()=>{
  const b=bench();
  const e=await compare(b,[['add',menuitem(ADD)],b.owner('cancel',o=>o.onCancel())]);
  expect(hasFlow(e.at(-1))).toBe(false);
  expect(e.at(-1).log).toEqual([['close']]);
  expect(dialogs(e.at(-1))).toBe(0);
});

it('reports a non-Error adoption failure in the folder-error surface and Choose again reopens the flow',async()=>{
  const b=bench({create:'reject-string'});
  const e=await compare(b,[['add',menuitem(ADD)],b.owner('picked',o=>o.onPicked('/one/project')),
    b.record('open after failure',(_s,owner)=>owner.open),['retry',button('重新选择')],b.record('open after retry',(_s,owner)=>owner.open)]);
  expect(dialogs(e[2])).toBe(1);
  expect(text(find(e[2],n=>n.attributes.role==='dialog')[0])).toContain('无法打开文件夹');
  expect(alertText(e[2])).toEqual(['permission denied']);
  expect(e.at(-1).log).toEqual([['close'],['create',{path:'/one/project'}],['open after failure',false],['close'],['open after retry',true]]);
});

it('disables every menu action from flow open through adoption, and reports busy to the flow',async()=>{
  const b=bench({create:'pending'});
  const e=await compare(b,[['add',menuitem(ADD)],b.owner('picked',o=>o.onPicked('/tmp/project')),
    b.record('busy',(_s,owner)=>owner.busy),b.settle('resolve',workspace('adopted')),b.record('busy after',(_s,owner)=>owner.busy)]);
  expect(disabledItems(e[1])).toEqual([true,true]);
  expect(disabledItems(e[2])).toEqual([true,true]);
  expect(find(e[2],n=>n.attributes['data-testid']==='directory-flow')[0].attributes['data-busy']).toBe('true');
  expect(e.at(-1).log).toEqual([['close'],['create',{path:'/tmp/project'}],['busy',true],['pick','adopted'],['busy after',false]]);
});

it('shows the flow-reported failure, and Cancel closes the folder-error surface',async()=>{
  const b=bench();
  const e=await compare(b,[['add',menuitem(ADD)],b.owner('error',o=>o.onError('no chooser installed')),['cancel',button('取消')]]);
  expect(alertText(e[2])).toEqual(['no chooser installed']);
  expect(hasFlow(e[2])).toBe(false);
  expect(dialogs(e.at(-1))).toBe(0);
  expect(e.at(-1).log).toEqual([['close']]);
});

it('waits to show its menu until an optional anchor is available',async()=>{
  const b=bench({anchored:false});
  const e=await compare(b,[]);
  expect(find(e[0],n=>n.attributes.role==='menu')).toEqual([]);
});

it('keeps the menu up while the list baseline is still in flight',async()=>{
  const b=bench({snapshot:workspaceState([],{phase:'pending',state:'loading'})});
  const e=await compare(b,[]);
  expect(statusText(e[0])).toEqual(['正在加载工作区…']);
  expect(hasFlow(e[0])).toBe(false);
  expect(find(e[0],n=>n.tag==='input')).toEqual([]);
  expect(menuItems(e[0])).toEqual([ADD]);
});

it('shows no popover at all when nothing is listed and nothing can be added',async()=>{
  const b=bench({items:[],occupied:false});
  const e=await compare(b,[]);
  expect(find(e[0],n=>n.attributes.role==='menu')).toEqual([]);
  expect(hasFlow(e[0])).toBe(false);
  expect(e[0].log).toEqual([]);
});

it('holds the anchor gesture while an adoption is still settling',async()=>{
  const b=bench({create:'pending'});
  const e=await compare(b,[['add',menuitem(ADD)],b.owner('picked',o=>o.onPicked('/tmp/project')),
    b.set('emptied',s=>s.list.set(workspaceState([]))),b.settle('resolve',workspace('adopted')),b.record('busy',(_s,owner)=>owner.busy)]);
  expect(e.at(-1).log.filter(x=>x[0]==='create')).toHaveLength(1);
  expect(e.at(-1).log.at(-1)).toEqual(['busy',false]);
});

it('hides the add entry while the hole is empty and shows it when a flow package activates later',async()=>{
  const b=bench({occupied:false});
  const e=await compare(b,[b.set('activate',s=>s.occupancy.set(true))]);
  expect(menuItems(e[0])).toEqual(['Alpha']);
  expect(menuItems(e[1])).toEqual(['Alpha',ADD]);
});

it('keeps Choose again inert while the flow occupant is gone, and snaps back a flow opened over an empty hole',async()=>{
  const b=bench({create:'reject'});
  const e=await compare(b,[['add',menuitem(ADD)],b.owner('picked',o=>o.onPicked('/one/project')),b.set('unload',s=>s.occupancy.set(false)),
    ['cancel',button('取消')]]);
  expect(alertText(e[2])).toEqual(['adoption failed']);
  expect(find(e[3],n=>n.tag==='button'&&text(n)==='重新选择')[0].attributes.disabled).toBeDefined();
  expect(disabledItems(e.at(-1))).toEqual([false]);
});

it('withdraws an open flow when its occupant unloads, re-enabling the menu actions',async()=>{
  const b=bench();
  const e=await compare(b,[['add',menuitem(ADD)],b.set('unload',s=>s.occupancy.set(false)),b.record('open',(_s,owner)=>owner.open)]);
  expect(hasFlow(e[1])).toBe(true);
  expect(e.at(-1).log.at(-1)).toEqual(['open',false]);
  expect(menuItems(e.at(-1))).toEqual(['Alpha']);
  expect(disabledItems(e.at(-1))).toEqual([false]);
});

// workspace-picker-factory.client.spec.tsx, menu arms: the listed Workspaces, the occupancy-gated add entry, and the
// creation hop before onPick (an existing pick creates nothing).
it('factory spec: lists the existing Workspaces and reports a chosen one through onPick without creating',async()=>{
  const b=bench();
  const e=await compare(b,[['pick',menuitem('Alpha')]]);
  expect(menuItems(e[0])).toEqual(['Alpha',ADD]);
  expect(e.at(-1).log).toEqual([['pick','alpha']]);
});

it('factory spec: the occupant pick is adopted (busy) before onPick reports the created Workspace',async()=>{
  const b=bench({create:'pending'});
  const created={...workspace('w-project'),title:'project',path:'/tmp/project'};
  const e=await compare(b,[['add',menuitem(ADD)],['probe pick',button('probe pick')],b.settle('resolve',created)]);
  expect(find(e[2],n=>n.attributes['data-testid']==='directory-flow')[0].attributes.disabled).toBeDefined();
  expect(e[2].log).toEqual([['close'],['create',{path:'/tmp/project'}]]);
  expect(e.at(-1).log).toEqual([['close'],['create',{path:'/tmp/project'}],['pick','w-project']]);
  expect(hasFlow(e.at(-1))).toBe(false);
});

it('factory spec: offers Add workspace only while a directory flow occupies the hole',async()=>{
  const b=bench({occupied:false});
  const e=await compare(b,[b.set('mount flow',s=>s.occupancy.set(true)),b.set('dispose flow',s=>s.occupancy.set(false))]);
  expect(e.map(menuItems)).toEqual([['Alpha'],['Alpha',ADD],['Alpha']]);
});
