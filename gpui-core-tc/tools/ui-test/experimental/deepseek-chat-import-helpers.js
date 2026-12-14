// Helpers for the deepseek-chat-import parity tests: the original import-sessions.client.spec.tsx bench data, a
// file-chooser step, and a recording plugin context for mount.ts / register.js (returns events and the injected face).
import {createRawSnippet} from 'svelte';

const view=(id,title,sessionIds)=>({workspaceId:id,title,path:`/home/a/${title}`,sessionIds,
  createdAt:'2026-01-01T00:00:00.000Z',updatedAt:'2026-01-01T00:00:00.000Z'});
export const workspaces={items:[view('w1','project-one',['s-current']),view('w2','project-two',[])],
  archivedSessionIds:[],pinnedSessionIds:[],state:'idle',phase:'ready',error:null};
export function sessions(current) {
  const summary=(id,mainView)=>({id,displayTitle:id,running:false,blank:false,updatedAt:1,retainedBy:mainView?{mainView:1}:{}});
  return {ids:['other',current],byId:{other:summary('other',false),[current]:summary(current,true)},phase:'ready',projectionsBySession:{}};
}
export const RESULT={workspaceId:'w2',workspacePath:'/home/a/project-two',sessionIds:['s1','s2'],
  conversationCount:4,omittedByLimit:1,skipped:[{conversationId:'c4',title:null,reason:'conversation has no messages'}]};

/** The New-session row content the sidebar owner passes in: a React element or a Svelte snippet. */
export function rowContent(framework,React) {
  if(framework==='react') return React.createElement('span',{'data-testid':'new-session-content'},'New session');
  return createRawSnippet(()=>({render:()=>'<span data-testid="new-session-content">New session</span>'}));
}

/** Choose a file in the hidden input (React's file onChange listens to `change`). */
export const chooseFile=(files=[new File([new Uint8Array(2048)],'deepseek_data-2026-11-11.zip',{type:'application/zip'})])=>
  async({query,dispatch})=>dispatch(()=>{
    const input=query('input[type="file"]');
    Object.defineProperty(input,'files',{configurable:true,get:()=>files});
    input.dispatchEvent(new Event('change',{bubbles:true}));
  });

export async function recordImportMount(mount,{limits={ok:true,value:{maxUploadBytes:8}},refresh=async()=>{}}={}) {
  const events=[];let face;
  const ctx={
    effect(fn,label){events.push(['effect',label]);return fn();},
    remote:{async $mount(c){events.push(['remote.$mount',c?.package]);return async()=>{events.push(['remote.unmount']);};},
      deepseekChatImport:{limits:async()=>limits}},
    sessions:{refresh:async()=>{events.push(['sessions.refresh']);await refresh();}},
    logger:{warn:(...args)=>events.push(['warn',args[0],String(args[1])])},
    locale:{register(ns,dicts){events.push(['locale',ns,Object.keys(dicts).sort()]);return()=>{};}},
    slots:{inject(name,fn){events.push(['slots.inject',name]);fn();return()=>{};},
      register(options,component){const {inject,...rest}=options;face=inject();
        events.push(['slots.register',rest,(component?.name ?? '').replace(/^\$*|_?Svelte$|\[.*$/g,'')]);return()=>{};}},
    inject(list,fn){events.push(['inject',list]);fn(ctx);return {dispose:async()=>{events.push(['inject.dispose']);}};},
  };
  const dispose=await mount(ctx);
  return {events,face:()=>face,dispose:async()=>{await dispose();return events;}};
}
