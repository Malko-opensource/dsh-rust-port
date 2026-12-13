// Parity: original ui-approval ApprovalCard (React, packages/client/ui-approval/src/client/ApprovalCard.tsx) vs the
// Svelte port in app/src/approval. Replays the card cases of ui-approval.client.spec.tsx as DOM
// snapshots (portaled risk details included), then answers a cua application question end to end: the original
// ApplicationApproval with the original card vs the port's ApplicationApproval whose FactoryOutlet renders the ported
// card from a registered `conversation.approval.card` definition, clicking the real buttons and reading the answer the
// pending question receives over its existing waterfall channel.
import {afterEach,expect,it} from 'vitest';
import {both,click,keydown,run,translator,ORIGINAL} from './experimental-ui-kit.js';
import {childSlots} from './parity.js';
import {ApprovalCard as OApprovalCard} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-approval/src/client/ApprovalCard.tsx';
import {ApplicationApproval as OApplicationApproval,selectApplicationApproval} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/cua/src/client/ApplicationApproval.tsx';
import {PendingQuestion,createWaterfallRequest} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-user-questions/src/client/contract/slots.ts';
import {en} from '../../../app/src/ported/packages/client/ui-approval/src/client/locales.ts';
import {en as cuaEn} from '../../../app/src/ported/packages/experimental/cua/src/client/locales.ts';
import ApprovalCard from '../../../app/src/approval/ApprovalCard.svelte';
import {registerApprovalCard,registerApprovalLocale,NS} from '../../../app/src/approval/index.js';
import ApplicationApproval from '../../../app/src/experimental/cua/ApplicationApproval.svelte';
import DocumentPortal from '../../../app/src/primitives/DocumentPortal.svelte';
import {boundRenderFactorySlot} from '../../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../../app/src/slot-elements.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/client/index.ts';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {createDocumentPortal} from '../../../app/src/renderer-host.js';

const {createPortal}=(await import(/* @vite-ignore */ORIGINAL+'packages/client/ui-primitives/node_modules/react-dom/index.js')).default;
afterEach(()=>{document.body.replaceChildren();});

/**
 * The kit renames generated ids only in id-reference attributes; the CSS anchor names in `style` (this card's
 * `--dsh-approval-warning-<id>` and MenuSurface's `--dsh-menu-<id>`) carry generated ids too (React `_r_<n>_`, Svelte
 * `c<n>`). Those tokens are renamed per record by first-seen order, so an anchor-name and its position-anchor must still
 * name the same token; everything else in the style is compared as written. The product's DocumentPortal also leaves
 * an empty <template> source marker where the portal is opened (React's createPortal leaves nothing): those empty
 * markers are dropped; `styleIds.templates` counts them for the last call.
 */
const styleToken=/_r_[0-9a-z]+_|\bc\d+\b/g;
function styleIds(records) {
  styleIds.templates=0;
  const marker=node=>node?.tag==='template'&&Object.keys(node.attributes).length===0&&node.children.length===0&&++styleIds.templates>0;
  return records.map(record=>{
    const seen=new Map();
    const walk=node=>{
      if(typeof node==='string'||!node) return node;
      if(Array.isArray(node)) return node.map(walk);
      if(node.tag) {
        const attributes={...node.attributes};
        if(attributes.style!==undefined) attributes.style=attributes.style.replace(styleToken,token=>{
          if(!seen.has(token)) seen.set(token,'<style-id'+seen.size+'>');return seen.get(token);});
        return {...node,attributes,children:node.children.filter(child=>!marker(child)).map(walk)};
      }
      return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
    };
    return {...record,root:walk(record.root),portals:walk(record.portals)};
  });
}
let templates;
const bothIds=async(...args)=>{const [e,a]=await both(...args);const expected=styleIds(e);const reactTemplates=styleIds.templates;
  const actual=styleIds(a);templates=[reactTemplates,styleIds.templates];return [expected,actual];};

const t=translator(en);
// The original document portal (useDocumentPortal owners): a display:contents wrapper portaled to <body>.
let ReactPortal;
const portalFor=React=>ReactPortal??=({children})=>createPortal(React.createElement('div',{'data-document-portal':'',style:{display:'contents'}},children),document.body);
const useDocumentPortal=(framework,React)=>framework==='react'?()=>portalFor(React):()=>DocumentPortal;

