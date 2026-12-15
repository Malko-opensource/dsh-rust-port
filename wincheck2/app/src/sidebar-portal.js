import {getContext,setContext} from 'svelte';

const sidebarPointerOwner=Symbol('sidebar portal events');

// Moving a DOM subtree to the document body drops its sidebar ancestors.
// Only descendants of this sidebar forward the original column event facts.
export function provideSidebarPortal(column,trackPointer,rememberFocus,leave) {
  setContext(sidebarPointerOwner,{
    move(event) {
      const currentTarget=column.current;
      if(currentTarget)trackPointer({currentTarget,clientX:event.clientX,clientY:event.clientY});
    },
    focus(event){rememberFocus(event.target);},
    out(event){if(event.relatedTarget===null)leave();},
  });
}

export function sidebarPortalListeners() {
  const owner=getContext(sidebarPointerOwner);
  return node=>{
    if(!owner)return;
    node.addEventListener('pointerover',owner.move);
    node.addEventListener('pointermove',owner.move);
    node.addEventListener('pointerout',owner.out);
    node.addEventListener('focusin',owner.focus,true);
    return ()=>{
      node.removeEventListener('pointerover',owner.move);
      node.removeEventListener('pointermove',owner.move);
      node.removeEventListener('pointerout',owner.out);
      node.removeEventListener('focusin',owner.focus,true);
    };
  };
}
