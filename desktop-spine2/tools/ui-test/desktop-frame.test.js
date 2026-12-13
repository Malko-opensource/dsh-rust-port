import React,{act,useSyncExternalStore} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {expect,it,vi} from 'vitest';
import {SlotRegistry} from '../../app/src/desktop-renderer.js';
import {Context} from '../../app/src/ported/vendor/cordis/src/index.js';
import {createSnapshotStore} from '../../app/src/ported/packages/client/store/src/client/index.ts';
import {whenAllowed} from '../../app/src/client-modules/packages/api/remote-access/src/client/when-allowed.js';
import {packageIds,packagedImports} from '../../app/src/packaged-module-catalog.js';
import {createDocumentPortal} from '../../app/src/renderer-host.js';
import {installProductLocale} from '../../app/src/product-locale.js';
import {DocumentTitle as OriginalTitle} from '../../upstream/adapters/packages/client/ui-layout/src/client/DocumentTitle.tsx';
import {DocumentTitle} from '../../app/src/shell-views/DocumentTitle.js';
import {bindSnapshotSelector} from '../../app/src/sidebar-snapshot.js';
import RootOutlet from '../../app/src/RootOutlet.svelte';
import {mountComponent} from './mount.svelte.js';

it.runIf(process.platform==='win32')('selects and restores the title identically on main-session and global-panel transitions',async()=>{
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  const previous=document.title;
  try{
    for(const svelte of [false,true]){
      const target=document.createElement('div'),sessions=createSnapshotStore({byId:{}}),panel=createSnapshotStore({activePanelId:null});
      document.body.append(target);
      const project=source=>svelte?bindSnapshotSelector(source):select=>select(useSyncExternalStore(source.subscribe,source.getSnapshot));
      const props={productTitle:'Workbench',useSessions:project(sessions),usePanelInfo:project(panel)};
      let dispose;
      const run=svelte?flushSync:act;
      try{
        if(svelte)dispose=mountComponent(DocumentTitle,target,props).destroy;
        else{const root=createRoot(target);dispose=()=>act(()=>root.unmount());act(()=>root.render(React.createElement(OriginalTitle,props)));}
        expect(document.title).toBe('Workbench');
        run(()=>sessions.set({byId:{a:{id:'a',title:'Notes',retainedBy:{mainView:1}}}}));
        expect(document.title).toBe('Notes — Workbench');
        run(()=>panel.set({activePanelId:'plugins'}));
        expect(document.title).toBe('Workbench');
        run(()=>panel.set({activePanelId:null}));
        expect(document.title).toBe('Notes — Workbench');
      }finally{await dispose?.();target.remove();}
      expect(document.title).toBe('Workbench');
    }
  }finally{document.title=previous;}
});

it.runIf(process.platform==='win32')('connects layout, sidebar and settings registrations and withdraws the command and button together',async()=>{
  const ctx=new Context(),target=document.createElement('main'),commands=new Map();
  const settingsAccess=createSnapshotStore(false),createAccess=createSnapshotStore(false);
  const previous=document.documentElement.getAttribute('data-windows-titlebar');
  const scroll=Object.getOwnPropertyDescriptor(HTMLElement.prototype,'scrollIntoView');
  Object.defineProperty(HTMLElement.prototype,'scrollIntoView',{configurable:true,value:vi.fn()});
  vi.stubGlobal('innerWidth',1440);
  vi.stubGlobal('ResizeObserver',class{observe(){} disconnect(){}});
  document.documentElement.setAttribute('data-windows-titlebar','');
  document.body.append(target);
  let handle;
  try{
    const slots=new SlotRegistry(ctx);
    const locale=installProductLocale(ctx,{languages:['en']});
    slots.installLocale(locale);
    const binding={key:undefined,props:{},hooks:{},keyedHooks:{}};
    slots.installScope('session',{current:createSnapshotStore(binding),bindingSource:()=>createSnapshotStore(binding)});
    const Portal=createDocumentPortal(document);
    slots.provideRoot({props:{useDocumentPortal:()=>Portal},hooks:{sessions:createSnapshotStore({phase:'loading',byId:{}})},
      keyedHooks:{remoteAccess:action=>action==='session/create'?createAccess:settingsAccess}});
    ctx.provide('uiWorkspace',{startSession:vi.fn()});
    ctx.provide('shortcuts',{catalog:createSnapshotStore([]),register(command){
      commands.set(command.id,command);return ()=>commands.delete(command.id);
    }});
    ctx.provide('theme',{getTheme:()=>({active:{colorScheme:'light',tokens:{}},preference:'light',
      fontSizes:{text:14,code:14,terminal:14},fontFamilies:{text:'',code:'',terminal:''}})});
    ctx.provide('remote',{$host:{isLoopback:false}});
    ctx.provide('connection',{state:createSnapshotStore('connected')});
    ctx.provide('configForms',{developerTools:{enabled:createSnapshotStore(false)}});
    ctx.provide('modules',{entries:{releaseChange:createSnapshotStore(undefined)}});
    ctx.provide('remoteAccess',{whenAccess:(action,effect)=>whenAllowed(ctx,settingsAccess,effect,action)});
    for(const id of [packageIds.settingsGeneral,packageIds.sidebar,packageIds.layout]){
      const plugin=await packagedImports.get(id)();
      plugin.apply(ctx);
    }
    handle=mountComponent(RootOutlet,target,{registry:slots.hostFace(),owner:{}});
    const launcher=()=>target.querySelector('[data-slot="sidebar.settings"] button[aria-haspopup="dialog"]');
    const dialog=()=>document.querySelector('[data-shortcut-modal="settings"]');
    const toggle=target.querySelector('[data-sidebar-toggle]');
    flushSync(()=>toggle.click());
    const frame=target.querySelector('[data-sidebar-collapsed]');
    expect(frame.style.gridTemplateColumns.startsWith('0px ')).toBe(true);
    flushSync(()=>commands.get('sidebar.left.toggle').resolve({modal:null}).run());
    expect(frame.hasAttribute('data-sidebar-collapsed')).toBe(false);
    expect(launcher()).toBeNull();expect(commands.has('settings.open')).toBe(false);
    flushSync(()=>settingsAccess.set(true));
    await vi.waitFor(()=>expect(launcher()).toBeTruthy());
    flushSync(()=>{launcher().focus();launcher().click();});
    expect(dialog()?.querySelector('[aria-current="true"]')?.textContent).toBe(locale.bind('settings')('general.nav'));
    const command=commands.get('settings.open');
    flushSync(()=>command.resolve({modal:'settings'}).run());
    expect(dialog()).toBeNull();expect(document.activeElement).toBe(launcher());
    flushSync(()=>command.resolve({modal:null}).run());
    expect(dialog()).toBeTruthy();
    flushSync(()=>settingsAccess.set(false));
    await vi.waitFor(()=>expect(commands.has('settings.open')).toBe(false));
    expect(launcher()).toBeNull();expect(dialog()).toBeNull();
  }finally{
    try{await handle?.destroy();await ctx.fiber.dispose();}finally{
      target.remove();vi.unstubAllGlobals();
      if(previous===null)document.documentElement.removeAttribute('data-windows-titlebar');
      else document.documentElement.setAttribute('data-windows-titlebar',previous);
      if(scroll)Object.defineProperty(HTMLElement.prototype,'scrollIntoView',scroll);
      else delete HTMLElement.prototype.scrollIntoView;
    }
  }
});

