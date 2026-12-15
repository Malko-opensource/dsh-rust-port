// Shared fixtures of the client-ui-voice-input, client-ui-read-aloud, client-ui-cot-translation and
// client-ui-claude-code-mods parity tests (original React components vs app/src/experimental/<package>).
export const ORIGINAL_EXPERIMENTAL='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/';

/** Pointer events the Tooltip anchors listen to (jsdom lacks PointerEvent). */
export const pointer=(selector,type)=>async({query,dispatch})=>{
  // React derives onPointerEnter/Leave from pointerover/out; Svelte listens to pointerenter/leave itself.
  const pair={pointerenter:'pointerover',pointerleave:'pointerout'}[type];
  dispatch(()=>{
    for(const [name,bubbles] of pair?[[pair,true],[type,false]]:[[type,true]]) {
      const event=new MouseEvent(name,{bubbles});
      Object.defineProperty(event,'pointerType',{value:'mouse'});
      (typeof selector==='function'?selector(query):query(selector)).dispatchEvent(event);
    }
  });
};

/** Wait for queued promise callbacks and timers of zero delay in either framework. */
export const settle=(rounds=5)=>async({dispatch,framework})=>{
  for(let i=0;i<rounds;i++){
    if(framework==='react') await dispatch(async()=>{await new Promise(r=>setTimeout(r));});
    else {await new Promise(r=>setTimeout(r));dispatch(()=>{});}
  }
};

/** Browser APIs jsdom lacks that Tooltip and animation code read. */
export function stubBrowserApis(vi) {
  vi.stubGlobal('matchMedia',query=>({matches:true,media:query,addEventListener(){},removeEventListener(){},addListener(){},removeListener(){}}));
  vi.stubGlobal('ResizeObserver',class{observe(){}unobserve(){}disconnect(){}});
  vi.stubGlobal('requestAnimationFrame',()=>1);
  vi.stubGlobal('cancelAnimationFrame',()=>{});
}

/** Fire `change` on a select after choosing a value (React's onChange on select listens to `change`). */
export const choose=(selector,value)=>async({query,dispatch})=>{
  dispatch(()=>{
    const select=query(selector);
    select.value=value;
    select.dispatchEvent(new Event('change',{bubbles:true}));
  });
};

/** Run a raw DOM action inside the framework's flush. */
export const act=fn=>async(api)=>{api.dispatch(()=>fn(api));};

/** A Remote stream that yields nothing and ends when disposed (Host readiness/status mirrors). */
function idleStream() {
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){await ended;},dispose:async()=>{end();}};
}

/**
 * Record what a client plugin entry registers: effect labels, locale namespaces and dictionaries, injected service
 * lists, slot injections and registrations (options without functions, the inject face's keys and hook names, the
 * component's name), Remote mounts and event subscriptions. `remote` supplies per-namespace methods.
 */
export async function recordRegistration(mount,{remote={},configForm}={}) {
  const events=[];
  const componentName=component=>(component?.name ?? '').replace(/^\$*|_?Svelte$|\[.*$/g,'');
  const faceOf=face=>{
    if(typeof face!=='function') return undefined;
    const value=face('session-1');
    return {keys:Object.keys(value).sort(),hooks:Object.keys(value.hooks??{}).sort()};
  };
  const remoteRoot={
    async $mount(contribution){events.push(['remote.$mount',typeof contribution]);return async()=>{events.push(['remote.unmount']);};},
    $on(name){events.push(['remote.$on',name]);return ()=>{};},
    $stream(options){events.push(['remote.$stream',options.name]);return idleStream();},
    ...remote,
  };
  const scope=label=>({
    fiber:{uid:1},
    logger:{warn(){},error(){},info(){}},
    get:()=>undefined,
    effect(fn,name){events.push(['effect',label,name]);return fn();},
    on(name){events.push(['on',label,name]);return ()=>{};},
    locale:{register(ns,dicts){events.push(['locale',ns,Object.keys(dicts).sort()]);return ()=>{};},bind:ns=>key=>ns+':'+key,
      subscribe:()=>()=>{},getSnapshot:()=>({active:'en'})},
    remote:remoteRoot,
    configForms:{get(name){events.push(['configForms.get',name]);return configForm;}},
    slots:{
      inject(name,fn){events.push(['slots.inject',label,name]);fn();return ()=>{};},
      register(options,component){
        const {inject:face,label:text,store,...rest}=options;
        events.push(['slots.register',label,JSON.parse(JSON.stringify(rest)),faceOf(face),componentName(component)]);
        return ()=>{};
      },
    },
    inject(list,fn){
      events.push(['inject',label,list]);
      const done=Promise.resolve().then(()=>fn(scope('child'))).then(()=>{});
      return Object.assign(done,{dispose:async()=>{events.push(['inject.dispose',list]);}});
    },
  });
  const dispose=await mount(scope('root'));
  await dispose?.();
  return events;
}

/**
 * The kit's snapshots read attributes only; a controlled select/input value lives in the DOM property. `withValues`
 * follows the initial render and every step with a step that logs each form control's live value (and checked
 * state), so the logged values are compared exactly between the original and the port.
 */
const recordValues=async({queryAll,log})=>{
  log.push(['values',queryAll('select, input, textarea').map(control=>
    [control.tagName.toLowerCase(),control.value,control.type==='checkbox'||control.type==='radio'?control.checked:undefined])]);
};
export const withValues=steps=>[['values',recordValues],...steps.flatMap(step=>[step,[step[0]+' / values',recordValues]])];
