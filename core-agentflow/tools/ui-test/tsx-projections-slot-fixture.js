import {boundRenderSlot} from '../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../app/src/slot-elements.js';
import SlotProbe from './SlotProbe.svelte';
import {referenceDispatch} from './tsx-projections-slot-reference.js';

let original;
const mark=Symbol.for('dsh.test.slot-input');
export function projectedSlotFixture(framework,initial){
  if(!initial[mark])return;
  const listeners=new Set(),specs=new Map(),standard={props:{},hooks:{},keyedHooks:{}};
  const binding={...standard,key:'projected-session'};
  const occupant={module:'test-occupant',options:{id:'occupant'},component:SlotProbe};
  let entries=[];
  const host={root:{getSnapshot:()=>standard,subscribe:()=>()=>{}},storeOf:()=>undefined,
    specOf:key=>specs.get(key),getVersion:()=>0,isLive:()=>true,entriesOf:()=>entries,entriesOfSlot:()=>entries,
    subscribe:(_key,f)=>{listeners.add(f);return ()=>listeners.delete(f);}};
  const props=input=>Object.fromEntries(Object.entries(input).map(([key,value])=>{
    const record=input[mark];if(key!=='renderSlot'||!record)return [key,value];
    const {slots,round}=record;
    entries=round===1?[occupant]:[];
    slots.forEach(([key,spec])=>specs.set(key,spec));
    const module='original-case-'+round,entry={module,children:Object.fromEntries(slots)};
    if(framework==='Svelte')return [key,boundRenderSlot(host,entry)];
    original??=referenceDispatch();
    return [key,(slot,owner,opts)=>original(host,slot,owner,opts,binding,specs.get(slot),module)];
  }));
  return {props,context:new Map([[slotEnvironment,{host,binding}]]),listeners};
}