it.runIf(process.platform==='win32')('matches the original grid, drawer and handles across viewport, toggle and fullscreen changes',async()=>{
  const {AppFrame:original}=await import('../../upstream/adapters/packages/client/ui-layout/src/client/AppFrame.tsx');
  const {AppFrame:converted}=await import('../../app/src/shell-views/AppFrame.js');
  const {slotEnvironment}=await import('../../app/src/slot-elements.js');
  const {createLayoutStore}=await import('../../app/src/client-modules/packages/client/ui-layout/src/client/stores.js');
  const before=document.documentElement.getAttribute('data-windows-titlebar');
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  vi.stubGlobal('ResizeObserver',class{observe(){} disconnect(){}});
  vi.stubGlobal('innerWidth',1440);
  try{
    for(const windows of [true,false]){
      if(windows)document.documentElement.setAttribute('data-windows-titlebar','');
      else document.documentElement.removeAttribute('data-windows-titlebar');
      const traces=[];
      for(const svelte of [false,true]){
        const target=document.createElement('div');document.body.append(target);
        const instance=createLayoutStore().create(),folded=createSnapshotStore(false);
        const select=source=>svelte?bindSnapshotSelector(source):choose=>choose(useSyncExternalStore(source.subscribe,source.getSnapshot));
        const props={actions:instance.actions,useStore:select(instance),useFoldedLandscape:select(folded),
          t:key=>key,usePanelInfo:choose=>choose({activePanelId:null}),useSessions:choose=>choose({byId:{}}),
          renderSlot:svelte?(slotKey,ownerProps,opts)=>({slotKey,ownerProps,opts}):()=>null};
        let dispose;
        try{
          if(svelte){
            const host={specOf:()=>undefined,subscribe:()=>()=>{}};
            dispose=mountComponent(converted,target,props,new Map([[slotEnvironment,{host}]])).destroy;
          }else{
            const root=createRoot(target);
            dispose=()=>act(()=>root.unmount());
            act(()=>root.render(React.createElement(original,props)));
          }
          const trace=[],actions=instance.actions,run=svelte?flushSync:act;
          for(const change of [()=>{},()=>actions.toggleSidebar(),()=>actions.toggleSidebar(),()=>actions.setViewportWidth(700),
            ()=>actions.toggleSidebar(),()=>actions.setViewportWidth(1100),()=>folded.set(true),()=>folded.set(false),
            ()=>actions.openRightbar(true,false),()=>actions.openRightbar(true,true),()=>actions.closeRightbar()]){
            run(change);
            const frame=target.querySelector('div[style*="grid-template-columns"]');
            trace.push({columns:frame.style.gridTemplateColumns,collapsed:frame.hasAttribute('data-sidebar-collapsed'),
              drawer:frame.hasAttribute('data-sidebar-drawer'),instant:frame.hasAttribute('data-sidebar-instant'),
              fullscreen:frame.hasAttribute('data-rightbar-fullscreen'),mask:!!frame.querySelector('[data-sidebar-mask]'),
              handles:[...frame.querySelectorAll('[data-side]')].map(e=>[e.dataset.side,e.style.left])});
          }
          traces.push(trace);
        }finally{await dispose?.();target.remove();}
      }
      expect(traces[1]).toEqual(traces[0]);
    }
  }finally{
    vi.unstubAllGlobals();
    if(before===null)document.documentElement.removeAttribute('data-windows-titlebar');
    else document.documentElement.setAttribute('data-windows-titlebar',before);
  }
});
