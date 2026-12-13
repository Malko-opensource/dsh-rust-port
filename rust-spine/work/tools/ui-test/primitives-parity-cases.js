import {createRawSnippet} from 'svelte';
// Parity cases for tools/ui-test/primitives-parity.test.js. Each case names the original file under
// packages/client/ui-primitives/src/client/ of the runnable original install, the Svelte port, the shared props
// (el() descriptors become a React element or a raw snippet; {react, svelte} pairs are framework specific;
// {reactElement: React => element, svelte} builds a React element) and optional interaction steps.
// The original and ported modal layers, for steps calling closeTopModal on the framework under test.
const modalLayers={react:()=>import.meta.glob('../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/useModalLayer.ts')['../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/useModalLayer.ts'](),
  svelte:()=>import('../../app/src/primitives/modal-layer.ts')};
import {ORIGINAL_CLIENT,el,click,cross,expectPresent,intersect,key,port,pointer,seq,typeText,waitFor,wait} from './primitives-parity-helpers.js';
export {ORIGINAL_CLIENT};
const icon=el('i',{className:'icon'},'*');

import {blockCases} from './primitives-parity-cases-blocks.js';
const focused=({log})=>{log.push('focus:'+(document.activeElement?.textContent || document.activeElement?.tagName));};
const arrowDown=async({dispatch})=>{dispatch(()=>(document.activeElement ?? document.body).dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true,cancelable:true})));};
// A dispatched mouse event on the first element matching a selector or a predicate on buttons; a window listener
// logs whether the click left the document unstopped.
const findNode=spec=>typeof spec==='function'?[...document.querySelectorAll('button')].find(spec):document.querySelector(spec);
const mouseAt=(spec,type,init={})=>async({dispatch,log})=>{
  const node=findNode(spec), seen=event=>log.push('window:'+event.type+':'+event.button);
  if(node==null) {log.push('missing');return;}
  window.addEventListener(type,seen);
  try {dispatch(()=>node.dispatchEvent(new MouseEvent(type,{bubbles:true,cancelable:true,...init})));} finally {window.removeEventListener(type,seen);}
};
const secondaryAt=spec=>mouseAt(spec,'click',{button:2});
const labelled=text=>node=>node.textContent.trim()===text;
const zoomLabels={controls:'Zoom',menu:'Zoom level',out:'Zoom out',into:'Zoom in',value:percent=>percent+'%'};
import {settingsCases} from './primitives-parity-cases-settings.js';


