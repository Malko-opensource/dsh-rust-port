// Shared steps for the session-inspector parity tests (original React views vs app/src/experimental/session-inspector).
/** Toggle a <details> element the way the original specs do: set `open`, then fire `toggle`. */
export const toggleDetails=(pick,open=true)=>async({queryAll,dispatch})=>{
  dispatch(()=>{const branch=pick(queryAll('details'));branch.open=open;branch.dispatchEvent(new Event('toggle'));});
};
/** Fire a pointer-like event with the given fields on the first match of `selector`. */
export const pointer=(selector,type,fields)=>async({query,dispatch})=>{
  dispatch(()=>{
    const event=new Event(type,{bubbles:true,cancelable:true});
    Object.assign(event,{pointerId:1,button:0,clientY:300,...fields});
    query(selector).dispatchEvent(event);
  });
};
/** Install capture bookkeeping on an element (jsdom has no pointer capture) and stub layout boxes. */
export const fakeCapture=(selector,captures)=>async({query})=>{
  Object.assign(query(selector),{
    setPointerCapture:id=>{captures.add(id);},hasPointerCapture:id=>captures.has(id),releasePointerCapture:id=>{captures.delete(id);},
  });
};
export const stubRect=(pick,rect)=>async(env)=>{
  const element=pick(env);
  element.getBoundingClientRect=()=>rect;
};
// app/src/primitives/DocumentPortal.svelte leaves the whitespace between its <template> marker and the moved portal
// layer in the owner; it is not part of the ported component's output.
const dropPortalGap=node=>{
  if(Array.isArray(node)) return node.filter((child,index)=>!(child===' '&&node[index-1]?.tag==='template')).map(dropPortalGap);
  if(node&&typeof node==='object') return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,dropPortalGap(v)]));
  return node;
};
/** Generated anchor names embed React useId / Svelte $props.id(): compare them by first-seen order. */
export function stableAnchors(record) {
  const seen=new Map();
  return dropPortalGap(JSON.parse(JSON.stringify(record).replace(/--dsh-(?:type-filter|menu)-(?!anchor|enter|dismiss|replace)[\w-]+/g,name=>{
    if(!seen.has(name)) seen.set(name,'--dsh-id-'+seen.size);
    return seen.get(name);
  })));
}
/** Dispatch React's onBlur equivalent (focusout) with a related target picked from the document. */
export const focusOut=(selector,related)=>async({query,dispatch})=>{
  dispatch(()=>query(selector).dispatchEvent(new FocusEvent('focusout',{bubbles:true,relatedTarget:related?.(query)??null})));
};
export const settle=async({dispatch,framework,React})=>{
  if(framework==='react') await React.act(async()=>{await new Promise(r=>setTimeout(r));});
  else {await new Promise(r=>setTimeout(r));dispatch(()=>{});}
};
/** Fake plugin context recording the session-inspector registrations (effect labels, tab, slot options). */
export function fakePluginContext() {
  const calls=[];let slot;
  const ctx={
    effect:(fn,label)=>{calls.push(['effect',label]);fn();},
    locale:{register:(ns,dicts)=>{calls.push(['locale.register',ns,Object.keys(dicts).sort()]);return()=>{};},bind:()=>key=>key},
    sidebarRightTabs:{register:(tab)=>{calls.push(['sidebarRightTabs.register',{...tab,title:tab.title(),
      guide:tab.guide.map(g=>({...g,title:g.title(),description:g.description()}))}]);return()=>{};}},
    slots:{inject:(name,fn)=>{calls.push(['slots.inject',name]);fn();},
      register:(options,component)=>{calls.push(['slots.register',{...options,inject:typeof options.inject}]);slot={options,component};return()=>{};}},
  };
  return {ctx,calls,get slot(){return slot;}};
}
