// Shared fixtures of the ui2-core parity tests (app/src/composer, app/src/transcript-reasoning). A slot fixture gives
// both frameworks the same slot outlets: the Svelte side renders through the product dispatcher (slot-dispatch.js,
// ForwardSlot/SlotEntry) over a fixture host whose entries are probe components; the React side emits the DOM the
// product dispatcher emits for the same slots (outlet anchors with data-plugin/data-slot, list item anchors, the chain
// overlay fallback anchor, HOC children) around the same probe markup. Probe entries show their label and the named
// owner props they received.
import {boundRenderSlot,boundRenderSlotChain} from '../../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../../app/src/slot-elements.js';
import Probe from './ui2-core-probe.svelte';

const CONTENTS={display:'contents'};

/**
 * @param module - the caller's module name (outlets without an occupant carry it).
 * @param children - the caller's declared child slots ({key: {kind, scope}}).
 * @param entries - {key: [{label, keys, select?, entryKey?}]}: probe occupants per slot (`keys`: owner props shown).
 */
export function slotFixture(module,children,entries={}) {
  const occupants=new Map(Object.entries(entries).map(([key,list])=>[key,list.map(({label,keys=[],select,entryKey})=>({
    module:'probe',options:{id:label,key:entryKey},component:Probe,inject:()=>({label,keys}),
    select:select ?? (()=>null),
  }))]));
  const standard={props:{},hooks:{},keyedHooks:{}};
  const listeners=new Set();
  const host={root:{getSnapshot:()=>standard,subscribe:()=>()=>{}},storeOf:()=>undefined,specOf:key=>children[key],
    getVersion:()=>0,isLive:()=>true,entriesOf:key=>occupants.get(key) ?? [],entriesOfSlot:key=>occupants.get(key) ?? [],
    subscribe:listener=>{listeners.add(listener);return ()=>listeners.delete(listener);},
    reportEntryError:(key,entry,error)=>{throw error;}};
  const entry={module,children};
  const owners=[];
  const record=(key,owner,opts)=>owners.push([key,Object.keys(owner).sort(),opts?.only ?? opts?.entryKey]);
  return {
    host,entry,owners,
    /** Svelte context: the slot environment with the given scope binding. */
    context:(binding={...standard,key:'s1'})=>()=>new Map([[slotEnvironment,{host,binding}]]),
    svelte() {
      const render=boundRenderSlot(host,entry),chain=boundRenderSlotChain(host,entry);
      return {renderSlot:(key,owner,opts)=>{record(key,owner,opts);return render(key,owner,opts);},
        renderSlotChain:(key,owner,opts)=>{record(key,owner,opts);return chain(key,owner,opts);}};
    },
    react(React) {
      const anchor=(attributes,...content)=>React.createElement('div',{...attributes,style:CONTENTS},...content);
      const probe=(occupant,owner)=>{
        const {label,keys}=occupant.inject();
        const data=JSON.stringify(Object.fromEntries(keys.filter(key=>owner[key]!==undefined).map(key=>[key,owner[key]])));
        const shown=React.createElement('b',{'data-entry':label,'data-owner':data},label);
        if(owner.onActiveChange===undefined) return shown;
        return React.createElement(React.Fragment,null,shown,
          React.createElement('button',{type:'button','data-activate':'',onClick:()=>owner.onActiveChange(true)},label));
      };
      const renderSlot=(key,owner,opts={})=>{
        record(key,owner,opts);
        const spec=children[key];
        let list=occupants.get(key) ?? [];
        if(spec.kind==='hoc') return anchor({'data-plugin':module,'data-slot':key},opts.children);
        if(spec.kind==='keyed') list=list.filter(item=>item.options.key===opts.entryKey);
        if(spec.kind==='list') {
          if(opts.only!==undefined) list=list.filter(item=>item.options.id===opts.only);
          if(list.length===0) return anchor({'data-plugin':module,'data-slot':key},opts.fallback);
          return anchor({'data-slot':key},...list.map(item=>anchor({'data-plugin':'probe','data-slot-item':'',key:item.options.id},probe(item,owner))));
        }
        if(list.length===0) return anchor({'data-plugin':module,'data-slot':key},opts.fallback);
        return anchor({'data-plugin':'probe','data-slot':key},probe(list[0],owner));
      };
      const renderSlotChain=(key,owner,opts={})=>{
        record(key,owner,opts);
        const list=opts.fallbackOnly ? [] : occupants.get(key) ?? [];
        let elected=null,electedModule=module;
        for(const item of list) {
          const matched=item.select(owner);
          if(matched!==null) { elected=probe(item,{...owner,matched}); electedModule='probe'; break; }
        }
        const body=opts.overlay
          ? [React.createElement('div',{key:'f','data-plugin':module,'data-chain-overlay-fallback':key,
            style:{display:elected===null?'contents':'none'}},opts.fallback),elected && React.cloneElement(elected,{key:'e'})]
          : [elected ?? opts.fallback];
        return anchor({'data-plugin':electedModule,'data-slot':key},...body);
      };
      return {renderSlot,renderSlotChain};
    },
  };
}

/** A ResizeObserver stand-in that records observers; `fire()` reports every observed element. */
export function recordResizeObservers() {
  const observers=new Set();
  const Original=globalThis.ResizeObserver;
  globalThis.ResizeObserver=class {
    constructor(callback){this.callback=callback;this.targets=[];}
    observe(target,options){this.targets.push([target,options]);observers.add(this);}
    unobserve(){}
    disconnect(){observers.delete(this);}
  };
  return {
    observers,
    fire(){for(const observer of [...observers]) observer.callback(observer.targets.map(([target])=>({target})),observer);},
    restore(){globalThis.ResizeObserver=Original;},
  };
}
