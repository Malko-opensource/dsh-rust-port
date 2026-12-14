import React, {act,useSyncExternalStore} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {expect,it,vi} from 'vitest';
import {SettingsRoot as ReactSettings} from '../../upstream/adapters/packages/client/ui-settings-general/src/client/SettingsRoot.tsx';
import {SettingsSectionView as ReactSection} from '../../upstream/adapters/packages/client/ui-settings-general/src/client/SettingsSectionView.tsx';
import {createDocumentPortal as reactPortal} from '../../upstream/adapters/packages/client/ui-renderer/src/client/document-portal.tsx';
import {SettingsRoot} from '../../app/src/settings-views/SettingsRoot/index.js';
import {SettingsSectionView} from '../../app/src/settings-views/SettingsSectionView/index.js';
import {createDocumentPortal} from '../../app/src/renderer-host.js';
import {createSettingsShellStore} from '../../app/src/ported/packages/client/ui-settings-general/src/client/shell-store.ts';
import {createSnapshotStore} from '../../app/src/ported/packages/client/store/src/client/index.ts';
import {bindSnapshotSelector} from '../../app/src/sidebar-snapshot.js';
import {boundRenderFactorySlot,boundRenderSlot} from '../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../app/src/slot-elements.js';
import {mountComponent} from './mount.svelte.js';
import SlotProbe from './SlotProbe.svelte';

const rows=[{id:'general',label:'General'},{id:'models',label:'Models'}];
const children=Object.fromEntries(['launcher','notice','trigger','header','close','action','section.icon','onboarding'].map(name=>[
  'settings.'+name,{kind:['action','section.icon','onboarding'].includes(name)?'list':'single',scope:'root',inline:name==='section.icon'},
]));
const sectionSlot={'settings.section':{kind:'list',scope:'root'}};
function registry() {
  const definitions={...children,...sectionSlot};
  const entries=rows.map(({id})=>({module:id,options:{id},component:SlotProbe,inject:()=>({label:id})}));
  const published=name=>name==='settings.section'?entries:[];
  const definition={name:'settings.section.view',scope:'root',module:'settings',component:SettingsSectionView,children:sectionSlot};
  const retained=new Set();
  const host={root:createSnapshotStore({props:{},hooks:{},keyedHooks:{}}),getVersion:()=>0,subscribe:()=>()=>{},
    specOf:key=>definitions[key],entriesOf:published,entriesOfSlot:published,isLive:()=>true,storeOf:()=>undefined,
    subscribeFactory:()=>()=>{},getFactoryVersion:()=>0,factoryOf:name=>name===definition.name?definition:undefined,
    isFactoryLive:value=>value===definition,factoryStoreOf:()=>undefined,
    retainFactoryOccurrence:(_def,id)=>{retained.add(id);return ()=>retained.delete(id);},
  };
  return {host,retained};
}

it.runIf(process.platform==='win32')('opens the panel in the document, follows live section selection and restores focus like the original',async()=>{
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const scroll=Object.getOwnPropertyDescriptor(HTMLElement.prototype,'scrollIntoView');
  Object.defineProperty(HTMLElement.prototype,'scrollIntoView',{configurable:true,value:vi.fn()});
  try {
    for(const svelte of [false,true]){
      const target=document.createElement('div');
      document.body.append(target);
      const shell=createSettingsShellStore().create(),sections=createSnapshotStore(rows);
      const {host,retained}=registry(),caller={module:'settings',children};
      const selector=source=>svelte?bindSnapshotSelector(source):select=>select(useSyncExternalStore(source.subscribe,source.getSnapshot));
      const Portal=svelte?createDocumentPortal(document):reactPortal(document);
      const renderOriginal=(name,_props,opts)=>name==='settings.section'
        ?React.createElement('b',{'data-entry':opts.only},opts.only):opts?.fallback;
      const props={wide:true,t:key=>key,reconnect:vi.fn(),openDesktopUpdate:vi.fn(),actions:shell.actions,
        useStore:selector(shell),useSections:selector(sections),useOnboardingSteps:s=>s([]),
        useSessions:s=>s({phase:'loading',byId:{}}),useConnectionState:s=>s('connected'),
        useDesktopUpdate:s=>s({presentation:{phase:'idle'},opening:false,failed:false}),
        useDocumentPortal:()=>Portal,useShortcuts:s=>s([]),
        renderSlot:svelte?boundRenderSlot(host,caller):renderOriginal,
        renderFactorySlot:svelte?boundRenderFactorySlot(caller):(_name,input)=>React.createElement(ReactSection,{...input,renderSlot:renderOriginal}),
      };
      let dispose;
      try {
        if(svelte){
          const binding={key:undefined,props:{},hooks:{},keyedHooks:{}};
          dispose=mountComponent(SettingsRoot,target,props,new Map([[slotEnvironment,{host,binding}]])).destroy;
        }else{
          const root=createRoot(target);
          dispose=()=>act(()=>root.unmount());
          act(()=>root.render(React.createElement(ReactSettings,props)));
        }
        const dispatch=svelte?flushSync:act,trigger=target.querySelector('[aria-haspopup="dialog"]');
        const dialog=()=>document.querySelector('[data-shortcut-modal="settings"]');
        expect(dialog()).toBeNull();
        dispatch(()=>{trigger.focus();trigger.click();});
        expect(dialog().closest('[data-document-portal]').parentElement).toBe(document.body);
        expect(document.activeElement.textContent).toBe('General');
        expect(dialog().querySelector('[data-entry]').textContent).toBe('general');
        dispatch(()=>[...dialog().querySelectorAll('nav button')].find(x=>x.textContent==='Models').click());
        expect(dialog().querySelector('[aria-current="true"]').textContent).toBe('Models');
        expect(dialog().querySelector('[data-entry]').textContent).toBe('models');
        dispatch(()=>sections.set([rows[0]]));
        expect(dialog().querySelector('[data-entry]').textContent).toBe('general');
        if(svelte) expect(retained.size).toBe(1);
        dispatch(()=>sections.set([]));
        expect(dialog().querySelector('[data-entry]')).toBeNull();
        const escape=new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true});
        dispatch(()=>document.dispatchEvent(escape));
        expect(escape.defaultPrevented).toBe(true);
        expect(dialog()).toBeNull();
        expect(document.activeElement).toBe(trigger);
        expect(retained.size).toBe(0);
      } finally { await dispose?.();target.remove(); }
    }
  } finally {
    if(scroll) Object.defineProperty(HTMLElement.prototype,'scrollIntoView',scroll);
    else delete HTMLElement.prototype.scrollIntoView;
  }
});