/** Card props per framework; the answers log their name and settle as `outcome` says (resolve / reject / pending). */
function cardBench({input={},outcome='resolve',canAnswer=()=>true}={}) {
  const kit=childSlots('@deepseek-ai/dsh-client-ui-approval',{'conversation.approval.detail':{kind:'single',entries:['detail-probe']}});
  const owners=[];
  const pending={};
  const props=(framework,log,React)=>{
    const settle=name=>()=>{log.push([name]);
      if(outcome==='reject') return Promise.reject(new Error('answer failed'));
      if(outcome==='pending') return new Promise((resolve,reject)=>{pending[framework]={resolve,reject};});
      return Promise.resolve();};
    return {requestKey:'request-1',title:'Run command?',allowLabel:undefined,canAnswer,t,
      onAllow:settle('allow'),onReject:settle('reject'),onAlways:settle('always'),
      renderSlot:kit.renderSlot(framework,React,owners),useDocumentPortal:useDocumentPortal(framework,React),...input};
  };
  return {props,owners,pending,svelte:{context:kit.context}};
}
const byText=(value,selector='button')=>async({queryAll,dispatch})=>{
  const node=queryAll(selector).find(n=>n.textContent===value);if(!node)throw Error('no '+selector+' '+value);dispatch(()=>node.click());};
const busy=records=>records.map(r=>r.root[0]?.attributes?.['aria-busy']);

it('ApprovalCard: minimal and full presentations render the same',async()=>{
  const minimal={onAlways:undefined};
  const full={subject:{name:'Calculator',icon:'data:image/png;base64,aWNvbg=='},description:'Scope of the request',callId:'call-7',
    allowLabel:'Allow for this task',warning:{label:'Risks',title:'Before you allow',detail:'First paragraph.\n\nSecond paragraph.'}};
  for(const input of [minimal,{subject:{name:'No icon'}},full]) {
    const b=cardBench({input});
    const [e,a]=await bothIds(OApprovalCard,ApprovalCard,b.props,[],{svelte:b.svelte});
    expect(a).toEqual(e);
  }
  const b=cardBench({input:full});
  await bothIds(OApprovalCard,ApprovalCard,b.props,[],{svelte:b.svelte});
  expect(b.owners).toEqual([['conversation.approval.detail',['callId']],['conversation.approval.detail',['callId']]]);
});

for(const [label,name] of [[en.reject,'reject'],[en.allowOnce,'allow'],[en.allowAlways,'always']])
  it(`ApprovalCard: the ${name} button answers once and locks every action while the answer is pending`,async()=>{
    const b=cardBench({outcome:'pending'});
    const [e,a]=await bothIds(OApprovalCard,ApprovalCard,b.props,[['click',byText(label)],['again',byText(label)],
      ['other',byText(en.allowAlways)],['keyboard',keydown('[role="group"]','Enter')]],{svelte:b.svelte});
    expect(a).toEqual(e);
    expect(e.at(-1).log).toEqual([[name]]);
    expect(busy(e)).toEqual(['false','true','true','true','true']);
  });

it('ApprovalCard: a failed answer re-enables the actions; an unanswerable request ignores clicks',async()=>{
  const failed=cardBench({outcome:'reject'});
  const [e,a]=await bothIds(OApprovalCard,ApprovalCard,failed.props,[['allow',byText(en.allowOnce)],['retry',byText(en.reject)]],{svelte:failed.svelte});
  expect(a).toEqual(e);
  expect(e.at(-1).log).toEqual([['allow'],['reject']]);
  expect(busy(e)).toEqual(['false','false','false']);
  const closed=cardBench({canAnswer:()=>false});
  const [e2,a2]=await bothIds(OApprovalCard,ApprovalCard,closed.props,[['allow',byText(en.allowOnce)]],{svelte:closed.svelte});
  expect(a2).toEqual(e2);
  expect(e2.at(-1).log).toEqual([]);
});

it('ApprovalCard: Enter allows and Escape rejects from the card; buttons, modifiers, repeats and IME keys do not',async()=>{
  const focusBody=['focus',async({query,dispatch})=>dispatch(()=>query('[role="group"]').focus())];
  for(const [steps,expected] of [
    [[focusBody,['enter',keydown('[role="group"]','Enter')]],[['allow']]],
    [[focusBody,['escape',keydown('[role="group"]','Escape')]],[['reject']]],
    [[['focus button',async({queryAll,dispatch})=>dispatch(()=>queryAll('button').at(-1).focus())],['enter on button',keydown('button:last-child','Enter')]],[]],
    [[focusBody,['shift',keydown('[role="group"]','Enter',{shiftKey:true})],['repeat',keydown('[role="group"]','Enter',{repeat:true})],
      ['ime',keydown('[role="group"]','Enter',{keyCode:229})],['composing',keydown('[role="group"]','Enter',{isComposing:true})]],[]],
    [[['unfocused',keydown('[role="group"]','Enter')]],[]],
  ]) {
    const b=cardBench({outcome:'pending'});
    const [e,a]=await bothIds(OApprovalCard,ApprovalCard,b.props,steps,{svelte:b.svelte});
    expect(a).toEqual(e);
    expect(e.at(-1).log).toEqual(expected);
  }
});

