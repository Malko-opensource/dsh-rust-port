// The composer's input shell (app/src/composer/input/, the port of input/facade.ts and its Lexical editor) on the real
// product hosts (message-feedback/registration-bench.js with a draft-pool draft): the input-trigger, commands and
// reference plugins installed after the composer. The shell's own behaviour (claims, chips, undo, keymap, IME,
// serialization, release) is the original's and is replayed by ui2-core/editor-replay.config.mts; these tests check the
// product wiring around it: the scoped verbs reach the shell, the plugins' picks land as chips, submissions go through
// the draft pool's transport and attachments, and a binding's end releases its attempt.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {get} from 'svelte/store';
import {en} from '../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {bench,roots,tick} from './message-feedback/registration-bench.js';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import {createConversationSession,releaseDraftInput} from '../../../app/src/composer/conversation-session.js';
import {composerInput,pressIn,textOf,typeIn} from './ui2-core-composer.js';
import {mountComponent} from '../mount.svelte.js';
import KeyboardProbe from './ui2-core-keyboard-probe.svelte';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as commands from '../../../app/src/commands/index.js';
import * as reference from '../../../app/src/reference/index.js';
import * as contextMenu from '../../../app/src/context-menu/index.js';
import {fileAddressFor} from '../../../app/src/ported/packages/util/workspace-path/src/index.ts';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const COMMANDS='@deepseek-ai/dsh-client-ui-commands';
const REFERENCE='@deepseek-ai/dsh-client-ui-reference';
const MENU='@deepseek-ai/dsh-client-ui-context-menu';
const cleanups=[];
beforeEach(()=>{stubBrowserApis(vi);Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{localStorage.clear();for(const cleanup of cleanups.splice(0).reverse()) await cleanup();vi.unstubAllGlobals();
  document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const ok=value=>({ok:true,value});

async function claims({catalog=[{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}],execute,withReference=false,
  opened=[],uploads,list,composer}={}) {
  const prompts=[],executed=[];
  const pool=createDraftPool({uploads:()=>uploads,cancel:async()=>({ok:true}),
    prompt:async request=>{prompts.push(request);return {ok:true,value:{accepted:true}};}});
  cleanups.push(()=>pool.dispose());
  const draft=pool.forSession('s1');
  const commandsRemote={list:list ?? (async()=>ok(catalog)),
    execute:async(sessionId,line,attachments)=>{executed.push([sessionId,line,attachments]);
      return execute?.(line) ?? ok({commandId:'c1',result:{kind:'success'}});}};
  const plugins=[[inputTrigger,TRIGGER],[commands,COMMANDS]];
  if(withReference) plugins.push([contextMenu,MENU],[reference,REFERENCE]);
  const b=await bench({plugins,draft,composer,remote:{commands:commandsRemote,
    fileReferences:{list:async()=>ok([{path:'docs/a.md',kind:'file'}])},sessionReferenceResolver:{candidates:async()=>ok([])},
    workspaceFiles:{stat:async()=>ok({kind:'file'})}},
    extra:ctx=>{ctx.provide('shortcuts',{register:()=>()=>{},bind:()=>()=>{}});
      ctx.provide('sidebarRight',{openResource:address=>{opened.push(address);}});}});
  cleanups.push(b.dispose);
  return {...b,draft,pool,prompts,executed,opened};
}
const input=()=>composerInput();
const type=text=>typeIn(input(),text);
const key=(name,init={})=>pressIn(input(),name,init);
const options=()=>[...document.querySelectorAll('[data-trigger-menu] [role="option"]')];
const pick=async label=>{
  await vi.waitFor(()=>expect(options().some(option=>option.textContent.startsWith(label))).toBe(true));
  options().find(option=>option.textContent.startsWith(label)).dispatchEvent(new MouseEvent('mousedown',{bubbles:true,cancelable:true}));
  await tick();
};
const state=b=>b.ctx.conversation.input.for(b.binding.ctx).state.getSnapshot();
const gated=catalog=>{let release;const gate=new Promise(done=>{release=done;});
  return {release,list:async()=>{await gate;return ok(catalog);}};};
// jsdom Ranges have no layout; the original's DOM test setup gives them empty rects.
Range.prototype.getBoundingClientRect??=function(){return {x:0,y:0,width:0,height:0,top:0,left:0,right:0,bottom:0,toJSON(){}};};
Range.prototype.getClientRects??=function(){return [];};

it('a picked command becomes the command chip; Enter runs the claim with the text after it and sends no prompt',async()=>{
  const b=await claims();
  type('/');
  await pick('deploy');
  expect(state(b)).toMatchObject({phase:'claimed',claim:{name:'deploy',token:'/deploy ',hint:'<target>'}});
  expect(input().querySelector('[data-lexical-decorator]')?.textContent).toBe('/deploy');
  b.shared.keyboard.actions.insertText('prod',b.shared.keyboard.actions.captureInsertion());
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toEqual([['s1','/deploy prod',[]]]));
  expect(b.prompts).toEqual([]);
  await tick();
  expect(state(b)).toMatchObject({phase:'plain',draft:''});
});

it('an unclaimed / line is adjudicated on Enter: a known command runs as a claim, an unknown one is an ordinary prompt',async()=>{
  const b=await claims();
  type('/deploy staging');
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toEqual([['s1','/deploy staging',[]]]));
  expect(b.prompts).toEqual([]);
  type('/nope hi');
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content).toEqual([{type:'text',text:'/nope hi'}]);
});

