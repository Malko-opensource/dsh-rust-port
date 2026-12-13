import React, {act} from 'react';
import {createRoot} from 'react-dom/client';
import {flushSync} from 'svelte';
import {afterEach,beforeAll,describe,expect,it,vi} from 'vitest';
import {mountComponent} from './mount.svelte.js';
import * as indicatorOriginal from '../../upstream/adapters/packages/client/ui-settings-general/src/client/DesktopUpdateIndicator.tsx';
import * as indicatorPort from '../../app/src/settings-views/DesktopUpdateIndicator/index.js';
import {DeveloperToolsRow as reactDeveloper} from '../../upstream/adapters/packages/client/ui-settings-general/src/client/DeveloperToolsRow.tsx';
import {DeveloperToolsRow as svelteDeveloper} from '../../app/src/settings-views/DeveloperToolsRow/index.js';
import {SettingsDocumentAction as reactAction} from '../../upstream/adapters/packages/client/ui-settings-general/src/client/SettingsDocumentAction.tsx';
import {SettingsDocumentAction as svelteAction} from '../../app/src/settings-views/SettingsDocumentAction/index.js';

const disposers=[];
const t=(key,params)=>key+(params?.percent===undefined?'':' '+params.percent);
beforeAll(()=>{globalThis.IS_REACT_ACT_ENVIRONMENT=true;});
afterEach(async()=>{
  while(disposers.length) await disposers.pop()();
  document.body.replaceChildren();
});
for (const [framework,views,Developer,Action] of [
  ['React',indicatorOriginal,reactDeveloper,reactAction],['Svelte',indicatorPort,svelteDeveloper,svelteAction]
]) describe(framework+' desktop settings',()=>{
  const reactive=framework==='Svelte';
  const dispatch=reactive?flushSync:act;
  function open(Component,props) {
    const target=document.createElement('div');
    document.body.append(target);
    if(reactive) {
      const handle=mountComponent(Component,target,props);
      disposers.push(handle.destroy);
      return {target,update:handle.update};
    }
    const root=createRoot(target);
    disposers.push(()=>act(()=>root.unmount()));
    const update=next=>{props={...props,...next};act(()=>root.render(React.createElement(Component,props)));};
    update({});
    return {target,update};
  }
  it('keeps downloading actionable and applies width, connection and bridge-state visibility',()=>{
    const onOpen=vi.fn();
    const view=presentation=>({presentation,opening:false,failed:false});
    const app=open(views.DesktopUpdateIndicator,{wide:true,hidden:false,t,onOpen,view:view({phase:'idle'})});
    const button=()=>app.target.querySelector('button');
    expect(button()).toBeNull();
    for(const [phase,label,disabled] of [
      ['checking','checking',true],['available','available',false],['verifying','verifying',true],
      ['downloading','progress 53',false],['installing','installing',true],['error','retry',false],
    ]) {
      app.update({view:view({phase,percent:53})});
      const before=onOpen.mock.calls.length;
      expect(button().getAttribute('aria-label')).toBe('desktop.update.'+label);
      expect(button().getAttribute('aria-disabled')).toBe(String(disabled));
      dispatch(()=>button().click());
      expect(onOpen.mock.calls.length).toBe(before+Number(!disabled));
    }
    app.update({view:{...view({phase:'downloading'}),opening:true}});
    expect(button().getAttribute('aria-disabled')).toBe('true');
    app.update({hidden:true});expect(button()).toBeNull();
    app.update({hidden:false,wide:false});expect(button()).toBeNull();
    app.update({wide:true,view:view({phase:'idle',configurationError:'cleanup'})});
    expect(button().getAttribute('aria-label')).toBe('desktop.channel.unavailable');
    app.update({view:{failed:true,opening:false},t:key=>'fr/'+key});
    expect(button().getAttribute('aria-label')).toBe('fr/desktop.update.retry');
    const update=phase=>select=>select(view({phase}));
    const badge=open(views.DesktopUpdateBadge,{useDesktopUpdate:update('ready'),useConnectionState:s=>s('disconnected'),t});
    const icon=()=>badge.target.querySelector('[role="img"]');
    expect(icon()).toBeNull();
    badge.update({useDesktopUpdate:update('installing')});expect(icon().getAttribute('aria-label')).toBe('desktop.update.installing');
    badge.update({useConnectionState:s=>s('connected'),useDesktopUpdate:update('ready')});expect(icon()).toBeTruthy();
  });

  it('derives switch state from the accepted preference and recovers after a rejected change',async()=>{
    const change=Promise.withResolvers(),setEnabled=vi.fn(()=>change.promise);
    const app=open(Developer,{useDeveloperTools:s=>s(false),t,setEnabled});
    const toggle=()=>app.target.querySelector('[role="switch"]');
    dispatch(()=>toggle().click());
    expect(setEnabled).toHaveBeenCalledWith(true);
    expect(toggle().disabled).toBe(true);
    expect(toggle().getAttribute('aria-checked')).toBe('false');
    const reject=async()=>{change.reject(Error('failed'));await change.promise.catch(()=>{});await Promise.resolve();};
    if(reactive) {await reject();flushSync();} else await act(reject);
    expect(app.target.querySelector('[role="alert"]').textContent).toBe('developerTools.error');
    expect(toggle().disabled).toBe(false);
  });

  it('loads each controller on identity change, including when the action is hidden',()=>{
    const first={load:vi.fn(),open:vi.fn()},second={load:vi.fn(),open:vi.fn()};
    const state=(status,opening,error)=>s=>s({status,opening,error});
    const app=open(Action,{controller:first,useSnapshot:state('idle',false,null),t});
    expect(first.load).toHaveBeenCalledTimes(1);
    expect(app.target.querySelector('button')).toBeNull();
    app.update({controller:second,useSnapshot:state('ready',true,'failed')});
    expect(second.load).toHaveBeenCalledTimes(1);
    expect(app.target.querySelector('button').disabled).toBe(true);
    expect(app.target.querySelector('[role="alert"]').textContent).toBe('openDocument.error');
    app.update({useSnapshot:state('ready',false,null)});
    dispatch(()=>app.target.querySelector('button').click());
    expect(second.open).toHaveBeenCalledTimes(1);
    expect(second.load).toHaveBeenCalledTimes(1);
  });
});