it('ApprovalCard: a new request key resets the flow',async()=>{
  const b=cardBench({outcome:'pending'});
  const [e,a]=await bothIds(OApprovalCard,ApprovalCard,b.props,[['allow',byText(en.allowOnce)],
    ['next request',async({update,dispatch})=>{dispatch(()=>update({requestKey:'request-2',title:'Next?'}));}]],{svelte:b.svelte});
  expect(a).toEqual(e);
  expect(busy(e)).toEqual(['false','true','false']);
});

it('ApprovalCard: risk details open from the warning tag and close on Escape or an outside press without answering',async()=>{
  const b=cardBench({input:{warning:{label:'Risks',title:'Before you allow',detail:'One.\n\nTwo.'}}});
  const trigger='button[aria-haspopup="dialog"]';
  const [e,a]=await bothIds(OApprovalCard,ApprovalCard,b.props,[['open',click(trigger)],['escape',keydown(trigger,'Escape')],
    ['reopen',click(trigger)],['outside',async({dispatch})=>dispatch(()=>document.body.dispatchEvent(new Event('pointerdown',{bubbles:true})))]],{svelte:b.svelte});
  expect(a).toEqual(e);
  expect(e.map(r=>r.portals.length)).toEqual([0,2,0,2,0]); // the document portal and the menu backing layer
  expect(templates).toEqual([0,2]);
  expect(e.at(-1).log).toEqual([]);
});

it('ApprovalCard: duplicate risk paragraphs render twice, as in the original',async()=>{
  const b=cardBench({input:{warning:{label:'Risks',title:'Before you allow',detail:'Same.\n\nSame.\n\nOther.'}}});
  const [e,a]=await bothIds(OApprovalCard,ApprovalCard,b.props,[['open',click('button[aria-haspopup="dialog"]')]],{svelte:b.svelte});
  expect(a).toEqual(e);
  expect(JSON.stringify(a.at(-1).portals).match(/"Same\."/g)).toHaveLength(2);
});

it('ApprovalCard: the risk title id is allocated by the warning owner and survives closing and reopening',async()=>{
  const b=cardBench({input:{warning:{label:'Risks',title:'Before you allow',detail:'One.'}}});
  const ids={react:[],svelte:[]};
  const trigger='button[aria-haspopup="dialog"]';
  const title=['title',async({framework,query})=>{const dialog=query('[role="dialog"]');
    ids[framework].push([dialog.getAttribute('aria-labelledby'),dialog.querySelector('h3').id,dialog.id,query(trigger).getAttribute('aria-controls')]);}];
  const [e,a]=await bothIds(OApprovalCard,ApprovalCard,b.props,[['open',click(trigger)],title,['close',keydown(trigger,'Escape')],
    ['reopen',click(trigger)],['title again',title[1]]],{svelte:b.svelte});
  expect(a).toEqual(e);
  for(const framework of ['react','svelte']) {
    const [first,second]=ids[framework];
    expect(second).toEqual(first);
    expect(first[0]).toBe(first[1]);
    expect(first[2]).toBe(first[3]);
    expect(first[0]).not.toBe(first[2]);
  }
});

it('registerApprovalCard / registerApprovalLocale carry the original ui-approval registration (index.ts:80, 93-96)',()=>{
  const calls=[];
  const ctx={slots:{registerFactory:(options,component)=>{calls.push(['registerFactory',options,component]);return ()=>{};}},
    effect:(fn,label)=>{calls.push(['effect',label]);return fn();},locale:{register:(ns,dicts)=>{calls.push(['locale',ns,Object.keys(dicts).sort()]);return ()=>{};}}};
  registerApprovalLocale(ctx);
  registerApprovalCard(ctx);
  expect(NS).toBe('approval');
  expect(calls).toEqual([['effect','ui-approval: dictionaries'],['locale','approval',['de','en','es','fr','ja','pt','ru','zh']],
    ['registerFactory',{name:'conversation.approval.card',scope:'session',locale:'approval',
      children:{'conversation.approval.detail':{kind:'single',scope:'session'}}},ApprovalCard]]);
});

