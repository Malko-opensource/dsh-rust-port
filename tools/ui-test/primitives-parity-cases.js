// Parity cases for tools/ui-test/primitives-parity.test.js. Each case names the original file under
// packages/client/ui-primitives/src/client/ of the runnable original install, the Svelte port, the shared props
// (el() descriptors become a React element or a raw snippet; {react, svelte} pairs are framework specific;
// {reactElement: React => element, svelte} builds a React element) and optional interaction steps.
import {ORIGINAL_CLIENT,el,click,key,port,pointer,wait} from './primitives-parity-helpers.js';
export {ORIGINAL_CLIENT};
const icon=el('i',{className:'icon'},'*');

import {blockCases} from './primitives-parity-cases-blocks.js';
import {settingsCases} from './primitives-parity-cases-settings.js';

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
    steps:[['enter',pointer('[data-quote-preview]','enter')],['dwell',wait(5)]]},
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
  {name:'Checkbox',original:'Checkbox.tsx',port:port('Checkbox'),props:log=>({label:'Use',checked:false,onChange:v=>log.push(v),title:'t',className:'c'}),
    steps:[['click',click('input')]]},
  {name:'Switch',original:'Switch.tsx',port:port('Switch'),props:log=>({label:'On',checked:true,onChange:v=>log.push(v),title:'t',className:'c',describedBy:'d'}),
    steps:[['click',click('button')]]},
  {name:'Input',original:'Input.tsx',port:port('Input'),props:()=>({placeholder:'Name',className:'c',icon:el('i',{},'@'),defaultValue:'x','aria-label':'name'})},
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
  {name:'Modal closed',original:'Modal.tsx',port:port('Modal'),props:()=>({open:false,title:'Title',onClose:()=>{}})},
  ...['disconnected','connecting'].map(state=>({name:'ConnectionIndicator '+state,original:'ConnectionIndicator.tsx',port:port('ConnectionIndicator'),
    props:log=>({state,disconnectedLabel:'Offline',connectingLabel:'Connecting',recoveredLabel:'Back',reconnectActionLabel:'Reconnect',
      restartActionLabel:'Restart',onReconnect:()=>log.push('reconnect')})})),
  ...[['path ts',{path:'src/a.ts'}],['kind pdf',{kind:'pdf',size:20,className:'c'}],['folder-ish',{path:'README.md'}]]
    .map(([label,extra])=>({name:'FileTypeIcon '+label,original:'FileTypeIcon.tsx',port:port('FileTypeIcon'),props:()=>extra})),
  {name:'CodeFileIcon',original:'CodeFileIcon.tsx',port:port('CodeFileIcon'),props:()=>({type:'typescript',className:'c'})},
  {name:'JsonBlock',original:'markdown/JsonBlock.tsx',port:port('JsonBlock'),props:()=>({label:'payload',payload:{a:1,b:[true,null,'x']},defaultOpen:true,truncatedLabel:n=>n+' more'})},
  {name:'ImageLightbox',original:'ImageLightbox.tsx',port:port('ImageLightbox'),
    props:log=>({src:'data:image/png;base64,AA==',alt:'pic',labels:{dialog:'Image',close:'Close'},onClose:()=>log.push('close')})},
  {name:'MarqueeText',export:'MarqueeText',original:'Marquee.tsx',port:port('MarqueeText'),props:()=>({className:'c',children:'long title'})},
  {name:'MenuSurface',original:'MenuSurface.tsx',port:port('MenuSurface'),props:()=>({compact:true,phase:'enter',className:'c',role:'menu',children:el('button',{},'x')})},
  {name:'Toast',original:'Toast.tsx',port:port('Toast'),props:log=>({text:'Saved',tone:'success',icon:el('i',{},'v'),onDone:()=>log.push('done')})},
  {name:'Tooltip closed',original:'Tooltip.tsx',port:()=>import('./primitives-parity-tooltip-probe.svelte'),
    props:()=>({label:'Tip',shortcutKeys:['Ctrl','K'],children:{reactElement:R=>R.createElement('button',{type:'button'},'anchor'),svelte:undefined}})},
  {name:'Menu closed',original:'Menu.tsx',port:port('Menu'),
    props:log=>({open:false,anchor:el('button',{},'More'),items:[{id:'a',label:'Alpha'},{type:'separator',id:'s'},{id:'b',label:'Beta',danger:true}],onSelect:id=>log.push(id),onClose:()=>log.push('close')})},
  {name:'Menu open',original:'Menu.tsx',port:port('Menu'),
    props:log=>({open:true,anchor:el('button',{},'More'),selectedId:'a',items:[{id:'a',label:'Alpha'},{type:'separator',id:'s'},{type:'label',id:'l',text:'Group'},{id:'b',label:'Beta',danger:true,shortcut:{keys:['Ctrl','B']}}],
      onSelect:id=>log.push(id),onClose:()=>log.push('close')}),
    steps:[['select beta',async({query,dispatch})=>{dispatch(()=>[...document.querySelectorAll('button')].find(b=>b.textContent.includes('Beta')).click());}]]},
  ...blockCases,
  ...settingsCases,
];
