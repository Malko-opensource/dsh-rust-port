// Parity cases for the settings form, its fields, InlineEditor and DetailDocument; same shape as primitives-parity-cases.js.
import {el,click,key,port} from './primitives-parity-helpers.js';
// Warm the first transform of the originals (fields.tsx pulls in the icon set) during collection, so the 5s
// per-test timeout of the harness measures rendering rather than Vite's first compile.
import '../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/settings-form/fields.tsx';
import '../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/settings-form/SettingsForm.tsx';
import '../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/InlineEditor.tsx';
import '../../app/src/primitives/SettingsValueField.svelte';
import '../../app/src/primitives/SettingsSecretField.svelte';
import '../../app/src/primitives/SettingsForm.svelte';
import '../../app/src/primitives/InlineEditor.svelte';

const formLabels={unavailable:'Not served',readOnly:'Read only',saveFailed:'Save failed',save:'Save',saving:'Saving'};
const shell=extra=>({available:true,writable:true,dirty:true,invalid:false,saving:false,failed:false,...extra});
// Types into a controlled input/textarea the way a user does: set the native value, then fire input.
const type=(selector,text)=>async({query,dispatch})=>{
  const input=query(selector);
  const proto=Object.getPrototypeOf(input);
  dispatch(()=>{
    Object.getOwnPropertyDescriptor(proto,'value').set.call(input,text);
    input.dispatchEvent(new Event('input',{bubbles:true}));
  });
};
const valueOf=selector=>async({query,log})=>{log.push('value:'+query(selector).value);};

const fieldBase=log=>({id:'limit',label:'Limit',hint:'Max turns',text:'12',overridden:false,invalid:false,overriddenLabel:'Custom',
  resetLabel:'Reset',invalidLabel:'Not a number',disabled:false,onEdit:t=>log.push('edit:'+t),onReset:()=>log.push('reset')});

const markdownLabels={code:{copyLabel:'Copy',copiedLabel:'Copied',toolbarLabels:{codeLabel:'Code',wrapLabel:'Wrap',unwrapLabel:'Unwrap'}},footnotes:'Footnotes'};
const docLabels={title:'Details',loading:'Loading',retry:'Retry',markdown:markdownLabels};

export const settingsCases=[
  // SettingsForm
  ...[
    ['unavailable',{available:false}],
    ['clean writable',{dirty:false}],
    ['dirty',{}],
    ['read-only failed',{writable:false,failed:true}],
    ['saving',{saving:true}],
    ['invalid',{invalid:true}],
  ].map(([label,extra])=>({name:'SettingsForm '+label,original:'settings-form/SettingsForm.tsx',port:port('SettingsForm'),
    props:log=>({labels:formLabels,state:shell(extra),onSave:()=>log.push('save'),onDiscard:()=>log.push('discard'),
      children:el('div',{className:'controls'},'fields')}),
    steps:[...(extra.available===false?[]:[['save click',click('button')]]),
      ['state change',async({update})=>{update({state:shell({...extra,saving:true})});}]]})),
  // SettingsValueField
  ...[
    ['plain',{}],
    ['overridden numeric placeholder',{overridden:true,numeric:true,placeholder:'auto',text:''}],
    ['invalid disabled',{invalid:true,overridden:true,disabled:true}],
    ['no hint',{hint:undefined}],
    ['help',{help:{label:'Rules',content:el('ul',{},el('li',{},'whole numbers'))}}],
  ].map(([label,extra])=>({name:'SettingsValueField '+label,original:'settings-form/fields.tsx',export:'SettingsValueField',
    port:port('SettingsValueField'),props:log=>({...fieldBase(log),...extra}),
    steps:[
      ['type (refused edit restores text)',type('input','13')],['read value',valueOf('input')],
      ...(extra.help?[['open help',click('button[aria-controls]')],['close help',click('button[aria-controls]')]]:[]),
      ...(extra.overridden&&!extra.disabled?[['reset',click('button:not([aria-controls])')]]:[]),
      ['owner accepts',async({update})=>{update({text:'40',overridden:true});}],
    ]})),
  // SettingsSecretField
  ...[['configured',true],['missing',false]].map(([label,configured])=>({name:'SettingsSecretField '+label,
    original:'settings-form/fields.tsx',export:'SettingsSecretField',port:port('SettingsSecretField'),
    props:log=>({id:'key',label:'API key',hint:'Stored securely',text:'',disabled:!configured,configured,stateLabel:configured?'Set':'Not set',
      onEdit:t=>log.push('edit:'+t)}),
    steps:[['type',type('input','sk-1')],['read value',valueOf('input')],['owner accepts',async({update})=>{update({text:'sk-1'});}]]})),
  // InlineEditor
  {name:'InlineEditor keys',original:'InlineEditor.tsx',port:port('InlineEditor'),
    // jsdom has no ResizeObserver; both editors observe their own width. Installed per run, removed by the last step.
    props:log=>(globalThis.ResizeObserver??=class{observe(){} disconnect(){}},{value:'draft',label:'Edit goal',className:'place',onChange:v=>log.push('change:'+v),onSave:()=>log.push('save'),onCancel:()=>log.push('cancel')}),
    steps:[
      ['focused',async({query,log})=>{log.push('focused:'+(document.activeElement===query('textarea')));}],
      ['type',type('textarea','draft 2')],['read value',valueOf('textarea')],
      ['enter',key('textarea','Enter')],['shift enter',key('textarea','Enter',{shiftKey:true})],
      ['composing enter',key('textarea','Enter',{isComposing:true})],['legacy ime enter',key('textarea','Enter',{keyCode:229})],
      ['escape',key('textarea','Escape')],['other',key('textarea','a')],
      ['owner value',async({update})=>{update({value:'line 1\nline 2'});}],['read new value',valueOf('textarea')],
      ['height style',async({query,log})=>{log.push('height:'+query('textarea').style.height);delete globalThis.ResizeObserver;}],
    ]},
  // DetailDocument
  ...[
    ['loading then none',{status:'loading'},{status:'none'}],
    ['error',{status:'error',message:'Could not read'},{status:'loading'}],
    ['found',{status:'found',markdown:'# Title\n\nSome *text* with `code`.\n\n- one\n- two\n'},{status:'error',message:'x'}],
  ].map(([label,state,next])=>({name:'DetailDocument '+label,original:'DetailDocument.tsx',port:port('DetailDocument'),
    props:log=>({state,labels:docLabels,onRetry:()=>log.push('retry')}),
    steps:[...(state.status==='error'?[['retry',click('button')]]:[]),['next state',async({update})=>{update({state:next});}]]})),
];