it('a refused picked command keeps its chip and arguments and shows the error',async()=>{
  const b=await claims({execute:()=>({ok:false,error:{code:'x',message:'refused'}})});
  type('/');
  await pick('deploy');
  b.shared.keyboard.actions.insertText('y',b.shared.keyboard.actions.captureInsertion());
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toHaveLength(1));
  await tick();
  expect(state(b)).toMatchObject({phase:'claimed',draft:'/deploy y'});
  expect(b.shared.notice.getSnapshot()).toMatchObject({level:'error'});
  expect(b.shared.notice.getSnapshot().text).toContain('refused');
});

it('an @ file pick inserts the reference chip; Enter sends its model form; a click on the chip opens the file',async()=>{
  const b=await claims({withReference:true});
  b.sessions.sessions.list.update(draft=>{draft.byId.s1={...draft.byId.s1,cwd:'/workspace'};});
  type('see @');
  await pick('a.md');
  expect(state(b).occurrences).toMatchObject([{source:'reference',ref:'@/workspace/docs/a.md',appearance:'file'}]);
  const chip=input().querySelector('[data-lexical-decorator]');
  expect(chip.textContent).toContain('a.md');
  flushSync(()=>chip.dispatchEvent(new MouseEvent('click',{bubbles:true,button:0,detail:1})));
  expect(b.opened).toEqual([fileAddressFor('s1','/workspace','/workspace/docs/a.md')]);
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content.at(-1).text).toBe('see @/workspace/docs/a.md');
});

it('a click on a known /skill spelling in the draft routes to its owner (text-ref activation, reference-activation.ts)',async()=>{
  const b=await claims();
  const openedRefs=[];
  b.ctx.effect(()=>b.ctx.inputTriggers.registerSource({trigger:'/',name:'skillprobe',order:2,
    candidates:async()=>[],lexicon:()=>['dsh-x'],subscribeLexicon:()=>()=>{},
    onPick:()=>undefined,openReference:(_session,reference)=>{openedRefs.push(reference.ref);return true;}}));
  b.shared.keyboard.refreshLexiconSubscription?.();
  await tick();
  type('run /dsh-x now');
  await tick();
  const token=input().querySelector('[data-composer-text-ref]');
  expect(token?.textContent).toBe('/dsh-x');
  flushSync(()=>token.dispatchEvent(new MouseEvent('click',{bubbles:true,button:0,detail:1})));
  expect(openedRefs).toEqual(['/dsh-x']);
});

it('a command that accepts attachments receives the captured ones serialized (images as bytes) and releases them on success',async()=>{
  const uploads={uploadImage:async()=>({ok:true,value:{receiptId:'stage'}}),upload:async()=>({ok:true,value:{receiptId:'rc-1'}})};
  const b=await claims({uploads,catalog:[{name:'deploy',description:'Deploy it',input:{hint:'<target>',attachments:true}}]});
  type('/');
  await pick('deploy');
  b.draft.add([new File([new Uint8Array([137,80,78,71])],'shot.png',{type:'image/png'}),new File(['x'],'notes.txt',{type:'text/plain'})]);
  await vi.waitFor(()=>expect(Object.values(get(b.draft).uploads).every(upload=>upload.status==='ready')).toBe(true));
  expect(state(b).attachmentIds).toHaveLength(2);
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toHaveLength(1));
  expect(b.executed[0][2]).toEqual([{type:'image',mediaType:'image/png',data:'iVBORw==',name:'shot.png'},{type:'file',receiptId:'rc-1'}]);
  await tick();
  expect(get(b.draft).attachments).toEqual([]);
  expect(state(b).attachmentIds).toEqual([]);
  expect(b.prompts).toEqual([]);
});