// End to end over the cua answer channel. The Svelte side runs the product's real slot system: a SlotRegistry with the
// product locale and a live `session` scope binding, into which a ui-approval plugin (a cordis plugin whose Loader entry
// names the ui-approval package) calls registerApprovalLocale(ctx) and registerApprovalCard(ctx). The port's
// ApplicationApproval then renders the registered session-scoped definition through boundRenderFactorySlot and
// FactoryOutlet, which supply t (the `approval` locale seat), renderSlot and useDocumentPortal themselves. The React
// side stands in for the original dispatcher's factory anchor around the original card.
const MODULE='@deepseek-ai/dsh-client-ui-approval';
async function cardHost() {
  const ctx=new Context();
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  const binding={key:'s1',ctx:new Context(),props:{},hooks:{},keyedHooks:{}};
  // renderArea as in the original ui-renderer specs (hoc-slots.client.spec.tsx:43): the area renders its children.
  slots.installScope('session',{current:createSnapshotStore(binding),bindingSource:()=>createSnapshotStore(binding),
    renderArea:(_binding,{children})=>children});
  slots.provideRoot({props:{useDocumentPortal:()=>createDocumentPortal(document)},hooks:{},keyedHooks:{}});
  const registered=[];
  ctx.plugin({name:MODULE,inject:['slots','locale'],apply(plugin){
    // The Loader names a plugin's module through its fiber entry; the registry reads it as the definition's module.
    plugin.fiber.entry={options:{name:MODULE+'/client'}};
    registerApprovalLocale(plugin);
    registered.push(registerApprovalCard(plugin));
  }});
  for(let i=0;i<10&&slots.hostFace().factoryOf('conversation.approval.card')===undefined;i++) await new Promise(r=>setTimeout(r));
  const host=slots.hostFace();
  return {host,binding,ctx,render:boundRenderFactorySlot({module:'@deepseek-ai/dsh-cua',children:{}}),
    context:()=>new Map([[slotEnvironment,{host,binding}]])};
}
async function cuaQuestion(item) {
  const svelteHost=await cardHost();
  const answers={};
  const props=(framework,log,React)=>{
    const pending=new PendingQuestion('s1',[item]);
    const request=createWaterfallRequest(undefined,undefined,()=>{});
    pending.attachWaterfall(request.channel);
    request.result.then(result=>{answers[framework]=result;log.push(['answer',result]);},error=>log.push(['failed',String(error)]));
    const renderFactorySlot=framework==='svelte'?svelteHost.render:(name,input)=>React.createElement('div',
      {'data-plugin':MODULE,'data-slot-factory':name,style:{display:'contents'}},
      React.createElement(OApprovalCard,{...input,t,renderSlot:()=>null,useDocumentPortal:()=>portalFor(React)}));
    return {matched:selectApplicationApproval(pending),t:translator(cuaEn),resolveText:text=>text.en,renderFactorySlot};
  };
  return {props,answers,host:svelteHost.host,svelte:{context:svelteHost.context}};
}
const requestKeys=records=>JSON.parse(JSON.stringify(records).replace(/question:[0-9a-f]+:\d+/g,'question:KEY'));

for(const [button,option] of [['Task','task-value'],[en.reject,'deny-value'],[en.allowAlways,'saved-value']])
  it(`cua ApplicationApproval + ApprovalCard: clicking "${button}" answers the pending question with ${option}`,async()=>{
    const q=await cuaQuestion({id:'cua-app-access',question:'Allow Calculator?',detail:'For this task',
      intent:{kind:'approval',approve:'task-value',reject:'deny-value',always:'saved-value',subject:{name:'Calculator'},
        display:{question:{en:'Allow Calculator?'},detail:{en:'For this task'},approve:{en:'Task'}}}});
    const [e,a]=(await bothIds(OApplicationApproval,ApplicationApproval,q.props,[['click',byText(button)],['again',byText(button)]],{svelte:q.svelte})).map(requestKeys);
    expect(a).toEqual(e);
    expect(q.host.factoryOf('conversation.approval.card')).toMatchObject({scope:'session',locale:'approval',module:MODULE,component:ApprovalCard});
    expect(a[0].root[0].attributes).toMatchObject({'data-plugin':MODULE,'data-slot-factory':'conversation.approval.card'});
    expect(a[0].root[0].children[0].attributes['data-approval-key']).toBe('question:KEY');
    expect(q.answers.svelte).toEqual(q.answers.react);
    expect(q.answers.svelte).toEqual({answers:[{id:'cua-app-access',selected:[option]}]});
    expect(e.at(-1).log.filter(x=>x[0]==='answer')).toHaveLength(1);
  });
