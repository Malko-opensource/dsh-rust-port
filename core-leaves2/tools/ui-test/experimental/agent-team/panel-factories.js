// The Session panel Factories ('conversation.session.panel.details' and '.fold') for the agent-team parity tests: the
// markup the ORIGINAL team-board spec renders for them (team-board.client.spec.tsx:52-70), on the React side wrapped
// in the anchor the product FactoryOutlet emits, on the Svelte side as real factory occurrences of a fixture host.
import {boundRenderFactorySlot} from '../../../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../../../app/src/slot-elements.js';
import {createSnapshotStore} from '../../../../app/src/ported/packages/client/store/src/index.ts';
import PanelDetailsProbe from './PanelDetailsProbe.svelte';
import PanelFoldProbe from './PanelFoldProbe.svelte';

const MODULE='@deepseek-ai/dsh-client-ui-agent-team';
const COMPONENTS={'conversation.session.panel.details':PanelDetailsProbe,'conversation.session.panel.fold':PanelFoldProbe};
const definitions=new Map(Object.entries(COMPONENTS).map(([name,component])=>[name,{name,module:'probe',scope:'root',component}]));
const host={root:createSnapshotStore({props:{},hooks:{},keyedHooks:{}}),getVersion:()=>0,subscribe:()=>()=>{},
  specOf:()=>undefined,entriesOf:()=>[],entriesOfSlot:()=>[],isLive:()=>true,storeOf:()=>undefined,
  subscribeFactory:()=>()=>{},getFactoryVersion:()=>0,isFactoryLive:name=>definitions.has(name),factoryStoreOf:()=>undefined,
  factoryOf:name=>definitions.get(name),retainFactoryOccurrence:()=>()=>{},reportFactoryError:(name,definition,error)=>{throw error;}};
const caller={module:MODULE,children:{}};

/** Svelte context: a slot environment whose host serves the two panel Factories. */
export const context=()=>new Map([[slotEnvironment,{host,binding:{key:undefined,props:{},hooks:{},keyedHooks:{}}}]]);

/** `renderFactorySlot` for one framework. */
export function renderFactorySlot(framework,React,log) {
  if(framework==='svelte') {
    const render=boundRenderFactorySlot(caller);
    return (name,props,options)=>{log?.push(['factory',name]);return render(name,props,options);};
  }
  const h=React.createElement;
  return (name,input)=>{
    log?.push(['factory',name]);
    let body;
    if(name==='conversation.session.panel.details') {
      const {title,lines=[],status,facts=[]}=input;
      body=h('div',{'data-session-panel-details':''},
        title!==undefined && h('div',null,title),
        ...lines.map(line=>h('div',{key:line},line)),
        status!==undefined && h('div',{'data-state':status.state},status.label),
        facts.length>0 && h('div',null,facts.map(fact=>h('span',{key:fact.kind,'data-fact':fact.kind},fact.label))));
    } else {
      body=h('button',{type:'button','data-fold':'','aria-expanded':input.expanded,'aria-label':input.name,onClick:input.onToggle},input.label);
    }
    return h('div',{'data-plugin':'probe','data-slot-factory':name,style:{display:'contents'}},body);
  };
}