it('a send refused for an unfinished upload reports it and keeps the draft and its file (service.ts:252)',async()=>{
  const b=await claims({uploads:{upload:()=>new Promise(()=>{})}});
  type('one');
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  await tick();
  b.draft.add([new File(['x'],'notes.txt',{type:'text/plain'})]);
  type('two');
  b.ctx.conversation.input.for(b.binding.ctx).submit();
  await tick(20);
  expect(b.prompts).toHaveLength(1);
  expect(state(b)).toMatchObject({phase:'plain',draft:'two'});
  expect(get(b.draft).attachments).toHaveLength(1);
  expect(b.shared.notice.getSnapshot().text).toContain('not finished uploading');
});

it('ending the Session binding releases a pending adjudication: its command never executes (hub.ts:219)',async()=>{
  const g=gated([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);
  const b=await claims({list:g.list});
  type('/deploy now');
  key('Enter');
  await tick();
  expect(state(b).phase).toBe('adjudicating');
  await b.sessions.release('s1');
  g.release();
  await tick(20);
  expect(b.executed).toEqual([]);
});

it('a Session reached only through conversation.input.for(scope) releases its pending command when that binding ends',async()=>{
  const g=gated([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);
  const b=await claims({list:g.list});
  const other=b.sessions.binding('s2');
  const facade=b.ctx.conversation.input.for(other.ctx);
  facade.setDraft('/deploy now');
  facade.submit();
  await tick();
  expect(facade.state.getSnapshot().phase).toBe('adjudicating');
  await b.sessions.release('s2');
  g.release();
  await tick(20);
  expect(b.executed).toEqual([]);
});

it('a plain submission released before its prompt leaves never reaches the transport (facade.ts:842 attempt signal)',async()=>{
  const prompts=[];
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),
    prompt:async(request,signal)=>{prompts.push(signal.aborted);return {ok:true,value:{accepted:true}};}});
  cleanups.push(()=>pool.dispose());
  const draft=pool.forSession('lone-2');
  const shared=createConversationSession({sessionId:'lone-2',draft,composer:{language:'en'}});
  cleanups.push(shared.publish());
  shared.keyboard.setDraft('hi');
  shared.keyboard.submit('queue');
  releaseDraftInput(draft);
  await tick(10);
  expect(prompts).toEqual([]);
});

it('Korean IME: an Enter that confirms a composition never submits; the composed text sends on the next Enter (keymap.ts:56-60)',async()=>{
  const b=await claims();
  type('안녕하세요');
  // Hangul composition in progress: the IME owns Enter (isComposing, keyCode 229).
  flushSync(()=>input().dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true,data:'요'})));
  key('Enter',{isComposing:true,keyCode:229});
  flushSync(()=>input().dispatchEvent(new CompositionEvent('compositionend',{bubbles:true,data:'요'})));
  // Safari delivers the confirming Enter right after compositionend: still the IME's.
  key('Enter',{keyCode:13});
  await tick();
  expect(b.prompts).toEqual([]);
  await new Promise(done=>setTimeout(done,30));
  key('Enter',{keyCode:13});
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content).toEqual([{type:'text',text:'안녕하세요'}]);
});

it('a draft survives a reload: saved under the conversation store key and restored with its reference chip (hub.ts:235, stores.ts)',async()=>{
  const reference={source:'reference',ref:'@x.md',offset:4,length:5,label:'x.md',appearance:'file',clipboardText:'@x.md'};
  const first=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),prompt:()=>new Promise(()=>{})});
  const before=createConversationSession({sessionId:'kept-1',draft:first.forSession('kept-1'),composer:{language:'en'}});
  before.keyboard.setDraft({text:'see @x.md please',references:[reference]});
  expect(JSON.parse(localStorage.getItem('dsh.conversation.kept-1')).draft).toMatchObject({text:'see @x.md please',
    references:[{ref:'@x.md',offset:4,length:5}]});
  first.dispose();
  // A new page: a new pool and a new shell over the same Session read the saved draft.
  const second=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),prompt:()=>new Promise(()=>{})});
  cleanups.push(()=>second.dispose());
  const after=createConversationSession({sessionId:'kept-1',draft:second.forSession('kept-1'),composer:{language:'en'}});
  expect(after.keyboard.draftSnapshot).toMatchObject({text:'see @x.md please',references:[{ref:'@x.md',offset:4,length:5}]});
  expect(after.keyboard.snapshot.occurrences).toHaveLength(1);
});

