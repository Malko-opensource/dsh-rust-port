// Parity of primitives inside stateful owners: the same owner logic written once with React state around the pinned
// originals and once with Svelte state around the ports (primitives-stateful-probe.svelte). Each scenario records
// focus (which element, and which carry data-dsh-automatic-focus), callback logs and the DOM after each step.
// Run: npx vitest run --config tools/ui-test/primitives-parity.config.mjs tools/ui-test/primitives-stateful-parity.test.js
import {ORIGINAL_ROOT} from '../sibling-repos.mjs';
import {afterEach,beforeAll,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from './mount.svelte.js';
import Probe from './primitives-stateful-probe.svelte';
import {cross} from './primitives-parity-helpers.js';
import {ownerBubble} from '../../app/src/primitives/popup-dom.svelte.js';

const PACKAGE=ORIGINAL_ROOT+'/packages/client/ui-primitives/';
const base='../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/';
const originals=import.meta.glob('../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/{Menu,Modal,RiskConfirmation,Input,ImageLightbox,Checkbox,HoverCard,AnimatedRows}.tsx');
let React,act,createRoot,createPortal,O={};
beforeAll(async()=>{
  React=(await import(/* @vite-ignore */PACKAGE+'node_modules/react/index.js')).default;
  act=React.act;
  ({createRoot}=await import(/* @vite-ignore */PACKAGE+'node_modules/react-dom/client.js'));
  ({createPortal}=await import(/* @vite-ignore */PACKAGE+'node_modules/react-dom/index.js'));
  globalThis.IS_REACT_ACT_ENVIRONMENT=true;
  globalThis.ResizeObserver??=class {observe(){} unobserve(){} disconnect(){}};
  for(const name of ['Menu','Modal','RiskConfirmation','Input','ImageLightbox','Checkbox','HoverCard','AnimatedRows']) Object.assign(O,await originals[base+name+'.tsx']());
},60000);
afterEach(()=>{document.body.replaceChildren();});

function ReactOwner({scenario,log}) {
  const h=React.createElement, {useState}=React;
  const [menu,setMenu]=useState(false), [dialog,setDialog]=useState(false), [risk,setRisk]=useState(false), [text,setText]=useState('a');
  const capture=name=>event=>{log(name+':'+event.key);};
  const stop=name=>event=>{log(name+':'+event.key);event.stopPropagation();};
  const prevent=event=>{log('click:'+event.target.checked);event.preventDefault();};
  const change=event=>{log(event.type+':'+event.target.checked);};
  const stopAndPrevent=event=>{log('click:'+event.target.checked);event.stopPropagation();event.preventDefault();};
  const stopOnly=event=>{log('click:'+event.target.checked);event.stopPropagation();};
  const writeBack=event=>{log('click:'+event.target.checked);event.target.checked=false;};
  // Known-difference probes (Codex round 5): an ancestor click handler that reads cancelBubble, and one behind an
  // intermediate listener, both writing the control.
  const readsCancelBubble=event=>{log('before:'+event.target.checked);void event.cancelBubble;event.target.checked=false;log('after:'+event.target.checked);};
  const outerWrites=event=>{log('outer:'+event.target.checked);event.target.checked=false;};
  const nativeNoop=node=>{node?.addEventListener('click',()=>{});};
  const declineB=event=>{log(event.type+':'+event.target.value+':'+event.target.checked);if(event.target.value!=='b') setChoice(event.target.value);};
  const [defaultOn,setDefaultOn]=useState(false), [choice,setChoice]=useState('a'), [rows,setRows]=useState(['a','b']);
  switch(scenario) {
    case 'menu-modal': return h(React.Fragment,null,
      h(O.Menu,{open:menu,items:[{id:'delete',label:'Delete'}],onSelect:()=>{setMenu(false);setDialog(true);},onClose:()=>setMenu(false),
        anchor:h('button',{type:'button',onClick:()=>setMenu(true)},'Actions')}),
      h(O.Modal,{open:dialog,title:'Delete?',closeLabel:'Close',onClose:()=>setDialog(false),footer:h('button',{type:'button'},'Cancel')}));
    case 'modal-risk': return h(React.Fragment,null,
      h(O.Modal,{open:true,title:'Tree',closeLabel:'Close',onClose:()=>{}},h('button',{type:'button',onClick:()=>setRisk(true)},'Delete tree')),
      h(O.RiskConfirmation,{open:risk,title:'Delete?',description:'Gone for good',acknowledgeLabel:'I understand',cancelLabel:'Cancel',closeLabel:'Close',
        confirmLabel:'Delete',acknowledged:false,onAcknowledgedChange:()=>{},onCancel:()=>setRisk(false),onConfirm:()=>{}}));
    case 'nested-capture': return h(O.Modal,{open:true,title:'Outer',closeLabel:'Close',onClose:()=>log('outer close'),onKeyDownCapture:capture('outer')},
      h(O.Modal,{open:true,title:'Inner',closeLabel:'Close',onClose:()=>log('inner close'),onKeyDownCapture:capture('inner')},
        h(O.Menu,{open:true,portal:true,items:[{id:'a',label:'Alpha'}],onSelect:()=>{},onClose:()=>log('menu close'),anchor:h('button',{type:'button'},'More')})));
    // The outer dialog stops the key in its capture handler: neither the inner dialog nor the menu sees it.
    case 'nested-capture-stop': return h(O.Modal,{open:true,title:'Outer',closeLabel:'Close',onClose:()=>log('outer close'),onKeyDownCapture:stop('outer')},
      h(O.Modal,{open:true,title:'Inner',closeLabel:'Close',onClose:()=>log('inner close'),onKeyDownCapture:capture('inner')},
        h(O.Menu,{open:true,portal:true,items:[{id:'a',label:'Alpha'}],onSelect:()=>log('select'),onClose:()=>log('menu close'),anchor:h('button',{type:'button'},'More')})));
    case 'modal-autofocus': return h(React.Fragment,null,h('button',{type:'button',onClick:()=>setDialog(true)},'Rename'),
      h(O.Modal,{open:dialog,title:'Rename',closeLabel:'Close',onClose:()=>setDialog(false)},h('input',{'aria-label':'New name','data-modal-autofocus':''})));
    case 'lightbox': return h(React.Fragment,null,h('button',{type:'button',onClick:()=>setDialog(true)},'View'),
      dialog && h(O.ImageLightbox,{src:'data:image/png;base64,AA==',alt:'pic',labels:{dialog:'Image',close:'Close'},onClose:()=>setDialog(false)}));
    case 'input-text': return h(O.Input,{'aria-label':'name',value:text,onChange:event=>{log(event.type+':'+event.target.value);const next=event.target.value;if(next!=='skip') setText(next.toUpperCase());}});
    case 'input-number': return h(O.Input,{'aria-label':'count',type:'number',value:1,onChange:event=>{log(event.type+':'+event.target.value);}});
    case 'input-checkbox': return h(O.Input,{'aria-label':'flag',type:'checkbox',checked:false,onChange:event=>{log(event.type+':'+event.target.checked);}});
    // An onChange that throws: React reports it and still restores the controlled state (restoreStateIfNeeded).
    case 'input-checkbox-throws': return h(O.Input,{'aria-label':'flag',type:'checkbox',checked:false,onChange:event=>{log(event.type+':'+event.target.checked);throw new Error('change failed');}});
    case 'input-text-throws': return h(O.Input,{'aria-label':'name',value:'a',onChange:event=>{log(event.type+':'+event.target.value);throw new Error('change failed');}});
    case 'input-checkbox-reset': return h('form',null,h(O.Input,{'aria-label':'flag',type:'checkbox',checked:true,onChange:change}));
    case 'input-checkbox-prevented': return h(O.Input,{'aria-label':'flag',type:'checkbox',checked:false,onClick:prevent,onChange:change});
    case 'checkbox-reset': return h('form',null,h(O.Checkbox,{label:'Use',checked:true,onChange:next=>log('change:'+next)}));
    case 'checkbox-prevented': return h('div',{onClick:prevent},h(O.Checkbox,{label:'Use',checked:false,onChange:next=>log('change:'+next)}));
    case 'input-checkbox-stopped': return h(O.Input,{'aria-label':'flag',type:'checkbox',checked:false,onClick:stopAndPrevent,onChange:change});
    case 'input-checkbox-stop-only': return h(O.Input,{'aria-label':'flag',type:'checkbox',checked:false,onClick:stopOnly,onChange:change});
    case 'checkbox-stopped': return h('div',{onClick:stopAndPrevent},h(O.Checkbox,{label:'Use',checked:false,onChange:next=>log('change:'+next)}));
    case 'input-checkbox-writes': return h(O.Input,{'aria-label':'flag',type:'checkbox',checked:false,onClick:writeBack,onChange:change});
    case 'input-checkbox-default': return h('form',null,h('button',{type:'button',onClick:()=>setDefaultOn(true)},'Default on'),
      h(O.Input,{'aria-label':'flag',type:'checkbox',defaultChecked:defaultOn,onChange:change}));
    case 'radio-declined': return h('form',null,...['a','b'].map(id=>h(O.Input,{key:id,'aria-label':id,type:'radio',name:'pick',value:id,checked:choice===id,
      onChange:event=>{log(event.type+':'+event.target.value+':'+event.target.checked);if(event.target.value!=='b') setChoice(event.target.value);}})));
    case 'radio-renamed': return h('form',null,...['a','b'].map(id=>h(O.Input,{key:id,'aria-label':id,type:'radio',name:'pick',value:id,checked:choice===id,
      onChange:event=>{event.target.name='other';declineB(event);}})));
    case 'radio-empty-name': return h('form',null,...['a','b'].map(id=>h(O.Input,{key:id,'aria-label':id,type:'radio',name:'',value:id,checked:choice===id,onChange:declineB})));
    case 'checkbox-reads-cancel-bubble': return h('div',{onClick:readsCancelBubble},h(O.Checkbox,{label:'Use',checked:false,onChange:next=>log('change:'+next)}));
    case 'checkbox-intermediate-listener': return h('div',{onClick:outerWrites},h('div',{ref:nativeNoop},h(O.Checkbox,{label:'Use',checked:false,onChange:next=>log('change:'+next)})));
    // React delivers a click inside the portaled dialog to its owners outside it (the dock pane's click-to-focus).
    case 'modal-click-owner': return h('section',{onClick:event=>log('pane:'+event.target.textContent)},
      h(O.Modal,{open:true,title:'Rename',closeLabel:'Close',onClose:()=>log('close')},
        h('button',{type:'button',onClick:()=>log('inside')},'Inside'),
        h('button',{type:'button',onClick:event=>{log('stop');event.stopPropagation();}},'Stop'),
        h(O.Checkbox,{label:'Use',checked:false,onChange:next=>log('change:'+next)})));
    // An owner whose click handler throws: React reports the error and still runs the owners above it.
    case 'modal-click-owner-throws': return h('section',{onClick:()=>log('outer')},h('article',{onClick:()=>{log('throw');throw new Error('owner failed');}},
      h(O.Modal,{open:true,title:'Rename',closeLabel:'Close',onClose:()=>log('close')},h('button',{type:'button',onClick:()=>log('inside')},'Inside'))));
    // A hover card's portaled card: React delivers its unstopped clicks to the anchor's owners. The port's markdown
    // FileLinkPreview (render.tsx:662 renders this as <HoverCard inline>) is compared without its portal markup.
    case 'hovercard-click-owner': case 'file-link-preview-click-owner': return h('section',{onClick:event=>log('owner:'+event.target.textContent)},
      h(O.HoverCard,{inline:true,openDelayMs:0,anchor:h('a',{href:'#f'},'file.ts'),
        content:h('span',null,h('span',null,'preview text'),h('button',{type:'button',onClick:event=>{log('stop');event.stopPropagation();}},'Stop'))}));
    // React's other bubbling mouse events reach the owners too; a secondary-button click runs no onClick.
    case 'hovercard-mouse-owner': case 'file-link-preview-mouse-owner': {
      const owner=event=>log('owner:'+event.type+':'+(event.key ?? event.button));
      return h('section',{onClick:owner,onMouseDown:owner,onMouseUp:owner,onDoubleClick:owner,onContextMenu:owner,onMouseMove:owner,
        onMouseOver:owner,onMouseOut:owner,onKeyDown:owner,onKeyUp:owner},
        h(O.HoverCard,{inline:true,openDelayMs:0,anchor:h('a',{href:'#f'},'file.ts'),content:h('span',null,h('span',null,'preview text'))}));
    }
    // The dialog's mouse and key events reach the owners; a secondary-button click runs neither the dialog's own
    // onClick (close button, mask) nor the owners'.
    case 'modal-mouse-owner': {
      const owner=event=>log('owner:'+event.type+':'+(event.key ?? event.button));
      return h('section',{onClick:owner,onMouseDown:owner,onMouseUp:owner,onDoubleClick:owner,onContextMenu:owner,onMouseMove:owner,
        onMouseOver:owner,onMouseOut:owner,onKeyDown:owner,onKeyUp:owner},
        h(O.Modal,{open:true,title:'Rename',closeLabel:'Close',onClose:()=>log('close')},h('button',{type:'button',onClick:event=>log('inside:'+event.button)},'Inside'),
          h(O.Checkbox,{label:'Use',checked:false,onChange:next=>log('change:'+next)})));
    }
    // An onClickCapture inside a dialog: React skips it for a secondary-button click (known difference below).
    case 'modal-secondary-click-capture': case 'modal-secondary-click-translated': return h(O.Modal,{open:true,title:'Rename',closeLabel:'Close',onClose:()=>log('close')},
      h('div',{onClickCapture:()=>log('capture')},h('button',{type:'button',onClick:()=>log('target')},'Target')));
    // The list arms on a key in a row's portaled card; a dialog's onKeyDownCapture that stops the key keeps it unarmed.
    case 'animated-rows-portal-key': case 'animated-rows-modal-stop': {
      const list=h(React.Fragment,null,h('button',{type:'button',onClick:()=>setRows(['b'])},'Remove'),
        h(O.AnimatedRows,{className:'rows',role:'list',label:'Rows',rowKeys:rows,ready:true,resetKey:'x'},
          rows.map(row=>h('div',{key:row,'data-row-key':row},row==='a'
            ?h(O.HoverCard,{inline:true,openDelayMs:0,anchor:h('a',{href:'#row'},'row a'),content:h('span',null,'row card')}):'row b'))));
      return scenario==='animated-rows-portal-key'?list
        :h(O.Modal,{open:true,title:'Rows',closeLabel:'Close',onClose:()=>log('close'),onKeyDownCapture:event=>{if(event.key==='a') event.stopPropagation();}},list);
    }
    // An inline card's onBlur runs for focus leaving a portal rendered inside it (a nested card) for the page.
    case 'hovercard-inline-nested-blur': case 'hovercard-inline-nested-blur-stopped': {
      const stop=scenario==='hovercard-inline-nested-blur-stopped'?{onBlur:event=>{log('child blur');event.stopPropagation();}}:null;
      return h(React.Fragment,null,h(O.HoverCard,{inline:true,openDelayMs:0,anchor:h('a',{href:'#outer'},'outer'),
        content:h('span',null,h(O.HoverCard,{openDelayMs:0,anchor:h('a',{href:'#inner'},'inner'),content:h('span',stop,h('button',{type:'button'},'Inner'))}))}),
        h('button',{type:'button'},'Outside'));
    }
    // A row list arms its animations on a press anywhere in its React tree, a row's portaled hover card included; a
    // row removed after that leaves an exit clone in the overlay.
    case 'animated-rows-portal-arm': return h(React.Fragment,null,h('button',{type:'button',onClick:()=>setRows(['b'])},'Remove'),
      h(O.AnimatedRows,{className:'rows',role:'list',label:'Rows',rowKeys:rows,ready:true,resetKey:'x'},
        rows.map(row=>h('div',{key:row,'data-row-key':row},row==='a'
          ?h(O.HoverCard,{inline:true,openDelayMs:0,anchor:h('a',{href:'#row'},'row a'),content:h('span',null,'row card')}):'row b'))));
    // Crossing from the inner anchor into the inner card stays inside the outer card (its React tree holds both).
    case 'hovercard-nested-crossing':
    // The outer card's onPointerDownCapture runs for a press in a portal rendered inside it (here a nested card), and
    // the press is outside the outer card's own portal, so the outer card closes.
    case 'hovercard-nested-capture': return h(O.HoverCard,{openDelayMs:0,anchor:h('a',{href:'#outer'},'outer'),
      content:h('span',null,h(O.HoverCard,{openDelayMs:0,anchor:h('a',{href:'#inner'},'inner'),content:h('span',null,'inner text')}))});
    // The original document portal: a display:contents wrapper portaled to <body> (useDocumentPortal owners).
    case 'portal': return h(React.Fragment,null,h('span',null,'before'),
      createPortal(h('div',{'data-document-portal':'',style:{display:'contents'}},h('p',null,'ported')),document.body),h('span',null,'after'));
  }
}

const moduleClass=/_([A-Za-z][\w-]*)_[0-9a-f]{6}/g;
const describe=node=>node===null||node===document.body?String(node?.tagName ?? null):`${node.tagName.toLowerCase()}:${node.getAttribute('aria-label') ?? node.textContent.trim().slice(0,20)}`;
// Structural form of a node: tag, sorted attributes (CSS-module hashes and generated ids removed), non-empty children.
function html(node) {
  if(node.nodeType===3) return node.data;
  const attributes=[...node.attributes].map(({name,value})=>[name,value.replace(moduleClass,'$1').replace(/--dsh-menu-c?\w+/g,'--dsh-menu-ID').replace(/_r_\w+_|\bc\d+(?:x\d+)?\b|«r\w+»/g,'ID')])
    .filter(([name,value])=>!(name==='style' && value===''))
    .sort(([a],[b])=>a<b?-1:1).map(([name,value])=>`${name}="${value}"`).join(' ');
  const children=[...node.childNodes].filter(child=>child.nodeType===1 || (child.nodeType===3 && child.data!=='')).map(html).join('');
  return `<${node.localName}${attributes?' '+attributes:''}>${children}</${node.localName}>`;
}
function state(target,log) {
  // Visible text directly under the source container or <body> (Svelte's empty anchor text nodes are not visible).
  const textNodes=node=>[...node.childNodes].filter(child=>child.nodeType===3 && child.data!=='').map(child=>JSON.stringify(child.data));
  return {
    active:describe(document.activeElement),
    automatic:[...document.querySelectorAll('[data-dsh-automatic-focus]')].map(describe),
    log:[...log],
    controls:[...document.querySelectorAll('input')].map(input=>({value:input.value,checked:input.checked,defaultChecked:input.defaultChecked,attribute:input.getAttribute('value')})),
    sourceText:textNodes(target),
    bodyText:textNodes(document.body),
    portals:[...document.body.children].filter(node=>node!==target && node.tagName!=='TEMPLATE').map(html).sort(),
  };
}
const edit=(selector,text)=>({query,dispatch})=>{
  const input=query(selector);
  dispatch(()=>{Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,text);input.dispatchEvent(new Event('input',{bubbles:true}));});
};
// A change event as testing-library's fireEvent.change (or some autofill) sends it: the value is set past React's value
// tracker (the prototype setter), or with script=true through the element's own value property, which the tracker sees.
// With no text, a bare change event, as a browser sends on blur after an edit.
const change=(selector,text,script=false)=>({query,dispatch})=>{
  const input=query(selector);
  dispatch(()=>{
    if(script) input.value=text;
    else if(text!==undefined) Object.getOwnPropertyDescriptor(HTMLInputElement.prototype,'value').set.call(input,text);
    input.dispatchEvent(new Event('change',{bubbles:true}));
  });
};
const click=selector=>({query,dispatch})=>{const node=query(selector);dispatch(()=>{node.focus();node.click();});};
const key=(selector,name)=>({query,dispatch})=>{dispatch(()=>query(selector).dispatchEvent(new KeyboardEvent('keydown',{key:name,bubbles:true,cancelable:true})));};
const button=text=>`//${text}`;
// Pointer entry as a browser sends it (pen skips the any-hover media query jsdom lacks); a pause lets timers run.
const hover=selector=>({query,dispatch})=>{
  const target=query(selector);
  const make=(type,bubbles)=>{const event=new MouseEvent(type,{bubbles,cancelable:true,relatedTarget:null});Object.defineProperty(event,'pointerType',{value:'pen'});return event;};
  const path=[];
  for(let node=target;node!==null && node!==document.body;node=node.parentElement) path.push(node);
  dispatch(()=>{target.dispatchEvent(make('pointerover',true));for(const node of path.reverse()) node.dispatchEvent(make('pointerenter',false));});
};
const pause=ms=>async({framework,dispatch})=>{
  const sleep=()=>new Promise(resolve=>setTimeout(resolve,ms));
  if(framework==='react') await act(sleep); else {await sleep();dispatch(()=>{});}
};
// One recorded step: whether a 0 ms open timer has fired right after the pointer entry differs from run to run.
const hoverAndDwell=selector=>async context=>{hover(selector)(context);await pause(20)(context);};
const clickText=text=>({dispatch})=>{
  const node=[...document.querySelectorAll('span')].find(span=>span.textContent===text);
  dispatch(()=>node.click());
};
// The innermost span with exactly this text (a portal wrapper around it has the same text).
const textNode=text=>{const spans=[...document.querySelectorAll('span')].filter(span=>span.textContent===text);return spans.find(span=>!spans.some(other=>other!==span && span.contains(other)));};
const mouseText=(text,type,button=0)=>({dispatch})=>{
  const node=textNode(text);
  dispatch(()=>node.dispatchEvent(new MouseEvent(type,{bubbles:true,cancelable:true,button})));
};
const pointerText=(text,type)=>({dispatch,log})=>{
  const node=textNode(text), event=new MouseEvent(type,{bubbles:true,cancelable:true});
  if(node===undefined) {log.push('missing:'+text);return;}
  Object.defineProperty(event,'pointerType',{value:'mouse'});
  dispatch(()=>node.dispatchEvent(event));
};
const target=(spec,query)=>typeof spec==='function'?spec():query(spec);
const mouseOn=(spec,type,button=0)=>({query,dispatch})=>{const node=target(spec,query);dispatch(()=>node.dispatchEvent(new MouseEvent(type,{bubbles:true,cancelable:true,button})));};
const keyOn=(spec,type)=>({query,dispatch})=>{const node=target(spec,query);dispatch(()=>node.dispatchEvent(new KeyboardEvent(type,{key:'a',bubbles:true,cancelable:true})));};
const keyText=(text,type)=>keyOn(()=>textNode(text),type);
const focusOn=spec=>({query,dispatch})=>{const node=target(spec,query);dispatch(()=>node.focus());};
// Focus moved by the browser (Tab) with no script on the stack: a microtask checkpoint follows each listener, so
// microtasks queued in the portal's listeners run before the event reaches the document. Simulated by holding
// queueMicrotask callbacks and running them from a <body> listener, between the body portal and the document.
const focusAcrossCheckpoint=spec=>({query,dispatch})=>{
  const node=target(spec,query), saved=globalThis.queueMicrotask, held=[];
  const checkpoint=()=>{while(held.length!==0) held.shift()();};
  globalThis.queueMicrotask=callback=>{held.push(callback);};
  for(const type of ['focusout','focusin']) document.body.addEventListener(type,checkpoint);
  try {dispatch(()=>node.focus());}
  finally {
    globalThis.queueMicrotask=saved;
    for(const type of ['focusout','focusin']) document.body.removeEventListener(type,checkpoint);
    checkpoint();
  }
};
// A secondary-button click on a control, logging its checked state after the dispatch.
const clickReturning2=selector=>({query,dispatch,log})=>{const node=query(selector);dispatch(()=>{node.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,button:2}));log.push('returned:'+node.checked);});};
// Rows have layout and animate here (jsdom has neither): the removal snapshots row rects only if the list is armed.
const removeRowAnimated=({query,dispatch,log})=>{
  const proto=Element.prototype, saved={rect:proto.getBoundingClientRect,animate:proto.animate,media:window.matchMedia};
  proto.getBoundingClientRect=function(){return {left:0,top:0,right:100,bottom:20,width:100,height:20,x:0,y:0};};
  proto.animate=function(){return {cancel(){},onfinish:null};};
  window.matchMedia=media=>({media,matches:false,addEventListener(){},removeEventListener(){}});
  try {
    dispatch(()=>query(button('Remove')).click());
    log.push('exits:'+query('[role="list"]').nextElementSibling.childElementCount);
  } finally {
    proto.getBoundingClientRect=saved.rect;
    if(saved.animate) proto.animate=saved.animate; else delete proto.animate;
    if(saved.media) window.matchMedia=saved.media; else delete window.matchMedia;
  }
};
const reset=({query,dispatch})=>{dispatch(()=>query('form').reset());};
const clickReturning=selector=>({query,dispatch,log})=>{const node=query(selector);dispatch(()=>{node.click();log.push('returned:'+node.checked);});};

