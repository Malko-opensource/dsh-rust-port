// ui2-core step 1: the `conversation.composer.bar` host regions. The ORIGINAL React InputBar
// (packages/client/ui-conversation/src/client/skeleton/InputBar.tsx @ 841f76d) depends on the Lexical DraftEditor,
// the InputHub keyboard, ContextMeter and the composer services, none of which the product carries; the product bar
// body is its own composer (SessionComposer). So the comparison is of the hosted regions only: the overlay anchor,
// the permission/plan modes, the left list and `.tools` visibility, `.standardControls` with the right list and the
// model seat, the activity seat and the trailing cluster's expansion, and the composer dock slot. The original renders
// with a stub keyboard (no editor) and the port is the registered entry component (ComposerBar.svelte); both get the
// same owner props, Session sources and probe occupants (ui2-core-kit.js). Each step logs the normalized regions.
import {afterEach,expect,it} from 'vitest';
import {both,fixed,normalize,observe,stableIds,store,translator} from './experimental-ui-kit.js';
import {slotFixture,recordResizeObservers} from './ui2-core-kit.js';
import {InputBar as Original} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/src/client/skeleton/InputBar.tsx';
import ComposerBar from '../../../app/src/composer/ComposerBar.svelte';
import {inputBarChildren} from '../../../app/src/client-modules/packages/client/ui-conversation/src/client/contract/slots.js';
import {en} from '../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts';
import {SessionInputShell as OriginalShell} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/src/client/input/facade.ts';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import {createConversationSession} from '../../../app/src/composer/conversation-session.js';

const MODULE='@deepseek-ai/dsh-client-ui-conversation';
// jsdom Ranges have no layout; the original's DOM test setup gives them empty rects.
Range.prototype.getBoundingClientRect??=function(){return {x:0,y:0,width:0,height:0,top:0,left:0,right:0,bottom:0,toJSON(){}};};
Range.prototype.getClientRects??=function(){return [];};
const t=translator(en);
let resize;
afterEach(()=>{resize?.restore();document.body.replaceChildren();});

const className=node=>[...node.classList].map(token=>token.replace(/^_(.+)_[0-9a-z]{5,6}$/,'$1'));
const byClass=(target,name)=>[...target.querySelectorAll('div')].find(node=>className(node).includes(name));
function regions(target) {
  const tree=node=>node ? stableIds(normalize(node)) : null;
  const tools=byClass(target,'tools'),trailing=byClass(target,'trailing');
  return {
    overlay:tree(target.querySelector('[data-composer-overlay]')),
    modes:tree(byClass(target,'modes')),
    left:tree(target.querySelector('[data-slot="conversation.input.left"]')),
    toolsHidden:tools?.hidden,
    standardControls:tree(byClass(target,'standardControls')),
    activity:tree(target.querySelector('[data-slot="conversation.input.activity"]')?.parentElement),
    trailing:trailing && className(trailing),
    dock:tree(target.querySelector('[data-slot="conversation.composer.dock"]')),
    dockSeat:Boolean(target.querySelector('[data-composer-dock]')),
  };
}
const capture=label=>[label,async({target,log})=>{log.push(regions(target));}];

