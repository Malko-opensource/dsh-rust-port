import {untrack} from 'svelte';
import {sidebarPortalListeners} from '../sidebar-portal.js';

export function popupRef(initial) {
  // Svelte clears a binding with undefined, React clears a DOM ref with null.
  let value=initial;
  return {get current(){return value;},set current(next){value=next===undefined && initial===null?null:next;}};
}

export function popupDomRef() {
  let value=$state.raw(null);
  return {get current(){return value;},set current(node){value=node??null;}};
}

export function observeExternalAnchor(deps,apply) {
  $effect(()=>{
    const [open,portal,ref]=deps();
    if(!open||!portal||!ref) return untrack(apply);
    let previous=ref.current;
    let release=untrack(apply);
    const observer=new MutationObserver(()=>{
      if(ref.current===previous)return;
      previous=ref.current;
      release?.();
      release=untrack(apply);
    });
    observer.observe((previous?.ownerDocument??document).documentElement,{subtree:true,childList:true});
    return ()=>{observer.disconnect();release?.();};
  });
}

export function createBodyPortal() {
  const listen=sidebarPortalListeners();
  return node=>{
    node.ownerDocument.body.appendChild(node);
    const stop=listen(node);
    return {destroy(){stop?.();node.remove();}};
  };
}