const markdownLabels={code:{copyLabel:'Copy',copiedLabel:'Copied',toolbarLabels:{wrap:'Wrap',noWrap:'No wrap'}},copyTex:'Copy TeX',jsonTruncated:n=>n+' more'};
// One fence renderer for both frameworks: a React render function and the equivalent Svelte snippet.
function fenceRenderer(tag) {
  const attrs=fence=>({'data-renderer':tag,'data-lang':fence.lang,'data-meta':fence.meta ?? '','data-streaming':String(fence.streaming)});
  const escape=value=>String(value).replace(/[&<>"]/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;'})[c]);
  return {
    react:fence=>globalThis.__parityReact.React.createElement('pre',attrs(fence),fence.code),
    svelte:createRawSnippet(getFence=>({render:()=>'<pre'+Object.entries(attrs(getFence())).map(([k,v])=>' '+k+'="'+escape(v)+'"').join('')+'>'+escape(getFence().code)+'</pre>'})),
  };
}
export const parityCases=[
  // TextShimmer
  {name:'TextShimmer idle text',original:'TextShimmer.tsx',port:port('TextShimmer'),props:()=>({children:'Running tests',className:'own'})},
  {name:'TextShimmer active text',original:'TextShimmer.tsx',port:port('TextShimmer'),
    props:()=>({children:'Running tests',active:true,className:'own',contentClassName:'layout'})},
  {name:'TextShimmer active element children',original:'TextShimmer.tsx',port:port('TextShimmer'),
    props:()=>({children:el('b',{},'bold'),active:true})},
  // DisclosureRow
  ...[
    ['collapsed expandable',{open:false,expandable:true}],
    ['open expandable',{open:true,expandable:true}],
    ['not expandable',{open:false,expandable:false}],
    ['row click running',{open:false,expandable:true,expandOnRowClick:true,running:true}],
    ['row click open with accessory',{open:true,expandable:true,expandOnRowClick:true,headerAccessory:el('button',{},'act')}],
    ['no preview chevron keeps content',{open:true,expandable:true,previewChevron:false,keepContentWhenOpen:true}],
  ].map(([label,extra])=>({name:'DisclosureRow '+label,original:'DisclosureRow.tsx',port:port('DisclosureRow'),
    props:log=>({icon,title:'Read file',collapsedContent:el('span',{className:'summary'},'3 lines'),children:el('pre',{},'body'),
      onToggle:()=>log.push('toggle'),className:'root',rowClassName:'row',contentClassName:'content',contentLayoutClassName:'layout',
      leadingClassName:'lead',chevronClassName:'chev',titleClassName:'title',...extra}),
    steps:extra.expandOnRowClick
      ?[['row click',click('[data-disclosure-row]')],['enter',key('[data-disclosure-row]','Enter')],['space',key('[data-disclosure-row]',' ')],['other key',key('[data-disclosure-row]','a')]]
      :extra.expandable?[['leading click',click('button')]]:[]})),

  // The markdown renderer's DisclosureRow (Nodes.svelte, whole-header toggle of the settled transcript rows): a
  // secondary click toggles nothing. Only the log is compared: that renderer draws its own, smaller markup (a native
  // button, no header/leading wrappers), which is not part of this case.
  {name:'DisclosureRow markdown renderer secondary click',export:'DisclosureRow',compare:'log',original:'DisclosureRow.tsx',port:()=>import('./primitives-parity-disclosure-probe.svelte'),
    props:log=>({className:'root',chevronClassName:'chev',title:'System prompt',collapsedContent:'2 sections',keepContentWhenOpen:true,
      open:false,expandable:true,expandOnRowClick:true,onToggle:()=>log.push('toggle'),children:'body'}),
    steps:[['secondary click',secondaryAt('[data-disclosure-row]')],['primary click',mouseAt('[data-disclosure-row]','click')]]},
  // UserTextRun / ReferenceChip (user-text.tsx)
  {name:'UserTextRun',original:'user-text.tsx',port:port('UserTextRun'),props:()=>({text:'  keep *raw* text  '})},
  ...['file','folder','skill','command','image'].map(appearance=>({name:'ReferenceChip display '+appearance,export:'ReferenceChip',original:'user-text.tsx',port:port('ReferenceChip'),
    props:()=>({appearance,label:'src/app.ts',title:'Open src/app.ts'})})),
  {name:'ReferenceChip activation and gestures',export:'ReferenceChip',original:'user-text.tsx',port:port('ReferenceChip'),
    props:log=>({appearance:'file',label:'a.ts',title:'Open a.ts',onActivate:()=>log.push('activate'),
      contextMenuProps:{onContextMenu:()=>log.push('menu'),tabIndex:-1}}),
    steps:[['click',click('button')],['double click detail',async({query,dispatch})=>{dispatch(()=>query('button').dispatchEvent(new MouseEvent('click',{bubbles:true,detail:2})));}],
      ['context menu',async({query,dispatch})=>{dispatch(()=>query('button').dispatchEvent(new MouseEvent('contextmenu',{bubbles:true})));}]]},
  // HoverCard / HoverCardGroup / QuotePreview
  {name:'HoverCard closed',original:'HoverCard.tsx',port:port('HoverCard'),props:()=>({anchor:el('b',{},'anchor'),content:el('i',{},'card')})},
  ...[['compact',{}],['preview',{variant:'preview'}],['inline fit',{inline:true,fitContent:true}],
    ['copyable',{copyText:'abc',copyLabel:'Copy',copiedLabel:'Copied'}]].map(([label,extra])=>({
    name:'HoverCard opens '+label,original:'HoverCard.tsx',port:port('HoverCard'),
    props:()=>({anchor:el('b',{},'anchor'),content:el('i',{},'card'),openDelayMs:40,...extra}),
    steps:[['enter',pointer('b','enter')],['dwell',wait(80)],['leave',pointer('b','leave')],['grace',wait(260)]]})),
  {name:'HoverCard disabled never opens',original:'HoverCard.tsx',port:port('HoverCard'),
    props:()=>({anchor:el('b',{},'anchor'),content:el('i',{},'card'),openDelayMs:0,disabled:true}),
    steps:[['enter',pointer('b','enter')],['dwell',wait(5)]]},
  {name:'HoverCardGroup span',original:'HoverCardGroup.tsx',port:port('HoverCardGroup'),props:()=>({as:'span',className:'list',children:el('em',{},'rows')})},
  {name:'HoverCardGroup div default',original:'HoverCardGroup.tsx',port:port('HoverCardGroup'),props:()=>({children:'rows'})},
  {name:'QuotePreview text',original:'QuotePreview.tsx',port:port('QuotePreview'),props:()=>({text:'a quoted line'}),
    // HoverCard schedules the open with setTimeout(0): snapshot only after the timer has run in both frameworks.
    steps:[['enter and dwell',seq(pointer('[data-quote-preview]','enter'),wait(5))]]},
  {name:'QuotePreview summary with removal',original:'QuotePreview.tsx',port:port('QuotePreview'),
    props:log=>({text:'long',summary:{label:'L1',title:'src/a.ts',detail:'1-4',body:'comment'},removal:{label:'Remove',onRemove:()=>log.push('remove')}}),
    steps:[['remove',click('button')]]},
  {name:'QuotePreview summary without detail',original:'QuotePreview.tsx',port:port('QuotePreview'),
    props:()=>({text:'long',summary:{label:'L1',title:'src/a.ts',body:'comment'}})},
  // AnimatedRows
  {name:'AnimatedRows',original:'AnimatedRows.tsx',port:port('AnimatedRows'),
    props:()=>({className:'rows',role:'list',label:'Sessions',rowKeys:['a','b'],ready:true,resetKey:'x',
      children:el('div',{'data-row-key':'a'},'A')}),
    steps:[['update keys',async({update})=>{update({rowKeys:['b'],children:el('div',{'data-row-key':'b'},'B')});}]]},
  // Existing ports
  ...[['ghost default',{}],['primary sm with icon',{variant:'primary',size:'sm',icon:el('i',{},'+'),className:'own','aria-label':'Add',disabled:true}]]
    .map(([label,extra])=>({name:'Button '+label,original:'Button.tsx',port:port('Button'),props:log=>({children:'Go',onClick:()=>log.push('click'),...extra}),
      steps:[['click',click('button')]]})),
  // React runs no onClick for a secondary-button click, outside portals too.
  {name:'Button secondary click',original:'Button.tsx',port:port('Button'),props:log=>({children:'Go',onClick:event=>log.push('click:'+event.button)}),
    steps:[['secondary click',async({query,dispatch})=>{dispatch(()=>query('button').dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,button:2})));}],
      ['primary click',click('button')]]},
  // A primary click dispatched from a native listener during a secondary click runs onClick once, for button 0.
  {name:'Button nested click during a secondary click',original:'Button.tsx',port:port('Button'),props:log=>({children:'Go',onClick:event=>log.push('click:'+event.button)}),
    steps:[['secondary click with a nested primary click',async({query,dispatch,log})=>{
      const button=query('button');
      const nested=event=>{if(event.button!==2) return;button.removeEventListener('click',nested);log.push('nested');button.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,button:0}));};
      button.addEventListener('click',nested);
      dispatch(()=>button.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,button:2})));}]]},
  // The owner replaces onClick while a secondary click is in its capture phase: the new handler skips that click too,
  // and the next primary click runs the new handler only.
  {name:'Button handler swapped during a secondary click',original:'Button.tsx',port:port('Button'),props:log=>({children:'Go',onClick:event=>log.push('first:'+event.button)}),
    steps:[['swap during capture',async({query,dispatch,update,log})=>{
      const button=query('button');
      const swap=event=>{if(event.button!==2) return;document.removeEventListener('click',swap,true);update({onClick:next=>log.push('second:'+next.button)});};
      document.addEventListener('click',swap,true);
      dispatch(()=>button.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,button:2})));}],
      ['primary click',click('button')]]},
  // The owner clears onClick while a secondary click is in its capture phase; neither that click nor the next primary
  // click runs a handler.
  {name:'Button handler cleared during a secondary click',original:'Button.tsx',port:port('Button'),props:log=>({children:'Go',onClick:event=>log.push('first:'+event.button)}),
    steps:[['clear during capture',async({query,dispatch,update})=>{
      const button=query('button');
      const clear=event=>{if(event.button!==2) return;document.removeEventListener('click',clear,true);update({onClick:undefined});};
      document.addEventListener('click',clear,true);
      dispatch(()=>button.dispatchEvent(new MouseEvent('click',{bubbles:true,cancelable:true,button:2})));}],
      ['primary click',click('button')]]},
  // React withholds the mouse handlers of a disabled control (getListener) even when it is the target of a
  // dispatched event; onPointerDown and onContextMenu still run.
  {name:'Button disabled dispatched mouse events',original:'Button.tsx',port:port('Button'),props:log=>{
      const on=name=>event=>log.push(name+':'+event.type);
      return {children:'Go',disabled:true,onClick:on('click'),onClickCapture:on('click capture'),onDoubleClick:on('double'),
        onMouseDown:on('down'),onMouseDownCapture:on('down capture'),onMouseUp:on('up'),onMouseMove:on('move'),onMouseEnter:on('enter'),
        onPointerDown:on('pointer'),onContextMenu:on('context')};
    },
    steps:[['click',mouseAt('button','click')],['press',mouseAt('button','mousedown')],['release',mouseAt('button','mouseup')],
      ['move',mouseAt('button','mousemove')],['double',mouseAt('button','dblclick')],
      ['enter',async({query,dispatch})=>{const node=query('button');dispatch(()=>{node.dispatchEvent(new MouseEvent('mouseover',{bubbles:true,relatedTarget:null}));node.dispatchEvent(new MouseEvent('mouseenter',{relatedTarget:null}));});}],
      ['pointer down',async({query,dispatch})=>{dispatch(()=>query('button').dispatchEvent(new PointerEvent('pointerdown',{bubbles:true,cancelable:true})));}],
      ['context',mouseAt('button','contextmenu',{button:2})]]},
  {name:'Checkbox',original:'Checkbox.tsx',port:port('Checkbox'),props:log=>({label:'Use',checked:false,onChange:v=>log.push(v),title:'t',className:'c'}),
    steps:[['click',click('input')]]},
  {name:'Switch',original:'Switch.tsx',port:port('Switch'),props:log=>({label:'On',checked:true,onChange:v=>log.push(v),title:'t',className:'c',describedBy:'d'}),
    steps:[['click',click('button')]]},
  {name:'Input',original:'Input.tsx',port:port('Input'),props:()=>({placeholder:'Name',className:'c',icon:el('i',{},'@'),defaultValue:'x','aria-label':'name'})},
  // React onChange on a text input fires per edit; a controlled value the owner did not take is restored, and one
  // it took stays after the re-render.
  {name:'Input controlled',original:'Input.tsx',port:port('Input'),
    props:log=>({value:'a','aria-label':'name',onChange:event=>log.push('change:'+event.target.value)}),
    steps:[['declined edit',typeText('input','ab')],
      ['accepted edit',async step=>{await typeText('input','abc')(step);step.update({value:'abc'});step.log.push('after:'+step.query('input').value);}]]},
  {name:'Input checkbox change',original:'Input.tsx',port:port('Input'),
    props:log=>({type:'checkbox','aria-label':'flag',onChange:event=>log.push('change:'+event.target.checked)}),
    steps:[['click',click('input')]]},
  {name:'InspectButton',original:'InspectButton.tsx',port:port('InspectButton'),props:log=>({label:'Inspect',onClick:()=>log.push('inspect'),className:'c'}),
    steps:[['click',click('button')]]},
  ...[['static',{}],['interactive active',{active:true,onClick:()=>{}}]].map(([label,extra])=>({name:'Pill '+label,original:'Pill.tsx',port:port('Pill'),
    props:()=>({children:'3 files',className:'c',...extra})})),
  ...['outline','solid','danger'].map(tone=>({name:'Tag '+tone,original:'Tag.tsx',port:port('Tag'),props:()=>({tone,children:'beta',className:'c'})})),
  ...[['dot done',{state:'done'}],['ongoing',{state:'ongoing'}],['step done',{state:'done',appearance:'step',size:12}],['failed',{state:'failed',className:'c'}]]
    .map(([label,extra])=>({name:'StateDot '+label,original:'StateDot.tsx',port:port('StateDot'),props:()=>extra})),
  ...[['plain',{keys:['Ctrl','K']}],['tooltip joined',{keys:['Ctrl','+','K'],variant:'tooltip',className:'c'}]]
    .map(([label,extra])=>({name:'ShortcutKeys '+label,original:'ShortcutKeys.tsx',port:port('ShortcutKeys'),props:()=>extra})),
  {name:'UserMessageBubble',original:'UserMessageBubble.tsx',port:port('UserMessageBubble'),props:()=>({className:'c',children:'hello','data-x':'1'})},
  {name:'SegmentedTabs',original:'SegmentedTabs.tsx',port:port('SegmentedTabs'),
    props:log=>({label:'View',value:'a',onChange:v=>log.push(v),size:'sm',className:'c',
      items:[{value:'a',label:'A',id:'ta',panelId:'pa'},{value:'b',label:'B',id:'tb',panelId:'pb'}]}),
    steps:[['click b',click('#tb')],['arrow',key('#ta','ArrowRight')]]},
  {name:'SearchField',original:'SearchField.tsx',port:port('SearchField'),
    props:log=>({value:'abc',placeholder:'Find',onChange:v=>log.push(v),clearLabel:'Clear',onClear:()=>log.push('clear'),className:'c'}),
    steps:[['clear',click('button')]]},
  {name:'RiskConfirmation',original:'RiskConfirmation.tsx',port:port('RiskConfirmation'),
    props:log=>({open:true,title:'Delete?',description:'Gone.',acknowledgeLabel:'I understand',cancelLabel:'Cancel',closeLabel:'Close',confirmLabel:'Delete',
      acknowledged:false,onAcknowledgedChange:v=>log.push(v),onCancel:()=>log.push('cancel'),onConfirm:()=>log.push('confirm')})},
  {name:'Modal',original:'Modal.tsx',port:port('Modal'),
    props:log=>({open:true,title:'Title',description:'Desc',onClose:()=>log.push('close'),children:el('p',{},'body'),footer:el('button',{},'OK'),className:'c',contentClassName:'cc'}),
    steps:[['escape',async({dispatch})=>{dispatch(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})));}]]},
  {name:'Modal closed',original:'Modal.tsx',port:port('Modal'),empty:true,props:()=>({open:false,title:'Title',onClose:()=>{}})},
  ...['disconnected','connecting','recovered'].map(state=>({name:'ConnectionIndicator '+state,original:'ConnectionIndicator.tsx',port:port('ConnectionIndicator'),
    props:log=>({state,disconnectedLabel:'Offline',connectingLabel:'Connecting',recoveredLabel:'Back',reconnectActionLabel:'Reconnect',
      restartActionLabel:'Restart',onReconnect:()=>log.push('reconnect')}),
    steps:[['leave',async({update})=>{update({state:undefined});}],['exit',wait(200)]]})),
  ...[['path ts',{path:'src/a.ts'}],['kind pdf',{kind:'pdf',size:20,className:'c'}],['folder-ish',{path:'README.md'}]]
    .map(([label,extra])=>({name:'FileTypeIcon '+label,original:'FileTypeIcon.tsx',port:port('FileTypeIcon'),props:()=>extra})),
  {name:'CodeFileIcon',original:'CodeFileIcon.tsx',port:port('CodeFileIcon'),props:()=>({type:'typescript',className:'c'})},
  {name:'JsonBlock',original:'markdown/JsonBlock.tsx',port:port('JsonBlock'),props:()=>({label:'payload',payload:{a:1,b:[true,null,'x']},defaultOpen:true,truncatedLabel:n=>n+' more'})},
  {name:'ImageLightbox',original:'ImageLightbox.tsx',port:port('ImageLightbox'),
    props:log=>({src:'data:image/png;base64,AA==',alt:'pic',labels:{dialog:'Image',close:'Close'},onClose:()=>log.push('close')})},
  {name:'MarqueeText',export:'MarqueeText',original:'Marquee.tsx',port:port('MarqueeText'),props:()=>({className:'c',children:'long title'})},
  // ZoomControls: steppers, the preset menu (portaled) with an optional fit row, the transient showZoom handle, and the
  // activity report (hover/focus/menu).
  ...[['with fit',{zoom:1,visible:true,fit:{label:'Fit width',selected:false}}],['minimum without fit',{zoom:0.25,visible:false}],
    ['maximum fit selected',{zoom:4,visible:true,fit:{label:'Fit width',selected:true},className:'own'}]].map(([label,extra])=>({
    name:'ZoomControls '+label,original:'ZoomControls.tsx',port:port('ZoomControls'),portalOrder:'any',
    props:log=>({...extra,fit:extra.fit&&{...extra.fit,onSelect:()=>log.push('fit')},labels:zoomLabels,
      onZoom:value=>log.push('zoom:'+value),onActiveChange:active=>log.push('active:'+active)}),
    steps:[['out',click('button[aria-label="Zoom out"]')],['in',click('button[aria-label="Zoom in"]')],
      ['open menu',click('button[aria-label="Zoom level"]')],
      ['choose',async({dispatch})=>{dispatch(()=>[...document.querySelectorAll('[role="menuitem"]')].find(node=>node.textContent.includes(extra.fit?'Fit width':'200%')).click());}]]})),
  {name:'ZoomControls showZoom and hover',original:'ZoomControls.tsx',port:port('ZoomControls'),
    // A callback ref (the harness's Svelte props are deeply reactive, so an object ref would be a proxy copy).
    props:log=>({zoom:1,visible:true,labels:zoomLabels,ref:handle=>{log.handle=handle;},onZoom:value=>log.push('zoom:'+value),onActiveChange:active=>log.push('active:'+active)}),
    steps:[['show 1.5',async({log,dispatch,framework})=>{if(!log.handle) throw Error(framework+' handle not set');dispatch(()=>log.handle.showZoom(1.5));}],['in from 1.5',click('button[aria-label="Zoom in"]')],
      ['commit 2',async({update})=>{update({zoom:2});}],['hover',pointer('[role="toolbar"]','enter')],['leave',pointer('[role="toolbar"]','leave')],
      ['focus',async({query,dispatch})=>{dispatch(()=>query('button[aria-label="Zoom in"]').focus());}]]},
  // React's effect depends on all three flags, so focus while hovered reports active again (false,true,true).
  {name:'ZoomControls hover then focus',original:'ZoomControls.tsx',port:port('ZoomControls'),
    props:log=>({zoom:1,visible:true,labels:zoomLabels,onZoom:value=>log.push('zoom:'+value),onActiveChange:active=>log.push('active:'+active)}),
    steps:[['hover',pointer('[role="toolbar"]','enter')],
      ['focus while hovered',async({query,dispatch})=>{dispatch(()=>query('button[aria-label="Zoom in"]').focus());}],
      ['leave while focused',pointer('[role="toolbar"]','leave')],
      ['blur',async({query,dispatch})=>{dispatch(()=>query('button[aria-label="Zoom in"]').blur());}]]},
  // The menu is portaled, but React's toolbar onPointerEnter/onPointerLeave and focus capture follow the component
  // tree: moving from the toolbar into the open menu changes nothing, focus in the menu is focus inside, and leaving
  // the menu for the page is the toolbar's pointer leave.
  {name:'ZoomControls menu crossing',original:'ZoomControls.tsx',port:port('ZoomControls'),portalOrder:'any',
    props:log=>({zoom:1,visible:true,labels:zoomLabels,onZoom:value=>log.push('zoom:'+value),onActiveChange:active=>log.push('active:'+active)}),
    steps:[['hover',pointer('[role="toolbar"]','enter')],['open menu',click('button[aria-label="Zoom level"]')],
      ['into the menu',cross('button[aria-label="Zoom level"]','[role="menuitem"]')],
      ['focus a menu item',async({dispatch})=>{dispatch(()=>document.querySelector('[role="menuitem"]').focus());}],
      ['out to the page',cross('[role="menuitem"]',()=>document.body)],
      ['choose',async({dispatch})=>{dispatch(()=>[...document.querySelectorAll('[role="menuitem"]')].find(node=>node.textContent.includes('200%')).click());}]]},
  // Keyboard focus walking the open menu's portaled rows (focusout, then focusin, in one dispatch) leaves the activity
  // unchanged in React, which compares the committed flags; so does focus coming back from the toolbar into a row.
  {name:'ZoomControls menu keyboard',original:'ZoomControls.tsx',port:port('ZoomControls'),portalOrder:'any',
    props:log=>({zoom:0.25,visible:true,labels:zoomLabels,onZoom:value=>log.push('zoom:'+value),onActiveChange:active=>log.push('active:'+active)}),
    steps:[['open menu',seq(click('button[aria-label="Zoom level"]'),focused)],
      ['first row',async step=>{step.dispatch(()=>document.querySelector('[role="menuitem"]').focus());focused(step);}],
      ['arrow down',async step=>{await arrowDown(step);focused(step);}],['arrow down again',async step=>{await arrowDown(step);focused(step);}],
      ['focus the toolbar button',async step=>{step.dispatch(()=>document.querySelector('button[aria-label="Zoom level"]').focus());focused(step);}],
      ['back into a row',async step=>{step.dispatch(()=>document.querySelectorAll('[role="menuitem"]')[2].focus());focused(step);}]]},
  // useImperativeHandle re-runs when the ref changes: the old callback ref gets null, the new one a fresh handle.
  {name:'ZoomControls ref change',original:'ZoomControls.tsx',port:port('ZoomControls'),
    // The first callback runs once the toolbar is in the document (React's layout phase).
    props:log=>({zoom:1,visible:true,labels:zoomLabels,ref:handle=>{log.push('first:'+(handle?'handle:toolbar '+(document.querySelector('[role="toolbar"]')!==null):'null'));if(handle)log.first=handle;},
      onZoom:value=>log.push('zoom:'+value),onActiveChange:active=>log.push('active:'+active)}),
    steps:[['change ref',async({update,log})=>{update({ref:handle=>{log.push('second:'+(handle?(handle===log.first?'same':'fresh'):'null'));if(handle)log.second=handle;}});}],
      ['show 0.5 through the new handle',async({log,dispatch,framework})=>{if(!log.second) throw Error(framework+' new handle not set');dispatch(()=>log.second.showZoom(0.5));}],
      ['drop the ref',async({update})=>{update({ref:null});}]]},
  {name:'MenuSurface',original:'MenuSurface.tsx',port:port('MenuSurface'),props:()=>({compact:true,phase:'enter',className:'c',role:'menu',children:el('button',{},'x')})},
  // React writes the style object key by key: a property a hook set with setProperty stays across re-renders until the
  // style object names it with null, which clears it.
  {name:'MenuSurface style reconciliation',original:'MenuSurface.tsx',port:port('MenuSurface'),props:()=>({role:'menu',style:{left:3},children:el('button',{},'x')}),
    steps:[['hook sets --hook',async({query,dispatch})=>{dispatch(()=>query('[data-menu-material]').style.setProperty('--hook','9px'));}],
      ['re-render keeps it',async({update})=>{update({style:{left:4}});}],
      ['explicit null clears it',async({update})=>{update({style:{'--hook':null}});}]]},
  // React diffs raw values: null then false is a change, so the clear repeats after an imperative write.
  {name:'MenuSurface consecutive clears',original:'MenuSurface.tsx',port:port('MenuSurface'),props:()=>({role:'menu',style:{'--hook':null},children:el('button',{},'x')}),
    steps:[['hook sets --hook',async({query,dispatch})=>{dispatch(()=>query('[data-menu-material]').style.setProperty('--hook','9px'));}],
      ['false clears it again',async({update})=>{update({style:{'--hook':false}});}],
      ['hook sets it once more',async({query,dispatch})=>{dispatch(()=>query('[data-menu-material]').style.setProperty('--hook','7px'));}],
      ['same false keeps it',async({update})=>{update({style:{'--hook':false}});}]]},
  // React assigns an object value to the style property, so a priority suffix makes it invalid and nothing is set.
  {name:'MenuSurface object priority',original:'MenuSurface.tsx',port:port('MenuSurface'),props:()=>({role:'menu',style:{left:'3px !important','margin-left':'2px !important','margin-Left':'5px','--dsh-menu-enter':'777ms',top:4},children:el('button',{},'x')})},
  // A key that leaves the style object is cleared even when its last value was already a clear.
  {name:'MenuSurface removed clear key',original:'MenuSurface.tsx',port:port('MenuSurface'),props:()=>({role:'menu',style:{'--hook':null,left:3},children:el('button',{},'x')}),
    steps:[['hook sets --hook',async({query,dispatch})=>{dispatch(()=>query('[data-menu-material]').style.setProperty('--hook','9px'));}],
      ['removing the key clears it',async({update})=>{update({style:{left:3}});}]]},
  {name:'Toast',original:'Toast.tsx',port:port('Toast'),props:log=>({text:'Saved',tone:'success',icon:el('i',{},'v'),onDone:()=>log.push('done')})},
  // A secondary click on a Toast action or the reconnect button runs no onClick (generated popup views).
  {name:'Toast action secondary click',original:'Toast.tsx',port:port('Toast'),
    props:log=>({text:'Removed',actions:[{label:'Undo',onClick:()=>log.push('undo')}],onDone:()=>log.push('done')}),
    steps:[['secondary click',secondaryAt(labelled('Undo'))],['primary click',mouseAt(labelled('Undo'),'click')]]},
  {name:'ConnectionIndicator secondary click',original:'ConnectionIndicator.tsx',port:port('ConnectionIndicator'),
    props:log=>({state:'disconnected',disconnectedLabel:'Offline',connectingLabel:'Connecting',recoveredLabel:'Back',reconnectActionLabel:'Reconnect',
      restartActionLabel:'Restart',onReconnect:()=>log.push('reconnect')}),
    steps:[['secondary click',secondaryAt('button')],['primary click',mouseAt('button','click')]]},
  // React skips the whole cloned onClick for a secondary click: the child's callback and the pin or dismiss.
  {name:'Tooltip openOnClick secondary click',original:'Tooltip.tsx',port:()=>import('./primitives-parity-tooltip-probe.svelte'),
    props:log=>({label:'Why',openOnClick:true,onAnchorClick:event=>log.push('own click:'+event.button),
      children:{reactElement:R=>R.createElement('button',{type:'button',onClick:event=>log.push('own click:'+event.button)},'anchor'),svelte:undefined}}),
    steps:[['secondary click',secondaryAt('button')],['primary click pins',mouseAt('button','click')],
      ['secondary click while pinned',secondaryAt('button')],['primary click unpins',mouseAt('button','click')]]},
  // The anchor's own onClickCapture stays on it under the tooltip (React cloneElement keeps it); a secondary click
  // runs neither phase.
  {name:'Tooltip anchor click capture',original:'Tooltip.tsx',port:()=>import('./primitives-parity-tooltip-probe.svelte'),
    props:log=>{
      const onAnchorClick=event=>log.push('own click:'+event.button), onAnchorClickCapture=event=>log.push('own capture:'+event.button);
      return {label:'Why',onAnchorClick,onAnchorClickCapture,
        children:{reactElement:R=>R.createElement('button',{type:'button',onClick:onAnchorClick,onClickCapture:onAnchorClickCapture},'anchor'),svelte:undefined}};
    },
    steps:[['primary click',mouseAt('button','click')],['secondary click',secondaryAt('button')]]},
  {name:'Tooltip closed',original:'Tooltip.tsx',port:()=>import('./primitives-parity-tooltip-probe.svelte'),
    props:()=>({label:'Tip',shortcutKeys:['Ctrl','K'],children:{reactElement:R=>R.createElement('button',{type:'button'},'anchor'),svelte:undefined}})},
  // Keyboard focus on a control inside a wrapper anchor raises the bubble (React onFocus is focusin).
  {name:'Tooltip focus inside wrapper',original:'Tooltip.tsx',port:()=>import('./primitives-parity-tooltip-probe.svelte'),
    props:()=>({label:'Zoom in',anchor:'wrapper',anchorText:'+',
      children:{reactElement:R=>R.createElement('span',null,R.createElement('button',{type:'button'},'+')),svelte:undefined}}),
    steps:[['tab in',async({query,dispatch})=>{dispatch(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true})));dispatch(()=>query('button').focus());}],
      ['tab out',async({query,dispatch})=>{dispatch(()=>query('button').blur());}]]},
  // A component anchor: the port passes attach={attach} to Button; the anchor's own onClick and ref still run.
  {name:'Tooltip Button anchor',original:'Tooltip.tsx',wrapOriginal:'Button.tsx',port:()=>import('./primitives-parity-tooltip-probe.svelte'),
    props:log=>{
      const ref=element=>{log.push('ref:'+(element?.tagName ?? null));};
      const onAnchorClick=()=>log.push('own click');
      return {label:'Save',anchor:'Button',anchorText:'Save',onAnchorClick,anchorRef:ref,
        children:{reactElement:(R,wrap)=>R.createElement(wrap.Button,{ref,onClick:onAnchorClick},'Save'),svelte:undefined}};
    },
    steps:[['tab in',async({query,dispatch})=>{dispatch(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true})));dispatch(()=>query('button').focus());}],
      ['click',click('button')]]},
  // closeTopModal with the menu open leaves the dialog open (the menu is the foreground layer) in both.
  // An owner consuming a key from its owned portal: the Modal's onKeyDownCapture sees keys pressed in its open,
  // body-portaled Menu and stops Escape, so neither the menu nor the dialog layer closes.
  {name:'Modal owns portaled Menu keys',export:'Modal',portalOrder:'any',original:'Modal.tsx',wrapOriginal:'Menu.tsx',port:()=>import('./primitives-parity-modal-probe.svelte'),
    props:log=>{
      const menu={open:true,portal:true,items:[{id:'a',label:'Alpha'},{id:'b',label:'Beta'}],onSelect:id=>log.push('select:'+id),onClose:()=>log.push('menu close')};
      return {open:true,title:'Dialog',closeLabel:'Close',onClose:()=>log.push('dialog close'),menu,
        onKeyDownCapture:event=>{log.push('capture:'+event.key);if(event.key==='Escape') event.stopPropagation();},
        children:{reactElement:(R,wrap)=>R.createElement(wrap.Menu,{...menu,anchor:R.createElement('button',{type:'button'},'More')}),svelte:undefined}};
    },
    steps:[['closeTopModal with menu open',async({framework,dispatch,log})=>{
        const {closeTopModal}=await modalLayers[framework]();
        // closeTopModal compares the last dialog/menu in document order with the top layer, so their body order must
        // match React's exactly; only the menu's decorative aria-hidden backing layer lands elsewhere (portalOrder).
        log.push('layers:'+[...document.body.children].map(node=>node.querySelector?.('[role="dialog"]')?'dialog':node.matches('[role="menu"],[data-menu-popup]') || node.querySelector('[role="menu"]')?'menu':null).filter(Boolean).join(','));
        dispatch(()=>closeTopModal(document));
      }],
      ['escape in menu',async({dispatch})=>{dispatch(()=>document.querySelector('[role="menuitem"]').dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})));}],
      ['arrow in menu',async({dispatch})=>{dispatch(()=>document.querySelector('[role="menuitem"]').dispatchEvent(new KeyboardEvent('keydown',{key:'ArrowDown',bubbles:true,cancelable:true})));}]]},
  // The pinned Forge caller (client-ui-forge EnvironmentRows.tsx:121): a MarqueeText anchor with its own ref and
  // tabIndex; focus and hover raise the bubble.
  {name:'Tooltip MarqueeText anchor',original:'Tooltip.tsx',wrapOriginal:'Marquee.tsx',port:()=>import('./primitives-parity-tooltip-probe.svelte'),
    props:log=>{
      const ref=element=>{log.push('ref:'+(element?.tagName ?? null));};
      return {label:'main · /repo',side:'left',delayMs:0,anchor:'MarqueeText',anchorText:'main',anchorRef:ref,
        children:{reactElement:(R,wrap)=>R.createElement(wrap.MarqueeText,{ref,className:'envName',tabIndex:0},'main'),svelte:undefined}};
    },
    steps:[['tab in',async({query,dispatch})=>{dispatch(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key:'Tab',bubbles:true})));dispatch(()=>query('[tabindex="0"]').focus());}],
      ['tab out',async({query,dispatch})=>{dispatch(()=>query('[tabindex="0"]').blur());}],
      ['hover',pointer('[tabindex="0"]','enter')]]},
  {name:'Menu closed',original:'Menu.tsx',port:port('Menu'),
    props:log=>({open:false,anchor:el('button',{},'More'),items:[{id:'a',label:'Alpha'},{type:'separator',id:'s'},{id:'b',label:'Beta',danger:true}],onSelect:id=>log.push(id),onClose:()=>log.push('close')})},
  // An open submenu: useMenuSubmenu measures the child card and sets --dsh-submenu-row-offset and --dsh-submenu-height on
  // it (jsdom lays out nothing, so both are 0px in each framework), then picks the side or page layout.
  {name:'Menu submenu open',original:'Menu.tsx',port:port('Menu'),
    props:log=>({open:true,anchor:el('button',{},'More'),items:[{id:'a',label:'Alpha'},{id:'repo',label:'Repository',submenu:[{id:'x',label:'octo/x'},{id:'y',label:'octo/y'}]}],
      onSelect:id=>log.push(id),onClose:()=>log.push('close')}),
    steps:[['open child',click('[aria-haspopup="menu"]')],['choose',async({dispatch})=>{dispatch(()=>[...document.querySelectorAll('[role="menuitem"]')].find(node=>node.textContent==='octo/y').click());}]]},
  // A secondary click on an item selects nothing and opens no child card, and the list's own onClick (which stops the
  // click) does not run either, so the click reaches the window.
  {name:'Menu secondary click',original:'Menu.tsx',port:port('Menu'),
    props:log=>({open:true,anchor:el('button',{},'More'),items:[{id:'a',label:'Alpha'},{id:'repo',label:'Repository',submenu:[{id:'x',label:'octo/x'},{id:'y',label:'octo/y'}]}],
      onSelect:id=>log.push(id),onClose:()=>log.push('close')}),
    steps:[['secondary click on an item',secondaryAt(labelled('Alpha'))],['secondary click on the submenu parent',secondaryAt('[aria-haspopup="menu"]')],
      ['open child',mouseAt('[aria-haspopup="menu"]','click')],['secondary click in the child',secondaryAt(labelled('octo/y'))],
['choose',mouseAt(labelled('octo/y'),'click')]]},
  {name:'Menu open',original:'Menu.tsx',port:port('Menu'),
    props:log=>({open:true,anchor:el('button',{},'More'),selectedId:'a',items:[{id:'a',label:'Alpha'},{type:'separator',id:'s'},{type:'label',id:'l',text:'Group'},{id:'b',label:'Beta',danger:true,shortcut:{keys:['Ctrl','B']}}],
      onSelect:id=>log.push(id),onClose:()=>log.push('close')}),
    steps:[['select beta',async({query,dispatch})=>{dispatch(()=>[...document.querySelectorAll('button')].find(b=>b.textContent.includes('Beta')).click());}]]},

  // Ports outside app/src/primitives and generated element-tree wrappers
  {name:'PathLabel',original:'PathLabel.tsx',port:()=>import('../../app/src/documents/PathLabel.svelte'),props:()=>({path:'src/lib/a.ts',className:'c'})},
  {name:'PathLabel bare name',original:'PathLabel.tsx',port:()=>import('../../app/src/documents/PathLabel.svelte'),props:()=>({path:'a.ts'})},
  {name:'SegmentedControl',original:'SegmentedControl.tsx',port:()=>import('../../app/src/statistics/SegmentedControl.svelte'),
    props:log=>({id:'seg',value:'b',label:'Range',onChange:v=>log.push(v),className:'c',options:[{value:'a',label:'Day'},{value:'b',label:'Week'},{value:'c',label:'Month',disabled:true}]}),
    steps:[['click a',async({query,dispatch})=>{dispatch(()=>query('[role="radio"],button').click());}]]},
  {name:'FishLogo',original:'FishLogo.tsx',port:()=>import('../../app/src/shell-views/FishLogo.svelte'),props:()=>({size:32,className:'c'})},
  {name:'BrandWordmark',original:'BrandWordmark.tsx',port:()=>import('../../app/src/projected-ui/packages/client/ui-primitives/src/client/BrandWordmark/BrandWordmark.svelte'),props:()=>({size:20,className:'c'})},
  {name:'BrandWordmark no mark',original:'BrandWordmark.tsx',port:()=>import('../../app/src/projected-ui/packages/client/ui-primitives/src/client/BrandWordmark/BrandWordmark.svelte'),props:()=>({includeMark:false})},
  {name:'MenuGroup',original:'MenuGroup.tsx',port:()=>import('../../app/src/projected-ui/packages/client/ui-primitives/src/client/MenuGroup/MenuGroup.svelte'),props:()=>({label:'Recent',children:el('button',{},'x')})},
  ...['AutoReviewMedium','AutoReviewRegular','FullAccessMedium','FullAccessRegular','ReadOnlyMedium','ReadOnlyRegular','WorkspaceWriteMedium','WorkspaceWriteRegular'].map(kind=>({
    name:'PermissionIcon'+kind,export:'PermissionIcon'+kind,original:'PermissionIcon.tsx',
    port:()=>import('../../app/src/projected-ui/packages/client/ui-primitives/src/client/PermissionIcon/index.js').then(m=>({default:m['PermissionIcon'+kind]})),props:()=>({size:16,className:'c'})})),
  ...['session','file','folder'].flatMap(kind=>['Regular','Medium'].map(weight=>({name:'ReferenceIcon'+weight+' '+kind,export:'ReferenceIcon'+weight,original:'ReferenceIcon.tsx',
    port:()=>import('../../app/src/projected-ui/packages/client/ui-primitives/src/client/ReferenceIcon/index.js').then(m=>({default:m['ReferenceIcon'+weight]})),props:()=>({kind,size:16})}))),
  ...['url','folder','code','image','document','other'].flatMap(kind=>['Regular','Medium'].map(weight=>({name:'LinkIcon'+weight+' '+kind,export:'LinkIcon'+weight,original:'LinkIcon.tsx',
    port:port('LinkIcon'+weight),props:()=>({kind,size:16,className:'c'})}))),
  ...['Terminal','Loop','Subagent','Search','Default'].map(kind=>({name:'PluginArtwork'+kind,export:'PluginArtwork'+kind,original:'plugin-artwork.tsx',
    port:()=>import('../../app/src/projected-ui/packages/client/ui-primitives/src/client/plugin-artwork/index.js').then(m=>({default:m['PluginArtwork'+kind]})),props:()=>({size:36,className:'c'})})),
  {name:'GuideArtworkBrowser',original:'guide-artwork.tsx',port:()=>import('../../app/src/GuideArtworkBrowser.svelte'),props:()=>({size:36,className:'c'})},
  {name:'GuideArtworkFiles',original:'guide-artwork.tsx',port:()=>import('../../app/src/GuideArtworkFiles.svelte'),props:()=>({size:36,className:'c'})},
  {name:'ReadBlock',original:'ReadBlock.tsx',viewport:true,port:()=>import('../../app/src/markdown/ReadBlock.svelte'),
    props:()=>({label:'a.ts',lines:[{number:1,text:'const a = 1'},{number:2,text:'export {a}'}],totalLines:2,lang:'ts',className:'c',
      labels:{copy:'Copy',copied:'Copied',expand:n=>'Show '+n,collapse:'Less',toolbar:{wrap:'Wrap',nowrap:'No wrap'}}}),
    steps:[['plain fallback',expectPresent('[data-read] [class*="content"]:not(:has(span))')],['in view',intersect],['highlighted',waitFor('[style*="--shiki-token"]')]]},
  {name:'MarkdownText',original:'markdown/MarkdownText.tsx',port:port('MarkdownText'),ignoreAttributes:['xmlns'],
    props:()=>({text:'# Title\n\nSome *em* and `code` and a [link](https://example.com).\n\n- one\n- two\n',
      labels:{code:{copyLabel:'Copy',copiedLabel:'Copied',toolbarLabels:{wrap:'Wrap',noWrap:'No wrap'}},copyTex:'Copy TeX',jsonTruncated:n=>n+' more'}})},
  // Known difference outside app/src/primitives: markdown/Nodes.svelte writes an xmlns attribute on every SVG/MathML
  // descendant (<svelte:element xmlns>); React writes none. The elements' namespaces match, so xmlns is ignored here.
  {name:'FenceMathBlock',original:'markdown/FenceBlocks.tsx',port:port('FenceMathBlock'),ignoreAttributes:['xmlns'],props:()=>({code:'x^2'})},
  {name:'FenceCodeBlock',original:'markdown/FenceBlocks.tsx',port:port('FenceCodeBlock'),ignoreAttributes:['xmlns'],viewport:true,
    props:()=>({lang:'js',code:'const a = 1',labels:{copyLabel:'Copy',copiedLabel:'Copied',toolbarLabels:{wrap:'Wrap',noWrap:'No wrap'}}}),
    steps:[['plain fallback',expectPresent('pre code')],['in view and highlighted',seq(intersect,waitFor('[style*="--shiki-token"]'))]]},
  {name:'CodeBlock',original:'markdown/CodeBlock.tsx',port:port('CodeBlock'),ignoreAttributes:['xmlns'],viewport:true,
    props:()=>({code:'let x = 2\n',lang:'ts',copyLabel:'Copy',copiedLabel:'Copied',lineNumbers:true,className:'c',toolbarLabels:{wrap:'Wrap',noWrap:'No wrap'}}),
    steps:[['plain fallback',expectPresent('pre code')],['in view and highlighted',seq(intersect,waitFor('[style*="--shiki-token"]'))]]},
  // A lazily loaded grammar: plain before it comes into view, highlighted once the grammar has loaded. The state while
  // the import is in flight is not compared: its end depends on module loading, not on the component.
  {name:'CodeBlock lazy grammar',export:'CodeBlock',original:'markdown/CodeBlock.tsx',port:port('CodeBlock'),ignoreAttributes:['xmlns'],viewport:true,
    props:()=>({code:'fn main() {}\n',lang:'rust',copyLabel:'Copy',copiedLabel:'Copied'}),
    steps:[['plain fallback',expectPresent('pre code')],['in view and highlighted',seq(intersect,waitFor('[style*="--shiki-token"]'))]]},
  {name:'MarkdownDelegateProvider',original:'markdown/MarkdownDelegate.tsx',port:port('MarkdownDelegateProvider'),props:()=>({children:el('p',{},'scoped'),openFile:()=>{}})},
  // renderCode contract: React passes {lang, code, streaming, meta} to a renderer and mounts the node; the port's
  // renderCode is a snippet taking the same object. The second step replaces the renderer while mounted.
  {name:'MarkdownText renderCode delegate',export:'MarkdownText',original:'markdown/MarkdownText.tsx',wrapOriginal:'markdown/MarkdownDelegate.tsx',
    port:()=>import('./primitives-parity-delegate-probe.svelte'),ignoreAttributes:['xmlns'],
    reactWrap:(R,delegate,props)=>element=>R.createElement(delegate.MarkdownDelegateProvider,{renderCode:props.renderCode},element),
    props:()=>({text:'Intro\n\n```PY title="x"\nprint(1)\n```\n',labels:markdownLabels,renderCode:fenceRenderer('custom')}),
    steps:[['replace renderer',async({update})=>{update({renderCode:fenceRenderer('next')});}]]},
  ...[['IconCheckOutlineRegular',{}],['IconChevronDownOutlineRegular',{size:12,className:'c'}],['IconWarningOutlineMedium',{size:20}]].map(([name,props])=>({
    name,original:'icons/index.tsx',port:()=>import('../../app/src/ported/packages/client/ui-primitives/src/client/icons/index.ts').then(m=>({default:m[name]})),props:()=>props})),
  ...blockCases,
  ...settingsCases,
];