function scenario({noSession=false,variant='composer',input={draft:'',attachmentIds:[],draftRev:0,phase:'plain',occurrences:[],queue:[]},
  owner={}}={}) {
  const sessionId=noSession?undefined:'s1';
  const fixture=slotFixture(MODULE,inputBarChildren,{
    'conversation.input.overlay':[{label:'notice'}],
    'conversation.input.permission':[{label:'permission',keys:['locked']}],
    'conversation.input.plan':[{label:'plan',keys:['locked']}],
    'conversation.input.left':[{label:'left'}],
    'conversation.input.right':[{label:'right'}],
    'conversation.input.model':[{label:'model',keys:['locked']}],
    'conversation.input.activity':[{label:'voice',keys:['locked']}],
    'conversation.composer.dock':[{label:'dock'}],
  });
  const props=(framework,log,React)=>{
    const kit=framework==='react'?fixture.react(React):fixture.svelte();
    const session=store({sessionId,running:false,pendingSubmissions:[],subagent:null,removed:false,openState:'open',promptError:null});
    const common={sessionId,variant,occurrence:'main',t,...kit,...owner,useSession:observe(session,framework,React),
      useInput:observe(store(input),framework,React),inputActions:{pruneAttachments(){}}};
    if(framework==='svelte') return common;
    return {...common,keyboard:{editor:null,bindFilePicker:()=>()=>{},submit(){},caretSpan(){}},
      registerFileIntake:()=>()=>{},useBusyEnter:fixed('queue'),useFileUploads:fixed({}),useNotices:fixed(null),useLexicon:fixed(new Map()),
      useMenuLauncher:fixed(undefined),useStopShortcut:fixed([]),useAccess:()=>true,useMobile:()=>false,
      useDocumentPortal:()=>({children})=>children,useProjection:(key,select)=>select?select(undefined):undefined};
  };
  return {props,context:fixture.context()};
}
// jsdom has no font loading set; the original control-row layout listens to it.
if(!document.fonts) Object.defineProperty(document,'fonts',{configurable:true,value:{addEventListener(){},removeEventListener(){}}});
async function compare(options,steps=[]) {
  resize=recordResizeObservers();
  const s=scenario(options);
  const [expected,actual]=await both(Original,ComposerBar,s.props,[capture('regions'),...steps],{svelte:{context:s.context}});
  const logs=records=>records.at(-1).log;
  expect(logs(actual)).toEqual(logs(expected));
  return logs(expected);
}

it('hosts every InputBar child region at its original position for a live Session',async()=>{
  const log=await compare({},[['activate',async({dispatch,query})=>dispatch(()=>query('[data-activate]').click())],capture('active')]);
  expect(log[0].overlay.children[0].attributes['data-slot']).toBe('conversation.input.overlay');
  expect(log[0].toolsHidden).toBe(false);
  expect(log[1].toolsHidden).toBe(true);
  expect(log[1].trailing).toContain('trailingActive');
  expect(JSON.stringify(log[1].activity)).toContain('activityExpanded');
});

it('locks the seats for a blocked or disabled bar and keeps the model seat live while blocked',async()=>{
  const blocked=await compare({owner:{blocked:{reason:'Choose a model'},placeholder:'Choose a model'}});
  expect(JSON.stringify(blocked[0].model ?? blocked[0].standardControls)).toContain('{\\"locked\\":false}');
  await compare({owner:{disabled:true,placeholder:'Pick a workspace'}});
});

it('drops the input-bound regions without input, the dock seat in the hero variant, and every Session region without a Session',async()=>{
  await compare({input:undefined});
  await compare({variant:'hero'});
  const none=await compare({noSession:true});
  expect(none[0].overlay).toBeNull();
});

// The editor surface and primary action under the bar's lock (InputBar.tsx:159-175, :379-438, :464-503): the original
// editor is a contenteditable (DraftEditor), the product's a textarea, so the comparison is of their accessible state
// (label, placeholder, disabled, Workspace-trigger popup) and of the primary button's disabled state.
function surface(target) {
  const scroll=byClass(target,'scroll');
  const editor=scroll.querySelector('[aria-label]');
  const card=target.querySelector('[data-composer-card]');
  const primary=[...target.querySelectorAll('button')].find(node=>className(node).includes('primary'));
  return {label:editor.getAttribute('aria-label'),
    placeholder:editor.getAttribute('data-placeholder') ?? editor.getAttribute('placeholder'),
    disabled:editor.getAttribute('aria-disabled')==='true',
    haspopup:editor.getAttribute('aria-haspopup'),expanded:editor.getAttribute('aria-expanded'),
    trigger:className(card).includes('cardWorkspaceTrigger'),primaryDisabled:primary.disabled};
}
const captureSurface=label=>[label,async({target,log})=>{log.push(surface(target));}];
async function compareSurface(options) {
  resize=recordResizeObservers();
  const s=scenario(options);
  const [expected,actual]=await both(Original,ComposerBar,s.props,[captureSurface('surface')],{svelte:{context:s.context}});
  expect(actual.at(-1).log).toEqual(expected.at(-1).log);
  return expected.at(-1).log[0];
}