// A scenario name ending in @body mounts the owner directly on <body> instead of a container inside it. Errors a
// handler reports (React's reportError, the port's forwarding) are logged instead of failing the run.
async function run(framework,scenarioName,steps) {
  const [scenario,mount]=scenarioName.split('@');
  const target=mount==='body'?document.body:document.createElement('div');
  if(target!==document.body) document.body.append(target);
  const log=[];
  const props={scenario,log:entry=>log.push(entry)};
  const onError=event=>{event.preventDefault();log.push('error:'+(event.error?.message ?? event.message));};
  window.addEventListener('error',onError);
  let destroy;
  if(framework==='react') {
    const root=createRoot(target);
    act(()=>root.render(React.createElement(ReactOwner,props)));
    destroy=()=>act(()=>root.unmount());
  } else {
    const app=mountComponent(Probe,target,props);
    destroy=()=>app.destroy();
  }
  const settle=async()=>{if(framework==='react') await act(async()=>{await Promise.resolve();}); else {await Promise.resolve();flushSync();await Promise.resolve();flushSync();}};
  const dispatch=fn=>framework==='react'?act(fn):flushSync(fn);
  const query=selector=>selector.startsWith('//')
    ?[...document.querySelectorAll('button,[role="menuitem"]')].find(node=>node.textContent.trim()===selector.slice(2))
    :document.body.querySelector(selector);
  const records=[];
  try {
    await settle();
    records.push({step:'render',...state(target,log)});
    for(const [label,step] of steps) {
      await step({query,dispatch,log,framework});
      await settle();
      records.push({step:label,...state(target,log)});
    }
  } finally {
    window.removeEventListener('error',onError);
    if(framework==='react') destroy(); else await destroy();
    document.body.replaceChildren();
  }
  return records;
}

