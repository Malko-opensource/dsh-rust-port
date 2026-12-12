import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import React,{act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync,tick} from 'svelte';
import ts from 'typescript';
import {it,expect} from 'vitest';
import {root} from '../convert.mjs';
import projections from '../../upstream/translated.json';
import {createSnapshotStore} from '../../app/src/ported/packages/client/store/src/client/index.ts';
import {bindSnapshotSelector as bindPort} from '../../app/src/sidebar-snapshot.js';
import {bindSnapshotSelector as bindOriginal} from '../../upstream/adapters/packages/client/ui-renderer/src/client/bind.ts';
import {boundRenderSlot,boundRenderFactorySlot} from '../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../app/src/slot-elements.js';
import {mountComponent} from './mount.svelte.js';
import Probe from './tsx-projections-slots-probe.svelte';

const ports=import.meta.glob('../../app/src/projected-ui/**/*.svelte');
// Compare these complete function bodies without importing a partial original
// module and executing its unrelated JS initializers or React hooks.
function sourceComponent(path,name,locals=[]){
  const row=projections.uiProjections.find(r=>r.path===path),component=row.components.find(c=>c.name===name);
  const source=readFileSync(resolve(root,row.source),'utf8');
  const file=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  const codes=[...locals,name].map(id=>{
    const fn=file.statements.find(s=>ts.isFunctionDeclaration(s)&&s.name?.text===id),statements=fn?.body.statements;
    if(!statements?.length||!ts.isReturnStatement(statements.at(-1))||
      !statements.slice(0,-1).every(s=>ts.isVariableStatement(s)&&s.declarationList.flags&ts.NodeFlags.Const))
      throw Error('Dispatch fixture changed '+id);
    return fn.getText(file).replace(/^export\s+/,'');
  });
  const body=ts.transpileModule(codes.join('\n'),{fileName:path,
    compilerOptions:{module:ts.ModuleKind.None,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.React}}).outputText;
  const fns=Function('React',body+'\nreturn {'+[...locals,name].join(',')+'};')(React);
  return {source:fns[name],fns,load:ports['../../'+component.target],localTarget:id=>ports['../../'+row.components.find(c=>c.name===id).target]};

}

it.runIf(process.platform==='win32')('actual slot and factory forwarding bodies follow owner changes, reselect entries and release their subscriptions',async()=>{
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const cases=[
    ['packages/client/ui-session-panel/src/client/EnvironmentSection.tsx','EnvironmentSection','renderSlot','conversation.session.panel.environment.row'],
    ['packages/client/ui-chat/src/client/chat/ReasoningContent.tsx','DefaultReasoningBody','renderFactorySlot','conversation.chat.reasoning.content'],
  ];
  for(const [path,name,field,key] of cases){
    const pair=sourceComponent(path,name),Port=(await pair.load()).default;
    const factory=field==='renderFactorySlot';
    const reactTarget=document.createElement('section'),target=document.createElement('section');
    document.body.append(reactTarget,target);
    const reference=createRoot(reactTarget),listeners=new Set(),occurrences=new Set(),selections=[[],[]];
    let live=true,version=0,handle;
    const spec={kind:'single',scope:'root'};
    const binding={props:{},hooks:{},keyedHooks:{}};
    const entry={module:'example',options:{id:'item'},component:Probe};
    const definition={name:key,scope:'root',module:'example',component:Probe};
    const caller={module:'caller',children:{[key]:spec}};
    const watch=(_key,notify)=>{listeners.add(notify);return ()=>{listeners.delete(notify);};};
    const host={root:createSnapshotStore(binding),getVersion:()=>version,getFactoryVersion:()=>version,
      subscribe:watch,subscribeFactory:watch,isLive:()=>true,specOf:n=>n===key?spec:undefined,
      entriesOf:n=>n===key&&live?[entry]:[],entriesOfSlot:n=>n===key&&live?[entry]:[],storeOf:()=>undefined,
      factoryOf:n=>n===key&&live?definition:undefined,isFactoryLive:d=>d===definition&&live,factoryStoreOf:()=>undefined,
      retainFactoryOccurrence:(_d,id)=>{occurrences.add(id);return ()=>occurrences.delete(id);}};
    const used=factory?boundRenderFactorySlot(caller):boundRenderSlot(host,caller);
    const reactRender=(name,input)=>{selections[0].push([name,input]);return live?React.createElement('button',
      {type:'button','data-owner':input.presentation??input.text,'data-running':input.running,onClick:input.dismissOverlay},input.presentation??input.text):null;};
    const nativeRender=(name,input)=>{selections[1].push([name,input]);return used(name,input);};
    const getButton=el=>el.querySelector('button');
    let clicks=0;
    const dismissOverlay=()=>{clicks++;};
    function update(label,running){
      const owner=factory?{text:label,running}:{presentation:label,dismissOverlay};
      act(()=>reference.render(React.createElement(pair.source,{...owner,[field]:reactRender})));
      if(!handle)handle=mountComponent(Port,target,{...owner,[field]:nativeRender},new Map([[slotEnvironment,{host,binding}]]));
      else handle.update({...owner,[field]:nativeRender});
      expect(selections[1].at(-1)).toEqual(selections[0].at(-1));
      expect(selections[1].at(-1)).toEqual([key,owner]);
    }
    function compare(){
      const a=getButton(reactTarget),b=getButton(target);
      expect(b?.getAttribute('data-owner')).toBe(a?.getAttribute('data-owner'));
      expect(b?.getAttribute('data-running')).toBe(a?.getAttribute('data-running'));
      expect(b?.textContent).toBe(a?.textContent);
    }
    try{
      update(factory?'first':'docked',false);compare();
      const before=getButton(target);expect(before).toBeTruthy();
      update(factory?'second':'overlay',true);compare();expect(getButton(target)).toBe(before);
      if(!factory){getButton(target).click();getButton(reactTarget).click();expect(clicks).toBe(2);}
      for(const next of [false,true]){
        live=next;version++;
        flushSync(()=>{for(const notify of [...listeners])notify();});
        update(factory?'second':'overlay',true);compare();
        expect(Boolean(getButton(target))).toBe(live);
        if(factory)expect(occurrences.size).toBe(Number(live));
      }
    }finally{
      await handle?.destroy();act(()=>reference.unmount());await tick();
      expect(occurrences.size).toBe(0);expect(listeners.size).toBe(0);
      target.remove();reactTarget.remove();
    }
  }
});