it('locks the editor and the primary action like the original, and makes the inert bar the Workspace trigger',async()=>{
  expect(await compareSurface({})).toMatchObject({disabled:false,trigger:false,placeholder:en['placeholder.default']});
  expect(await compareSurface({owner:{blocked:{reason:'Choose a model'},placeholder:'Choose a model'}}))
    .toMatchObject({disabled:true,placeholder:'Choose a model',primaryDisabled:true});
  await compareSurface({input:undefined});
  const trigger=await compareSurface({owner:{disabled:true,placeholder:en['placeholder.workspace'],workspacePickerOpen:false,onRequestWorkspace(){}}});
  expect(trigger).toMatchObject({trigger:true,disabled:false,haspopup:'menu',expanded:'false',label:en['hero.chooseWorkspace']});
});

// The editor surface itself (DraftEditor.tsx / ComposerContentEditable.tsx / DecoratorPortals.tsx and the chip faces):
// the original InputBar over the original input shell, the product bar over the product's port of that shell, the
// same document in both (text, a reference chip, a command chip), compared as normalized DOM of the scrollport.
const REFERENCE={source:'reference',ref:'@x.md',offset:4,length:5,label:'x.md',appearance:'file',clipboardText:'@x.md'};
const CLAIM={name:'deploy',token:'/deploy ',submit:async()=>({kind:'success'})};
const shellDeps={defaultSink:async()=>({kind:'success'}),commandAttachments:{serialize:async()=>[],release(){},unsupportedNotice:token=>token}};
async function compareEditor(write) {
  resize=recordResizeObservers();
  // Each case starts from an unsaved Session draft (the product shell restores the persisted draft, hub.ts:235).
  localStorage.clear();
  const original=new OriginalShell(shellDeps);
  // The hub seeds every shell with the Session's saved draft before anything else (hub.ts:235), as the product does.
  original.setDraft({text:'',references:[]});
  write(original);
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),prompt:()=>new Promise(()=>{})});
  const shared=createConversationSession({sessionId:'s1',draft:pool.forSession('s1'),composer:{language:'en'}});
  const unpublish=shared.publish();
  write(shared.keyboard);
  try {
    const s=scenario({});
    const props=(framework,log,React)=>{
      const base=s.props(framework,log,React);
      if(framework==='svelte') return {...base,useInput:observe(shared.keyboard.state,framework,React),inputActions:shared.inputActions};
      return {...base,keyboard:original,useInput:observe(original.state,framework,React)};
    };
    // The placeholder's chain host element comes from the test kit's slot fixtures (React vs Svelte); its text is compared.
    const scroll=target=>{
      const clone=byClass(target,'scroll').cloneNode(true);
      const placeholder=clone.querySelector('[data-composer-placeholder]');
      if(placeholder) placeholder.replaceChildren(placeholder.textContent);
      return stableIds(normalize(clone));
    };
    const [expected,actual]=await both(Original,ComposerBar,props,[['editor',async({target,log})=>{log.push(scroll(target));}]],
      {svelte:{context:s.context}});
    if(process.env.EDITOR_DEBUG) console.log(JSON.stringify({expected:expected.at(-1).log,actual:actual.at(-1).log}));
    expect(actual.at(-1).log).toEqual(expected.at(-1).log);
    return expected.at(-1).log[0];
  } finally {unpublish();pool.dispose();original.dispose();}
}

it('renders the editor surface like the original: paragraphs, the reference chip and the command chip',async()=>{
  const references=await compareEditor(shell=>shell.setDraft({text:'see @x.md please',references:[REFERENCE]}));
  expect(JSON.stringify(references)).toContain('x.md');
  const command=await compareEditor(shell=>{
    shell.setDraft('/deploy fix');
    expect(shell.beginCommand(CLAIM,{start:0,end:7,draftRev:shell.snapshot.draftRev})).toBe(true);
  });
  expect(JSON.stringify(command)).toContain('/deploy');
  // The empty editor shows the placeholder through the Session's placeholder chain (its fallback here).
  const empty=await compareEditor(shell=>shell.setDraft(''));
  expect(JSON.stringify(empty)).toContain(en['placeholder.default']);
});