const scenarios={
  // A menu item that opens a dialog: focus moves into the dialog and the trigger keeps no automatic-focus marker.
  'menu-modal':[['open menu',click(button('Actions'))],['select delete',click('[role="menuitem"]')]],
  // A dialog whose field is marked data-modal-autofocus: the field keeps focus after the dialog moves to <body>.
  'modal-autofocus':[['open',click(button('Rename'))],['escape',key('input','Escape')]],
  // The lightbox focuses its close button once it is in <body>, and Escape returns focus to the opener.
  'lightbox':[['open',click(button('View'))],['escape',key('[aria-label="Close"]','Escape')]],
  // A confirmation over an open dialog (the timeline tree-delete path): focus moves to the confirmation.
  'modal-risk':[['open confirmation',click(button('Delete tree'))],['cancel',click(button('Cancel'))]],
  // Keys pressed in a menu portaled from a dialog nested in a dialog reach the capture handlers outer first.
  'nested-capture':[['key in menu',key('[role="menuitem"]','ArrowDown')],['key in inner dialog',key('[aria-label="Inner"] button','ArrowDown')]],
  // An outer capture handler's stopPropagation() keeps the key from the inner dialog's handler and from the menu.
  'nested-capture-stop':[['key in menu',key('[role="menuitem"]','ArrowDown')],['key in inner dialog',key('[aria-label="Inner"] button','ArrowDown')],
    ['escape in menu',key('[role="menuitem"]','Escape')]],
  // onChange per edit with React's change event type; the owner transforms the value, then declines an edit.
  // A change event reports a value the tracker has not seen (once), not the one an edit already reported, nor one a
  // script wrote through the element.
  'input-text':[['type b',edit('input','ab')],['type skip',edit('input','skip')],['change cd',change('input','cd')],
    ['change CD again',change('input','CD')],['type ef',edit('input','ef')],['blur change',change('input')],
    ['script gh then change',change('input','gh',true)],['change ij',change('input','ij')]],
  // A number input keeps "1.0" while it equals the controlled 1 (React compares loosely), and restores "2".
  'input-number':[['type 1.0',edit('input','1.0')],['type 2',edit('input','2')]],
  // A controlled checkbox the owner does not update goes back to unchecked.
  'input-checkbox':[['click',click('input')]],
  // A form reset returns a controlled checkbox to its first checked state (React sets defaultChecked from it).
  'input-checkbox-throws':[['click',click('input')]],
  'input-text-throws':[['type ab',edit('input','ab')],['change cd',change('input','cd')]],
  'input-checkbox-reset':[['reset',reset]],
  'checkbox-reset':[['reset',reset]],
  // A click whose default an onClick handler prevents still reports the toggled state (click handlers first).
  'input-checkbox-prevented':[['click',click('input')]],
  'checkbox-prevented':[['click',click('input')]],
  // A click handler that stops (and prevents) the click: onChange still reports the toggled state, before click()
  // returns ('returned' is logged right after it).
  'input-checkbox-stopped':[['click',clickReturning('input')]],
  'input-checkbox-stop-only':[['click',clickReturning('input')]],
  'checkbox-stopped':[['click',clickReturning('input')]],
  // The toggle is detected before onClick runs: a handler that writes checked=false still gets onChange (with false).
  'input-checkbox-writes':[['click',clickReturning('input')]],
  // A new uncontrolled defaultChecked changes only the reset default; the next click still reports.
  'input-checkbox-default':[['default on',click(button('Default on'))],['click',clickReturning('input')],['reset',reset]],
  // A controlled radio group whose owner declines b: React restores b and its checked peer a.
  'radio-declined':[['click b',clickReturning('[aria-label="b"]')]],
  // Clicks in the dialog reach the owner after the dialog's own handlers; a stopped click does not; a checkbox reports
  // after the owner.
  'modal-click-owner':[['click inside',click(button('Inside'))],['click stop',click(button('Stop'))],['click checkbox',clickReturning('input')]],
  // The same owner with the app mounted directly on <body>, where the dialog root sits right under the delegation root.
  'modal-click-owner@body':[['click inside',click(button('Inside'))],['click stop',click(button('Stop'))],['click checkbox',clickReturning('input')]],
  'modal-click-owner-throws':[['click inside',click(button('Inside'))]],
  'hovercard-click-owner':[['hover and dwell',hoverAndDwell('a')],['click card text',clickText('preview text')],['click stop',click(button('Stop'))]],
  'file-link-preview-click-owner':[['hover and dwell',hoverAndDwell('a')],['click card text',clickText('preview text')],['click stop',click(button('Stop'))]],
  'file-link-preview-mouse-owner':[['hover and dwell',hoverAndDwell('a')],['press',mouseText('preview text','mousedown')],['release',mouseText('preview text','mouseup')],
    ['click',mouseText('preview text','click')],['double',mouseText('preview text','dblclick')],['context',mouseText('preview text','contextmenu',2)],
    ['secondary click',mouseText('preview text','click',2)],['move',mouseText('preview text','mousemove')],
    ['over',mouseText('preview text','mouseover')],['out',mouseText('preview text','mouseout')],
    ['key down',keyText('preview text','keydown')],['key up',keyText('preview text','keyup')]],
  'hovercard-mouse-owner':[['hover and dwell',hoverAndDwell('a')],['press',mouseText('preview text','mousedown')],['release',mouseText('preview text','mouseup')],
    ['click',mouseText('preview text','click')],['double',mouseText('preview text','dblclick')],['context',mouseText('preview text','contextmenu',2)],
    ['secondary click',mouseText('preview text','click',2)],['move',mouseText('preview text','mousemove')],
    ['over',mouseText('preview text','mouseover')],['out',mouseText('preview text','mouseout')],
    ['key down',keyText('preview text','keydown')],['key up',keyText('preview text','keyup')]],
  'modal-mouse-owner':[['press',mouseOn(button('Inside'),'mousedown')],['release',mouseOn(button('Inside'),'mouseup')],['click',mouseOn(button('Inside'),'click')],
    ['double',mouseOn(button('Inside'),'dblclick')],['context',mouseOn(button('Inside'),'contextmenu',2)],['secondary click',mouseOn(button('Inside'),'click',2)],
    ['move',mouseOn(button('Inside'),'mousemove')],['over',mouseOn(button('Inside'),'mouseover')],['out',mouseOn(button('Inside'),'mouseout')],
    ['key down',keyOn(button('Inside'),'keydown')],['key up',keyOn(button('Inside'),'keyup')],
    ['secondary click on close',mouseOn('[aria-label="Close"]','click',2)],
    ['secondary click on mask',mouseOn(()=>document.querySelector('[role="dialog"]').previousElementSibling,'click',2)],
    ['secondary click on the checkbox',clickReturning2('input[type="checkbox"]')],
    ['primary click on close',mouseOn('[aria-label="Close"]','click')]],
  'modal-secondary-click-translated':[['secondary click',mouseOn(button('Target'),'click',2)],['primary click',mouseOn(button('Target'),'click')]],
  'animated-rows-portal-key':[['hover and dwell',hoverAndDwell('a[href="#row"]')],['key in the card',keyText('row card','keydown')],['remove row a',removeRowAnimated]],
  'animated-rows-modal-stop':[['hover and dwell',hoverAndDwell('a[href="#row"]')],['key in the card',keyText('row card','keydown')],['remove row a',removeRowAnimated]],
  'hovercard-inline-nested-blur':[['hover outer',hoverAndDwell('a[href="#outer"]')],
    ['cross to the inner anchor',async context=>{await cross('a[href="#outer"]','a[href="#inner"]')(context);await pause(20)(context);}],
    ['focus in the inner card',focusOn(button('Inner'))],['focus outside',focusOn(button('Outside'))]],
  // The same with a microtask checkpoint between the inner card's portal and the document (browser-driven focus).
  'hovercard-inline-nested-blur@checkpoint':[['hover outer',hoverAndDwell('a[href="#outer"]')],
    ['cross to the inner anchor',async context=>{await cross('a[href="#outer"]','a[href="#inner"]')(context);await pause(20)(context);}],
    ['focus in the inner card',focusAcrossCheckpoint(button('Inner'))],['focus outside',focusAcrossCheckpoint(button('Outside'))]],
  // A child that stops blur keeps it from the outer card's onBlur, so both cards stay open.
  'hovercard-inline-nested-blur-stopped':[['hover outer',hoverAndDwell('a[href="#outer"]')],
    ['cross to the inner anchor',async context=>{await cross('a[href="#outer"]','a[href="#inner"]')(context);await pause(20)(context);}],
    ['focus in the inner card',focusOn(button('Inner'))],['focus outside',focusOn(button('Outside'))]],
  'animated-rows-portal-arm':[['hover and dwell',hoverAndDwell('a[href="#row"]')],['press in the card',pointerText('row card','pointerdown')],['remove row a',removeRowAnimated]],
  'hovercard-nested-crossing':[['hover outer',hoverAndDwell('a[href="#outer"]')],
    ['cross to the inner anchor',async context=>{await cross('a[href="#outer"]','a[href="#inner"]')(context);await pause(20)(context);}],
    ['cross into the inner card and wait past the grace',async context=>{await cross('a[href="#inner"]',()=>textNode('inner text'))(context);await pause(240)(context);}],
    ['press the inner card',pointerText('inner text','pointerdown')]],
  'hovercard-nested-capture':[['hover outer',hoverAndDwell('a[href="#outer"]')],['hover inner',hoverAndDwell('a[href="#inner"]')],
    ['press inner card',pointerText('inner text','pointerdown')],['settle',pause(250)]],
  // React restores from the props: the prop name (a handler renamed the radio) and an empty name both count.
  'radio-renamed':[['click b',clickReturning('[aria-label="b"]')]],
  'radio-empty-name':[['click b',clickReturning('[aria-label="b"]')]],
  // The document portal leaves no text nodes at its source or in <body>.
  'portal':[],
};
// Accepted differences, pinned so a change in either implementation shows up. No pinned product caller reaches them
// (survey 2026-12-11: no cancelBubble read in packages/**, no svelte/events listener in app/src, and the native click
// listeners in packages/client|experimental sit on document/window or on non-ancestor buttons). Each entry is the
// click step's log in each implementation.
const knownDifferences={
  // The port runs onChange when Svelte reads cancelBubble after a handler, so a consumer's own read inside an ancestor
  // handler runs it mid-handler; React runs it after the handler.
  'checkbox-reads-cancel-bubble':{steps:[['click',clickReturning('input')]],
    react:['before:true','after:false','change:false','returned:false'],svelte:['before:true','change:true','after:false','returned:false']},
  // The port runs onChange at the end of each Svelte delegation walk; a listener from svelte/events (on) between the
  // control and an outer handler ends a walk early. React runs every onClick in the root first.
  'checkbox-intermediate-listener':{steps:[['click',clickReturning('input')]],
    react:['outer:true','change:false','returned:false'],svelte:['change:true','outer:false','returned:false']},
  // A consumer's own Svelte onclickcapture and onclick (not wrapped with primaryClick where a React handler was
  // translated) still run for a secondary-button click; React skips onClickCapture and onClick. Wrapped, they match
  // (scenario modal-secondary-click-translated). No pinned product caller sends such a click.
  'modal-secondary-click-capture':{steps:[['secondary click',mouseOn(button('Target'),'click',2)]],react:[],svelte:['capture','target']},
};
// The secondary-click check sits where React handlers are translated (primaryClick), not on the window: a Svelte root
// that does not go through it keeps Svelte's own click semantics after primitives are loaded.
it('an unrelated Svelte root keeps its secondary clicks',async()=>{
  const records=await run('svelte','plain-svelte-root',[['secondary click',mouseOn(button('Plain'),'click',2)],['primary click',mouseOn(button('Plain'),'click')]]);
  expect(records.at(-1).log).toEqual(['plain:2','plain:0']);
},60000);
for(const [scenario,{steps,react,svelte}] of Object.entries(knownDifferences)) {
  it('known difference: '+scenario,async()=>{
    const last=records=>records.at(-1).log;
    expect(last(await run('react',scenario,steps))).toEqual(react);
    expect(last(await run('svelte',scenario,steps))).toEqual(svelte);
  },60000);
}
// ownerBubble (popup-dom): an owner queued for the document's bubble phase runs once per dispatch, after the portal's
// own listeners, with no microtask between the portal and the document.
function bubbleFixture() {
  const portal=document.createElement('div'), child=document.createElement('button'), calls=[];
  portal.append(child);
  document.body.append(portal);
  portal.addEventListener('focusout',ownerBubble(event=>calls.push(event.label ?? 'owner')));
  return {child,calls};
}
const focusoutEvent=label=>Object.assign(new Event('focusout',{bubbles:true}),label===undefined?{}:{label});
it('ownerBubble runs the owner for each dispatch of a reused event',()=>{
  const {child,calls}=bubbleFixture(), event=focusoutEvent();
  child.dispatchEvent(event);
  child.dispatchEvent(event);
  expect(calls).toEqual(['owner','owner']);
});
it('ownerBubble does not repeat owners of a stopped dispatch when the event is dispatched again',()=>{
  const {child,calls}=bubbleFixture(), event=focusoutEvent();
  const stopOnce=stopped=>{document.body.removeEventListener('focusout',stopOnce);stopped.stopPropagation();};
  document.body.addEventListener('focusout',stopOnce);
  child.dispatchEvent(event);
  expect(calls).toEqual([]);
  child.dispatchEvent(event);
  expect(calls).toEqual(['owner']);
});
it('ownerBubble runs the owner across a microtask checkpoint before the document',()=>{
  const {child,calls}=bubbleFixture(), saved=globalThis.queueMicrotask, held=[];
  const checkpoint=()=>{while(held.length!==0) held.shift()();};
  globalThis.queueMicrotask=callback=>{held.push(callback);};
  document.body.addEventListener('focusout',checkpoint);
  try {child.dispatchEvent(focusoutEvent());}
  finally {globalThis.queueMicrotask=saved;document.body.removeEventListener('focusout',checkpoint);checkpoint();}
  expect(calls).toEqual(['owner']);
});
it('ownerBubble keeps the outer owner during a nested dispatch of the same type, and drops a stopped one',()=>{
  const {child,calls}=bubbleFixture();
  const nest=event=>{if(event.label!=='outer') return;document.body.removeEventListener('focusout',nest);child.dispatchEvent(focusoutEvent('inner'));};
  document.body.addEventListener('focusout',nest);
  child.dispatchEvent(focusoutEvent('outer'));
  expect(calls).toEqual(['inner','outer']);
  const stop=event=>{document.body.removeEventListener('focusout',stop);event.stopPropagation();};
  document.body.addEventListener('focusout',stop);
  child.dispatchEvent(focusoutEvent('stopped'));
  child.dispatchEvent(focusoutEvent('next'));
  expect(calls).toEqual(['inner','outer','next']);
});
// Listeners ownerBubble leaves on a document or window, counted by type while fn runs.
function countingListeners(fn) {
  const proto=EventTarget.prototype, add=proto.addEventListener, remove=proto.removeEventListener, live=new Set();
  proto.addEventListener=function(type,listener,options){if(this===document||this===window||this===document.defaultView) live.add([this,type,listener,!!(options===true||options?.capture)].join('|'));return add.call(this,type,listener,options);};
  proto.removeEventListener=function(type,listener,options){live.delete([this,type,listener,!!(options===true||options?.capture)].join('|'));return remove.call(this,type,listener,options);};
  try {fn();} finally {proto.addEventListener=add;proto.removeEventListener=remove;}
  return live.size;
}
it('ownerBubble releases a stopped dispatch when its owner goes away',()=>{
  const portal=document.createElement('div'), child=document.createElement('button'), calls=[];
  portal.append(child);document.body.append(portal);
  const owner=ownerBubble(()=>calls.push('owner'));
  portal.addEventListener('focusout',owner);
  const left=countingListeners(()=>{
    const stop=event=>{document.body.removeEventListener('focusout',stop);event.stopPropagation();};
    document.body.addEventListener('focusout',stop);
    child.dispatchEvent(focusoutEvent());
    portal.removeEventListener('focusout',owner);portal.remove();
    owner.release?.();
  });
  expect([left,calls]).toEqual([0,[]]);
});
// The portal torn down inside the dispatch, by the body listener that stops it (as a popup closing on outside focus).
it('ownerBubble releases an owner torn down by the listener that stops its dispatch',()=>{
  const portal=document.createElement('div'), child=document.createElement('button'), calls=[];
  portal.append(child);document.body.append(portal);
  const owner=ownerBubble(()=>calls.push('owner'));
  portal.addEventListener('focusout',owner);
  const left=countingListeners(()=>{
    const stop=event=>{
      document.body.removeEventListener('focusout',stop);event.stopPropagation();
      portal.removeEventListener('focusout',owner);portal.remove();owner.release?.();
    };
    document.body.addEventListener('focusout',stop);
    child.dispatchEvent(focusoutEvent());
  });
  expect([left,calls]).toEqual([0,[]]);
});
// Torn down first and stopped after, in the same listener: the runner goes once the dispatch is over.
it('ownerBubble releases an owner torn down before the listener stops its dispatch',async()=>{
  const portal=document.createElement('div'), child=document.createElement('button'), calls=[];
  portal.append(child);document.body.append(portal);
  const owner=ownerBubble(()=>calls.push('owner'));
  portal.addEventListener('focusout',owner);
  const add=EventTarget.prototype.addEventListener, remove=EventTarget.prototype.removeEventListener;
  const live=new Set();
  EventTarget.prototype.addEventListener=function(type,listener,options){if(this===document) live.add(listener);return add.call(this,type,listener,options);};
  EventTarget.prototype.removeEventListener=function(type,listener,options){if(this===document) live.delete(listener);return remove.call(this,type,listener,options);};
  try {
    const stop=event=>{
      document.body.removeEventListener('focusout',stop);
      portal.removeEventListener('focusout',owner);portal.remove();owner.release?.();
      event.stopPropagation();
    };
    document.body.addEventListener('focusout',stop);
    child.dispatchEvent(focusoutEvent());
    await new Promise(resolve=>setTimeout(resolve,0));
  } finally {EventTarget.prototype.addEventListener=add;EventTarget.prototype.removeEventListener=remove;}
  expect([live.size,calls]).toEqual([0,[]]);
});
// Torn down inside a dispatch that goes on to the document: the owner still runs, as React collected it before.
it('ownerBubble still runs an owner torn down during a dispatch that reaches the document',async()=>{
  const portal=document.createElement('div'), child=document.createElement('button'), calls=[];
  portal.append(child);document.body.append(portal);
  const owner=ownerBubble(()=>calls.push('owner'));
  portal.addEventListener('focusout',owner);
  const left=countingListeners(()=>{
    const teardown=()=>{document.body.removeEventListener('focusout',teardown);portal.removeEventListener('focusout',owner);portal.remove();owner.release?.();};
    document.body.addEventListener('focusout',teardown);
    child.dispatchEvent(focusoutEvent());
  });
  await new Promise(resolve=>setTimeout(resolve,0));
  expect([left,calls]).toEqual([0,['owner']]);
});
it('ownerBubble runs the owner of a stopped event dispatched again in another document',()=>{
  const {child,calls}=bubbleFixture(), event=focusoutEvent();
  const stop=stopped=>{document.body.removeEventListener('focusout',stop);stopped.stopPropagation();};
  document.body.addEventListener('focusout',stop);
  child.dispatchEvent(event);
  const other=document.implementation.createHTMLDocument('other'), portal=other.createElement('div'), button=other.createElement('button');
  portal.append(button);other.body.append(portal);
  portal.addEventListener('focusout',ownerBubble(()=>calls.push('other owner')));
  button.dispatchEvent(event);
  expect(calls).toEqual(['other owner']);
});
// FileLinkPreview (markdown) is its own port of the HoverCard card: its portal markup differs (role="presentation",
// a whitespace text node, max-height in place of max-size). Everything else (focus, logs, controls, text) is compared.
const withoutPortalMarkup=new Set(['file-link-preview-click-owner','file-link-preview-mouse-owner']);
const comparable=(scenario,records)=>withoutPortalMarkup.has(scenario)?records.map(({portals,...rest})=>({...rest,portals:portals.length})):records;
for(const [scenario,steps] of Object.entries(scenarios)) {
  it(scenario,async()=>{
    const expected=await run('react',scenario,steps);
    const actual=await run('svelte',scenario,steps);
    if(process.env.PARITY_DEBUG==='full') console.log(scenario,JSON.stringify(expected.map(r=>[r.step,r.log,r.portals.length])));
    else if(process.env.PARITY_DEBUG) console.log(scenario,JSON.stringify(expected.map(r=>[r.step,r.active,r.automatic])));
    expect(comparable(scenario,actual)).toEqual(comparable(scenario,expected));
  },60000);
}