// ---- ui2lex: bar wiring and shell lifetime ----

it('a claim with blank arguments shows its hint as the editor\'s ghost text (InputBar.tsx:412-429, :506)',async()=>{
  const b=await claims();
  type('/');
  await pick('deploy');
  await tick();
  expect(input().getAttribute('style')).toContain('--dsh-composer-hint: "<target>"');
  b.shared.keyboard.actions.insertText('prod',b.shared.keyboard.actions.captureInsertion());
  await tick();
  expect(input().getAttribute('style') ?? '').not.toContain('--dsh-composer-hint');
});

it('a file pasted outside the editor reaches the composer through the paste router (apply.ts:476, file-intake.ts)',async()=>{
  const b=await claims({uploads:{upload:()=>new Promise(()=>{})},composer:{language:'en',canUpload:true}});
  const file=new File(['x'],'notes.txt',{type:'text/plain'});
  const paste=new Event('paste',{bubbles:true,cancelable:true});
  Object.defineProperty(paste,'clipboardData',{value:{items:[{kind:'file',getAsFile:()=>file}],getData:()=>''}});
  flushSync(()=>document.body.dispatchEvent(paste));
  await tick();
  expect(paste.defaultPrevented).toBe(true);
  expect(get(b.draft).attachments.map(item=>item.file)).toEqual([file]);
});

it('a desktop path drop becomes a file reference chip instead of an upload (apply.ts:510-535)',async()=>{
  const b=await claims();
  globalThis.__DSH_HOST_PATHS__={pathFor:file=>'/abs/'+file.name};
  cleanups.push(()=>{delete globalThis.__DSH_HOST_PATHS__;});
  expect(b.shared.addFiles([new File(['x'],'notes.txt',{type:'text/plain'})])).toBeNull();
  expect(get(b.draft).attachments).toEqual([]);
  expect(state(b).occurrences).toMatchObject([{source:'reference',appearance:'file',label:'notes.txt'}]);
  expect(state(b).draft).toContain('/abs/notes.txt');
});

it('a mixed drop enters the shell in one addFiles: the image draft and the file chip together, or neither (apply.ts:537-543)',async()=>{
  const b=await claims({uploads:{upload:()=>new Promise(()=>{})}});
  globalThis.__DSH_HOST_PATHS__={pathFor:file=>'/abs/'+file.name};
  cleanups.push(()=>{delete globalThis.__DSH_HOST_PATHS__;});
  const shell=b.shared.keyboard;
  const drop=()=>[new File([new Uint8Array(4)],'shot.png',{type:'image/png'}),new File(['x'],'notes.txt',{type:'text/plain'})];
  // A refused insertion releases the drafts it created: nothing stays in the rail.
  const addFiles=shell.addFiles;
  shell.addFiles=()=>false;
  expect(b.shared.addFiles(drop())).toBe(en['attachment.dropBlocked']);
  expect(get(b.draft).attachments).toEqual([]);
  expect(state(b).attachmentIds).toEqual([]);
  shell.addFiles=addFiles;
  // Accepted: the image is a draft attachment the shell holds, the file a chip.
  expect(b.shared.addFiles(drop())).toBeNull();
  const ids=get(b.draft).attachments.map(item=>item.id);
  expect(ids).toHaveLength(1);
  expect(state(b).attachmentIds).toEqual(ids);
  expect(state(b).occurrences).toMatchObject([{source:'reference',appearance:'file',label:'notes.txt'}]);
});

it('the submission state reads the Session\'s blank fact and the Host\'s model selection (hub.ts:157-175)',async()=>{
  const facts={blank:true,removed:false,subagent:null};
  const listeners=new Set();
  const faces=new Map([['modelSelection',{getSnapshot:()=>({lastUsed:{provider:'deepseek',model:'v4',reasoningEffort:'high'}}),subscribe:()=>()=>{}}]]);
  const controller={getSnapshot:()=>facts,subscribe:listener=>{listeners.add(listener);return ()=>listeners.delete(listener);},
    projections:{faceOf:key=>faces.get(key)}};
  const shared=createConversationSession({sessionId:'blank-1',controller,composer:{language:'en'}});
  expect(shared.submissionState()).toEqual({model:{provider:'deepseek',name:'v4',effort:'high'},runMode:'default',
    running:false,newSession:true});
  facts.blank=false;
  expect(shared.submissionState()).toMatchObject({sessionId:'blank-1',newSession:false});
});

