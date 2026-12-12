// Shared fixtures of the liveshare parity tests (original React components vs app/src/experimental/liveshare).
import {translator} from './experimental-ui-kit.js';
import {en} from '../../../app/src/client-modules/packages/experimental/liveshare/src/client/locales.js';

export const ORIGINAL_CLIENT='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/';
export const t=translator(en);
export {en};

/** Pointer events the Tooltip anchors listen to (jsdom lacks PointerEvent). */
export const pointer=(selector,type)=>async({query,dispatch})=>{
  // React derives onPointerEnter/Leave from pointerover/out; Svelte listens to pointerenter/leave itself.
  const pair={pointerenter:'pointerover',pointerleave:'pointerout'}[type];
  dispatch(()=>{
    for(const [name,bubbles] of pair?[[pair,true],[type,false]]:[[type,true]]) {
      const event=new MouseEvent(name,{bubbles});
      Object.defineProperty(event,'pointerType',{value:'mouse'});
      query(selector).dispatchEvent(event);
    }
  });
};

/** Wait for queued promise callbacks (catalog reads, Remote calls) in either framework. */
export const settle=(rounds=5)=>async({dispatch,framework})=>{
  for(let i=0;i<rounds;i++){
    if(framework==='react') await dispatch(async()=>{await new Promise(r=>setTimeout(r));});
    else {await new Promise(r=>setTimeout(r));dispatch(()=>{});}
  }
};

/** Browser APIs jsdom lacks that the Tooltip primitives read on hover. */
export function stubHoverApis(vi) {
  vi.stubGlobal('matchMedia',query=>({matches:true,media:query,addEventListener(){},removeEventListener(){},addListener(){},removeListener(){}}));
  vi.stubGlobal('ResizeObserver',class{observe(){}unobserve(){}disconnect(){}});
}

/** First differing path between two normalized records (debug aid: set LIVESHARE_DIFF=1). */
export function firstDiff(a,b,path='') {
  if(a===b) return undefined;
  if(typeof a!=='object'||typeof b!=='object'||a===null||b===null) return {path,actual:a,expected:b};
  const keys=new Set([...Object.keys(a),...Object.keys(b)]);
  for(const key of keys){const found=firstDiff(a[key],b[key],path+'/'+key);if(found) return found;}
  return undefined;
}
export function report(actual,expected){
  if(process.env.LIVESHARE_DIFF){const d=firstDiff(actual,expected);if(d) console.log(JSON.stringify(d,null,1).slice(0,3000));}
}

/** Step that logs every input's live value and checked state. */
export const inputValues=async({queryAll,log})=>{log.push(['inputs',queryAll('input').map(i=>i.type==='checkbox'?i.checked:i.value)]);};

/**
 * Wait for one jsdom rendering update. jsdom runs the HTML focus fixup (a focused control that became disabled
 * loses focus to <body>, firing blur) on its rendering-update timer, not synchronously; without this wait whether
 * the fixup has run by the snapshot depends on machine load.
 */
export const renderingUpdate=async({dispatch,framework})=>{
  const frame=()=>new Promise(resolve=>{requestAnimationFrame(()=>resolve());});
  if(framework==='react') await dispatch(async()=>{await frame();});
  else {await frame();dispatch(()=>{});}
};
/** Step that logs which element holds focus (tag, aria-label, text) so both frameworks' focus is compared. */
export const activeElement=async({log})=>{
  const node=document.activeElement;
  log.push(['active',node===document.body||node===null?'body':[node.tagName.toLowerCase(),node.getAttribute('aria-label')??node.getAttribute('role')??(node.textContent??'').slice(0,40)]]);
};

/**
 * A recording client context for comparing plugin registration: effects (by label), slot injections and
 * registrations (options without components; `inject`/`select` functions are called with probe arguments),
 * child plugins (applied recursively with their names and inject lists), service reads and Remote mounts.
 */
export function recordingContext({viewer=false,services={}}={}) {
  const log=[];
  const describe=(options)=>Object.fromEntries(Object.entries(options).map(([k,v])=>[k,typeof v==='function'?`fn(${v.length})`:v]));
  const make=(path)=>{
    const ctx={
      effect(fn,label){log.push([path,'effect',label]);const dispose=fn();return Object.assign(async()=>{},{dispose});},
      get(name){log.push([path,'get',name]);return services[name];},
      locale:{register(ns,dicts){log.push([path,'locale.register',ns,Object.keys(dicts).sort()]);return()=>{};},bind:()=>(key)=>key,subscribe:()=>()=>{}},
      slots:{
        inject(name,fn){log.push([path,'slots.inject',name]);const result=fn();if(result&&typeof result.next==='function') for(const _ of result){/* drain */}return()=>{};},
        register(options,component){log.push([path,'slots.register',describe(options),component]);
          if(typeof options.select==='function') log.push([path,'select',options.select({source:{kind:'user',principal:{kind:'share-viewer',shareId:'s',actor:{subjectId:'sub'}}}}),options.select({source:{kind:'user'}})]);
          return()=>{};},
      },
      remote:{async $mount(contribution){log.push([path,'remote.$mount',contribution?.package??Object.keys(contribution??{}).length>0]);return async()=>{};},
        liveshareShares:services.liveshareShares,session:services.session},
      inject(names,fn){log.push([path,'inject',names]);fn(ctx);return{dispose:async()=>{}};},
      plugin(plugin){
        const child=make(path+'/'+(plugin.name||'anonymous'));
        log.push([path,'plugin',plugin.name||'anonymous',plugin.inject??[]]);
        const run=typeof plugin==='function'?plugin(child):plugin.apply(child);
        const done=Promise.resolve(run);
        return Object.assign(done,{dispose:async()=>{log.push([path,'plugin.dispose',plugin.name||'anonymous']);}});
      },
    };
    return ctx;
  };
  return {ctx:make('root'),log,viewer};
}

/**
 * Controlled-prop harness: `harness.reset(log)` (call inside a props factory) starts a fresh queue for the
 * framework being rendered; `harness.set(name, prop)` builds a callback that logs `[name, value]` and queues
 * `{[prop]: value}`; the `harness.flush` step feeds queued values back as props, like an owner's state would.
 */
export function controlled() {
  let queue=[],log=[];
  return {
    reset(next){queue=[];log=next;},
    set:(name,prop)=>value=>{log.push([name,value]);if(prop) queue.push({[prop]:value});},
    flush:async({update})=>{for(const next of queue.splice(0)) update(next);},
  };
}
