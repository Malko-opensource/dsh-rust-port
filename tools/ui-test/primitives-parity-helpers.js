// Shared helpers for the primitives parity case files.
export const ORIGINAL_CLIENT='/Volumes/Backup/dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/';
/** Element descriptor: a React element for the original, a raw snippet (single root) for the port. */
export function el(tag,attributes={},...children) { return {el:tag,attributes,children}; }
export const click=selector=>async({query,dispatch})=>{dispatch(()=>query(selector).click());};
export const key=(selector,keyName,init={})=>async({query,dispatch})=>{
  dispatch(()=>query(selector).dispatchEvent(new KeyboardEvent('keydown',{key:keyName,bubbles:true,cancelable:true,...init})));
};
export const port=name=>()=>import(`../../app/src/primitives/${name}.svelte`);
/**
 * Pointer enter/leave as a browser sends them: pointerover/pointerout (React synthesizes enter/leave from these)
 * and the non-bubbling pointerenter/pointerleave (Svelte listens to these). pointerType 'pen' skips the
 * any-hover media query, which jsdom lacks.
 */
export const pointer=(selector,kind)=>async({query,dispatch})=>{
  const target=query(selector);
  const make=(type,bubbles)=>{const event=new MouseEvent(type,{bubbles,cancelable:true,relatedTarget:null});Object.defineProperty(event,'pointerType',{value:'pen'});return event;};
  const path=[];
  for(let node=target;node!==null && node!==node.ownerDocument.body;node=node.parentElement) path.push(node);
  dispatch(()=>{
    if(kind==='enter'){target.dispatchEvent(make('pointerover',true));for(const node of path.reverse()) node.dispatchEvent(make('pointerenter',false));}
    else{target.dispatchEvent(make('pointerout',true));for(const node of path) node.dispatchEvent(make('pointerleave',false));}
  });
};
/** Let timers run; React flushes inside act. */
export const wait=ms=>async({framework,dispatch})=>{
  const sleep=()=>new Promise(resolve=>setTimeout(resolve,ms));
  if(framework==='react'){const {act}=globalThis.__parityReact;await act(sleep);} else {await sleep();dispatch(()=>{});}
};