it('a released shell\'s still-showing composer moves to the replacement shell; Enter still sends',async()=>{
  const prompts=[];
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),
    prompt:async request=>{prompts.push(request);return {ok:true,value:{accepted:true}};}});
  cleanups.push(()=>pool.dispose());
  const draft=pool.forSession('shown-1');
  const shared=createConversationSession({sessionId:'shown-1',draft,composer:{language:'en'}});
  cleanups.push(shared.publish());
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(KeyboardProbe,target,{shared});
  cleanups.push(()=>view.destroy());
  await tick();
  const before=shared.keyboard;
  expect(composerInput(target).__lexicalEditor).toBe(before.editor);
  // The binding ends (hub.ts:219): its shell is released while the desktop surface stays mounted.
  releaseDraftInput(draft);
  await tick();
  expect(shared.keyboard).not.toBe(before);
  expect(composerInput(target).__lexicalEditor).toBe(shared.keyboard.editor);
  typeIn(composerInput(target),'after release');
  pressIn(composerInput(target),'Enter');
  await vi.waitFor(()=>expect(prompts).toHaveLength(1));
  expect(prompts[0].content).toEqual([{type:'text',text:'after release'}]);
});

it('a draft with attachments holds its Session with a draft reference while they remain (hub.ts:241-263)',async()=>{
  const b=await claims({uploads:{upload:()=>new Promise(()=>{})}});
  const references=[];
  b.sessions.sessions.retain=vi.fn((target,options)=>{const reference={target,options,release:vi.fn()};references.push(reference);return reference;});
  // A new binding scope installs the hold.
  await b.sessions.release('s1');
  b.sessions.binding('s1');
  b.ctx.conversation.input.for(b.sessions.binding('s1').ctx);
  b.draft.add([new File(['x'],'notes.txt',{type:'text/plain'})]);
  await tick();
  expect(references.map(reference=>[reference.target,reference.options])).toEqual([['s1',{source:'draft',connection:false}]]);
  b.draft.remove(get(b.draft).attachments[0].id);
  await tick();
  expect(references[0].release).toHaveBeenCalledTimes(1);
});

it('a message the Host accepted after its shell was released leaves the saved draft and the new editor',async()=>{
  let accept;
  const b=await claims();
  b.pool.dispose();
  const prompts=[];
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),
    prompt:request=>new Promise(resolve=>{prompts.push(request);accept=()=>resolve({ok:true,value:{accepted:true}});})});
  cleanups.push(()=>pool.dispose());
  const draft=pool.forSession('late-1');
  const shared=createConversationSession({sessionId:'late-1',draft,composer:{language:'en'}});
  cleanups.push(shared.publish());
  shared.keyboard.setDraft('sent late');
  shared.keyboard.submit('queue');
  await vi.waitFor(()=>expect(prompts).toHaveLength(1));
  releaseDraftInput(draft);
  expect(JSON.parse(localStorage.getItem('dsh.conversation.late-1')).draft.text).toBe('sent late');
  accept();
  await tick();
  expect(JSON.parse(localStorage.getItem('dsh.conversation.late-1')).draft.text).toBe('');
  expect(shared.keyboard.snapshot.draft).toBe('');
});

it('a released shell no longer listens for its draft\'s disposal',async()=>{
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),prompt:()=>new Promise(()=>{})});
  cleanups.push(()=>pool.dispose());
  const draft=pool.forSession('gone-1');
  let live=0;
  const onDispose=draft.onDispose.bind(draft);
  draft.onDispose=listener=>{live++;const stop=onDispose(listener);return ()=>{live--;stop();};};
  const shared=createConversationSession({sessionId:'gone-1',draft,composer:{language:'en'}});
  void shared.keyboard;
  expect(live).toBe(1);
  releaseDraftInput(draft);
  void shared.keyboard;
  expect(live).toBe(1);
});

it('an ordinary message reports its submission to product analytics with the Session facts (hub.ts:157-178, submission-analytics.ts)',async()=>{
  const tracked=[];
  const b=await claims();
  b.ctx.provide('productAnalytics',{track:(event,properties,timestamp)=>{tracked.push([event,properties,typeof timestamp]);}});
  b.shared.setModel({provider:'deepseek',model:'v4',reasoningEffort:'high'});
  type('hello');
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(tracked).toEqual([['send_button_click',{session_id:'s1',model_name:'deepseek/v4',thinking_effort:'high',
    run_mode:'default',msg_type:'default',is_new_session:false},'number']]);
});