it.runIf(process.platform==='win32')('the real child-session panel forwards live source selections and the original factory-local view identity',async()=>{
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const child='FixedChatConversationView',path='packages/client/ui-subagent/src/client/sidebar-chat/index.tsx';
  const pair=sourceComponent(path,'ConversationSlotPanel',[child]);
  const Port=(await pair.load()).default,Selected=(await pair.localTarget(child)()).default;
  function owner(value){
    const subscribers=new Set();
    return {getSnapshot:()=>value,subscribe:f=>{subscribers.add(f);return ()=>{subscribers.delete(f);};},
      set(next){value=next;for(const f of [...subscribers])f();},count:()=>subscribers.size};
  }
  const traces=[];
  for(const native of [false,true]){
    const target=document.createElement('section');document.body.append(target);
    const initial={blank:true,awaitingFirstTurn:true,promptAttempted:false,openState:'loading',running:false};
    const session=owner(initial),conversation=owner({activeTargets:new Set()}),sessions=owner({byId:{}});
    const binding={key:'session',ctx:{},props:{},hooks:{},keyedHooks:{}};
    const def={name:'conversation.content',module:'fixture',scope:'session-maybe',slots:{views:{scope:'session'}},component:Probe};
    const host={root:createSnapshotStore({props:{},hooks:{},keyedHooks:{}}),subscribeFactory:()=>()=>{},getFactoryVersion:()=>0,
      factoryOf:key=>key===def.name?def:undefined,isFactoryLive:d=>d===def,retainFactoryOccurrence:()=>()=>{},factoryStoreOf:()=>undefined};
    const select=native?bindPort:bindOriginal;
    const kit={sessionId:'session',openWorkspace:()=>{},useSession:select(session),useConversation:select(conversation),useSessions:select(sessions)};
    const bound=boundRenderFactorySlot({module:'sidebar-chat'}),rendered=[];
    const props={...kit,renderFactorySlot:(key,input,opts)=>{
      expect(key).toBe(def.name);expect(input.onWorkspaceSelected).toBe(kit.openWorkspace);
      expect(opts.slots.views).toBe(native?Selected:pair.fns[child]);
      return native?bound(key,input,opts):React.createElement('button',{'data-phase':input.phase,'data-hero':input.hero});
    }};
    let dispose;
    try{
      if(native)dispose=mountComponent(Port,target,props,new Map([[slotEnvironment,{host,binding}]])).destroy;
      else{const r=createRoot(target);act(()=>r.render(React.createElement(pair.source,props)));dispose=()=>act(()=>r.unmount());}
      const update=native?flushSync:act;
      for(const step of [()=>{},()=>sessions.set({byId:{session:{blank:true}}}),
        ()=>session.set({...initial,openState:'open'}),()=>conversation.set({activeTargets:new Set(['one'])}),
        ()=>sessions.set({byId:{}})]){
        update(step);
        const node=target.querySelector('button');expect(node).toBeTruthy();
        rendered.push([node.getAttribute('data-phase'),node.getAttribute('data-hero')]);
        for(const observed of [session,conversation,sessions])expect(observed.count()).toBe(1);
      }
      expect(rendered.map(r=>r[0])).toEqual(['settling','hero','hero','active','active']);traces.push(rendered);
    }finally{
      await dispose?.();await tick();target.remove();
      for(const observed of [session,conversation,sessions])expect(observed.count()).toBe(0);
    }
  }
  expect(traces[1]).toEqual(traces[0]);
});
