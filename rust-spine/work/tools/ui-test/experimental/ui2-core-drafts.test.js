// ui2-core composer drafts: the `conversation.content` Factory's moveDraft (app/src/composer/plugin.js, after
// apply.ts:370-395) over the product draft pool (app/src/composer/draft-pool.js), and the bar's lock and Workspace
// trigger on the product editor (SessionComposer.svelte as the `conversation.composer.bar` body, after
// InputBar.tsx:159-175, :364-369, :379-410, :464-467).
import {composerInput,pressIn,textOf,typeIn} from './ui2-core-composer.js';
import {afterEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {get} from 'svelte/store';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import {createConversationSession,inputShellOf} from '../../../app/src/composer/conversation-session.js';
import * as conversation from '../../../app/src/composer/plugin.js';
import SessionComposer from '../../../app/src/composer/SessionComposer.svelte';
import {en} from '../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts';
import Probe from './ui2-core-probe.svelte';

const cleanups=[];
afterEach(async()=>{localStorage.clear();for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});
const tick=async(n=5)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};

/** The registered Factory's moveDraft for a Session, with drafts from one product pool. */
async function moves({subagents=[]}={}) {
  const ctx=new Context();
  // The Session bindings' controller facts: a subagent continuation is not ordinary (apply.ts:383-384).
  if(subagents.length>0) ctx.provide('sessions',{binding:id=>({session:{getSnapshot:()=>({subagent:subagents.includes(id)
    ? {address:{parentSessionId:'a',childSessionId:id,mode:'continuable'}} : null})}})});
  // The Session remotes the plugin's own drafts deliver through (sessions/session.ts:271-316).
  const remoteCalls=[];
  ctx.provide('remote',{
    session:{prompt:async request=>{remoteCalls.push(['session.prompt',request]);return {ok:true,value:{accepted:true}};},
      cancel:async request=>{remoteCalls.push(['session.cancel',request]);return {ok:true};}},
    subagents:{prompt:async request=>{remoteCalls.push(['subagents.prompt',request]);return {ok:true,value:{}};},
      interruptByUser:async childSessionId=>{remoteCalls.push(['subagents.interruptByUser',childSessionId]);return {ok:true};}},
  });
  const slots=new SlotRegistry(ctx);
  slots.installLocale(installProductLocale(ctx,{languages:['en']}));
  slots.register({name:'root',children:{main:{kind:'keyed',scope:'root'}}},Probe);
  await ctx.plugin({name:conversation.name,inject:conversation.inject,apply(scope){
    scope.fiber.entry={options:{name:conversation.name+'/client'}};
    return conversation.apply(scope);
  }}).await?.();
  const prompts=[],uploads=[];
  // The file upload service: receipts are per Session, as the Host stages a file for one Session.
  const fileUpload={upload:async(sessionId,file)=>{uploads.push([sessionId,file.name]);
    return {ok:true,value:{receiptId:'receipt-'+sessionId+'-'+file.name}};},
    uploadImage:async(sessionId,file)=>{uploads.push([sessionId,file.name]);
      return {ok:true,value:{receiptId:'receipt-'+sessionId+'-'+file.name}};}};
  ctx.provide('fileUpload',fileUpload);
  const pool=createDraftPool({uploads:()=>fileUpload,cancel:async()=>({ok:true}),ordinary:id=>!subagents.includes(id),
    prompt:request=>new Promise(resolve=>{prompts.push({request,resolve});})});
  cleanups.push(()=>pool.dispose(),()=>ctx.fiber.dispose?.());
  const open=id=>{
    const shared=createConversationSession({sessionId:id,draft:pool.forSession(id)});
    cleanups.push(shared.publish());
    return shared;
  };
  const definition=slots.hostFace().factoryOf('conversation.content');
  return {pool,prompts,uploads,open,remoteCalls,moveDraft:(from,to)=>definition.inject(from).moveDraft(to)};
}

it('moves draft text to an idle destination and clears the source only then',async()=>{
  const m=await moves();
  const source=m.open('a'),destination=m.open('b');
  source.draft.setText('unsent');
  m.moveDraft('a','b');
  expect(get(destination.draft).text).toBe('unsent');
  expect(get(source.draft).text).toBe('');
});

it('moves the semantic draft (text and reference chips) and only from an editable source (apply.ts:374-395)',async()=>{
  const m=await moves();
  const source=m.open('a'),destination=m.open('b');
  const reference={source:'reference',ref:'@x.md',offset:4,length:5,label:'x.md',appearance:'file',clipboardText:'@x.md'};
  source.keyboard.setDraft({text:'see @x.md please',references:[reference]});
  m.moveDraft('a','b');
  // The destination's editor holds the same document, its reference chip included; the source is empty.
  expect(destination.keyboard.draftSnapshot).toMatchObject({text:'see @x.md please',references:[{ref:'@x.md',offset:4,length:5}]});
  expect(source.keyboard.draftSnapshot.text).toBe('');
  // A source whose command is executing stays where it is.
  const pending={name:'run',token:'/run ',submit:()=>new Promise(()=>{})};
  source.keyboard.setDraft('/run it');
  expect(source.keyboard.beginCommand(pending,{start:0,end:4,draftRev:source.keyboard.snapshot.draftRev})).toBe(true);
  source.keyboard.submit('queue');
  await tick();
  expect(source.keyboard.snapshot.phase).toBe('submitting');
  m.moveDraft('a','b');
  expect(source.keyboard.draftSnapshot.text).toBe('/run it');
  expect(destination.keyboard.draftSnapshot.text).toBe('see @x.md please');
});

it('keeps the source draft while its own submission is in flight (apply.ts:373-374)',async()=>{
  const m=await moves();
  const source=m.open('a'),destination=m.open('b');
  // The transport holds the message until the Host answers: the source's shell is sending.
  source.keyboard.setDraft('in flight');
  source.keyboard.submit('queue');
  await tick();
  expect(source.keyboard.snapshot.phase).toBe('sending');
  m.moveDraft('a','b');
  expect(source.keyboard.draftSnapshot.text).toBe('in flight');
  expect(destination.keyboard.draftSnapshot.text).toBe('');
});

it('moves to a Session no surface opened yet: its draft exists already and the surface that opens it shows the text',async()=>{
  const m=await moves();
  const source=m.open('a');
  source.draft.setText('unsent');
  m.moveDraft('a','later');
  expect(get(source.draft).text).toBe('');
  // The desktop surface opening 'later' resolves the same logical draft (draft-pool.js), from its own pool.
  const desktop=createDraftPool({uploads:()=>undefined,prompt:()=>new Promise(()=>{}),cancel:async()=>({ok:true})});
  cleanups.push(()=>desktop.dispose());
  expect(get(desktop.forSession('later')).text).toBe('unsent');
});

const file=name=>new File(['x'],name,{type:'text/plain'});
it('moves attachments with the text: the destination stages them again for its Session, then the source lets them go',async()=>{
  const m=await moves();
  const source=m.open('a'),destination=m.open('b');
  source.draft.add([file('one.txt'),file('two.txt')]);
  source.draft.setText('with files');
  await tick();
  expect(Object.values(get(source.draft).uploads).map(upload=>upload.receiptId)).toEqual(['receipt-a-one.txt','receipt-a-two.txt']);
  const ids=get(source.draft).attachments.map(item=>item.id);
  m.moveDraft('a','b');
  await tick();
  const moved=get(destination.draft);
  expect(moved.text).toBe('with files');
  expect(moved.attachments.map(item=>item.id)).toEqual(ids);
  expect(ids.map(id=>moved.uploads[id].receiptId)).toEqual(['receipt-b-one.txt','receipt-b-two.txt']);
  expect(m.uploads).toEqual([['a','one.txt'],['a','two.txt'],['b','one.txt'],['b','two.txt']]);
  expect(get(source.draft)).toMatchObject({text:'',attachments:[],uploads:{}});
  // The moved draft sends with the destination's receipts.
  void destination.draft.send('queue');
  await expect.poll(()=>m.prompts.length).toBe(1);
  expect(m.prompts.at(-1).request).toMatchObject({sessionId:'b',content:[{type:'file',receiptId:'receipt-b-one.txt'},
    {type:'file',receiptId:'receipt-b-two.txt'},{type:'text',text:'with files'}]});
});

it('an image moved to a subagent continuation keeps its preview, drops its upload and sends inline through subagents.prompt; a file is refused (apply.ts:383, service.ts:262-284, session.ts:283-311)',async()=>{
  const m=await moves({subagents:['sub']});
  const source=m.open('a');
  source.draft.add([new File(['png-bytes'],'shot.png',{type:'image/png'}),file('notes.txt')]);
  source.draft.setText('look');
  await tick();
  const [image,doc]=get(source.draft).attachments;
  // The destination draft is the plugin's own (no surface opened the child): it delivers as the Session routes it.
  m.moveDraft('a','sub');
  await tick();
  const destination=m.pool.forSession('sub');
  const moved=get(destination);
  expect(moved.attachments.map(item=>[item.id,item.kind,item.previewUrl])).toEqual([[image.id,'image',image.previewUrl],[doc.id,'file',undefined]]);
  // The file is staged for the child; the image has no upload at all.
  expect(moved.uploads[image.id]).toBeUndefined();
  expect(moved.uploads[doc.id].receiptId).toBe('receipt-sub-notes.txt');
  expect(m.uploads).toEqual([['a','shot.png'],['a','notes.txt'],['sub','notes.txt']]);
  // A continuation carrying a file part is refused before any Remote call (session.ts:292-300).
  const childShell=inputShellOf(destination,'sub');
  childShell.submit('queue');
  await expect.poll(()=>get(destination).error).toBe('subagent continuation does not accept files');
  expect(get(destination).failure.error.code).toBe('subagent/attachment-invalid');
  expect(m.remoteCalls).toEqual([]);
  // Without the file, the image travels inline and the text goes to subagents.prompt by child id.
  destination.remove(doc.id);
  childShell.submit('steer');
  await expect.poll(()=>m.remoteCalls.length).toBe(1);
  const [[endpoint,request]]=m.remoteCalls;
  expect(endpoint).toBe('subagents.prompt');
  expect(request).toMatchObject({childSessionId:'sub',delivery:'steer',content:[
    {type:'image',mediaType:'image/png',data:btoa('png-bytes'),name:'shot.png'},{type:'text',text:'look'}]});
  expect(typeof request.requestId).toBe('string');
  expect(request.sessionId).toBeUndefined();
  await expect.poll(()=>get(destination).text).toBe('');
  // Stop interrupts the child through subagents.interruptByUser (session.ts:306-316).
  await destination.stop();
  expect(m.remoteCalls.at(-1)).toEqual(['subagents.interruptByUser','sub']);
  // An image picked in the child itself is not staged either.
  destination.add([new File(['b'],'again.png',{type:'image/png'})]);
  await tick();
  expect(m.uploads.length).toBe(3);
});

it('keeps text and attachments in the source when the destination is admitting a submission',async()=>{
  const m=await moves();
  const source=m.open('a'),destination=m.open('b');
  destination.draft.setText('in flight');
  void destination.draft.send('queue');
  source.draft.add([file('one.txt')]);
  source.draft.setText('with a file');
  await tick();
  m.moveDraft('a','b');
  expect(get(source.draft).text).toBe('with a file');
  expect(get(source.draft).attachments.length).toBe(1);
  expect(get(destination.draft)).toMatchObject({text:'in flight',attachments:[]});
});

it('one logical draft per Session across pools: the last pool to let it go disposes it',async()=>{
  const services={uploads:()=>undefined,prompt:()=>new Promise(()=>{}),cancel:async()=>({ok:true})};
  const first=createDraftPool(services),second=createDraftPool(services);
  const draft=first.forSession('shared-1');
  expect(second.forSession('shared-1')).toBe(draft);
  draft.setText('kept');
  first.dispose();
  expect(second.forSession('shared-1')).toBe(draft);
  expect(draft.setText('still live')).toBe(true);
  expect(get(draft).text).toBe('still live');
  second.dispose();
  expect(draft.setText('gone')).toBe(false);
  const fresh=createDraftPool(services);
  expect(fresh.forSession('shared-1')).not.toBe(draft);
  fresh.dispose();
});

// ---- The bar's lock ------------------------------------------------------------------------------------------------
function composer(props,prompt=vi.fn(()=>new Promise(()=>{}))) {
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),prompt});
  const draft=pool.forSession('s1');
  // The Session's shared object owns the input shell (its Lexical editor) the composer binds.
  const shared=createConversationSession({sessionId:'s1',draft,composer:{language:'en'},
    session:()=>({updateQueue:async request=>props?.updateQueue?.(request) ?? {ok:true}})});
  const unpublish=shared.publish();
  const target=document.body.appendChild(document.createElement('div'));
  const regions={attachments:()=>{}};
  const {updateQueue:_updateQueue,...rest}=props ?? {};
  const view=mountComponent(SessionComposer,target,{draft,keyboard:shared.keyboard,language:'en',running:false,canUpload:false,
    sessionId:'s1',regions,...rest});
  cleanups.push(()=>view.destroy(),unpublish,()=>pool.dispose());
  return {draft,target,pool,shared};
}
const textarea=()=>document.querySelector('[data-composer-input]');
const type=value=>typeIn(textarea(),value);
const enter=()=>flushSync(()=>textarea().dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
const submitButton=()=>document.querySelector('button[type="submit"]');

it('a locked bar neither edits nor submits its draft, and shows the owner placeholder',async()=>{
  const c=composer({locked:true,blocked:true,placeholder:'Choose a model'});
  c.draft.setText('kept');
  await tick();
  // The locked editor is not editable (ComposerContentEditable reflects `editable`) and reports itself disabled.
  expect(textarea().getAttribute('contenteditable')).toBe('false');
  expect(textarea().getAttribute('aria-disabled')).toBe('true');
  expect(textarea().getAttribute('data-placeholder')).toBe('Choose a model');
  expect(get(c.draft).text).toBe('kept');
  enter();
  flushSync(()=>submitButton().click());
  expect(get(c.draft).sending).toBe(false);
  expect(submitButton().disabled).toBe(true);
});

it('the inert bar is the Workspace picker trigger: card click and Enter/Space request the picker',async()=>{
  const requests=[];
  const c=composer({locked:true,placeholder:'Choose a workspace',workspaceTrigger:{open:false,request:()=>requests.push('open')}});
  await tick();
  // The trigger surface is the same div, unbound (no editor, not editable) and keyboard-reachable (DraftEditor.tsx).
  expect(textarea().getAttribute('contenteditable')).toBe('false');
  expect(textarea().getAttribute('tabindex')).toBe('0');
  expect(textarea().getAttribute('aria-haspopup')).toBe('menu');
  flushSync(()=>document.querySelector('[data-composer-card]').click());
  enter();
  flushSync(()=>textarea().dispatchEvent(new KeyboardEvent('keydown',{key:' ',bubbles:true,cancelable:true})));
  expect(requests).toEqual(['open','open','open']);
  expect(textarea().__lexicalEditor).toBeUndefined();
});

it('an unlocked bar edits and submits as before',async()=>{
  const c=composer({});
  await tick();
  type('hello');
  expect(get(c.draft).text).toBe('hello');
  enter();
  expect(get(c.draft).sending).toBe(true);
});

it('a queue failure notice is a transient Toast: it holds, fades and leaves, so a later success shows no stale error',async()=>{
  vi.useFakeTimers({toFake:['setTimeout','clearTimeout']});
  try {
    composer({notice:{level:'error',seq:1,text:'Queue update failed'}});
    flushSync();
    expect(document.body.textContent).toContain('Queue update failed');
    expect(document.querySelector('[role="alert"] [data-icon="dsw-icon-warning-outline-regular"]')).toBeTruthy();
    // Toast.svelte holds 3000 ms and fades 1000 ms, as the original notice (InputBar.tsx:109-119, :443-449).
    vi.advanceTimersByTime(3999);
    flushSync();
    expect(document.body.textContent).toContain('Queue update failed');
    vi.advanceTimersByTime(1);
    flushSync();
    expect(document.body.textContent).not.toContain('Queue update failed');
  } finally {vi.useRealTimers();}
});

it('a prompt failure is a transient Toast with the original copy, announced again when the composer remounts until resolved',async()=>{
  const results=[{ok:false,error:{code:'session/writer-held',message:'held'}},{ok:false,error:{code:'host/boom',message:'Host failed'}},
    {ok:true,value:{accepted:true}}];
  const c=composer({},vi.fn(async()=>results.shift()));
  const toastText=()=>[...document.querySelectorAll('[role="alert"]')].map(alert=>alert.textContent.trim());
  type('first');
  enter();
  await tick();
  expect(toastText().length).toBe(1);
  expect(toastText()[0]).toMatch(/in use/i);
  expect(get(c.draft).text).toBe('first');
  enter();
  await tick();
  expect(toastText()).toEqual(['Host failed (host/boom)']);
  // Editing the retained draft does not announce the same failure again: the Toast keeps its seq (the same element).
  const toast=document.querySelector('[role="alert"]');
  type('first, edited');
  type('first, edited again');
  expect([...document.querySelectorAll('[role="alert"]')]).toEqual([toast]);
  type('first');
  // A remount over the unresolved failure announces it once more.
  const again=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(SessionComposer,again,{draft:c.draft,language:'en',running:false,canUpload:false,sessionId:'s1',regions:{attachments:()=>{}}});
  cleanups.push(()=>view.destroy());
  flushSync();
  expect(toastText()).toEqual(['Host failed (host/boom)','Host failed (host/boom)']);
  view.destroy();
  // A successful resubmission resolves it: nothing to announce on the next mount.
  enter();
  await tick();
  expect(get(c.draft).text).toBe('');
  const third=document.body.appendChild(document.createElement('div'));
  const next=mountComponent(SessionComposer,third,{draft:c.draft,language:'en',running:false,canUpload:false,sessionId:'s1',regions:{attachments:()=>{}}});
  cleanups.push(()=>next.destroy());
  flushSync();
  expect(third.querySelector('[role="alert"]')).toBeNull();
});

it('placeholders and the Stop/Send seats follow the Session facts (InputBar.tsx:177, :379-438)',async()=>{
  const en=await import('../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts').then(m=>m.en);
  const c=composer({running:true,queueLength:2});
  const props=next=>{
    const target=document.body.appendChild(document.createElement('div'));
    const view=mountComponent(SessionComposer,target,{draft:c.draft,language:'en',canUpload:false,sessionId:'s1',regions:{attachments:()=>{}},...next});
    cleanups.push(()=>view.destroy());
    flushSync();
    return target;
  };
  const placeholderOf=target=>target.querySelector('[data-composer-input]').getAttribute('data-placeholder');
  const labels=target=>[...target.querySelectorAll('button[aria-label]')].map(button=>button.getAttribute('aria-label'))
    .filter(label=>label===en['input.stop']||label.startsWith(en['input.send'].split(' ')[0])||label===en['input.sending']);
  // A running Session with queued rows and an empty draft offers the whole-queue steer hint, which outranks plan.
  expect(placeholderOf(c.target)).toBe(en['placeholder.steerQueue']);
  expect(placeholderOf(props({running:true,queueLength:2,planActive:true}))).toBe(en['placeholder.steerQueue']);
  // An open command launcher suppresses the steer hint.
  expect(placeholderOf(props({running:true,queueLength:2,commandMenuOpen:true}))).toBe(en['placeholder.default']);
  expect(placeholderOf(props({running:false,queueLength:2,planActive:true}))).toBe(en['placeholder.plan']);
  expect(placeholderOf(props({running:false,queueLength:0}))).toBe(en['placeholder.default']);
  // A non-continuable subagent child neither steers nor stops: the empty running draft keeps plain Send.
  const child=props({running:true,queueLength:2,subagent:{address:{mode:'final'}}});
  expect(placeholderOf(child)).toBe(en['placeholder.default']);
  expect(labels(child)).toEqual([en['input.send']]);
  const continuable=props({running:true,subagent:{address:{mode:'continuable'}}});
  expect(labels(continuable)).toEqual([en['input.stop']]);
  // Access withdraws the seat rather than disabling it.
  expect(labels(props({running:true,cancelDenied:true}))).toEqual([]);
  expect(labels(props({running:false,promptDenied:true}))).toEqual([]);
  expect(labels(props({running:false}))).toEqual([en['input.send']]);
});

// ---- Composer notices from outside the machine (input/facade.ts:682 notify, input/hub.ts:237, :388-400) -------------
it('the empty-draft accelerated Enter steers every queued message; a failure other than a vanished steer shows queue.steerFailed (hub.ts:388-400)',async()=>{
  const steers=[];
  let answer=()=>({ok:true});
  const c=composer({running:true,queueLength:2,updateQueue:request=>{steers.push(request);return answer(request);}});
  const shared=c.shared;
  shared.setQueue([{id:'q1',content:[]},{id:'q2',content:[]}]);
  const notice={get current(){return shared.notice.getSnapshot();}};
  await tick();
  expect(textarea().getAttribute('data-placeholder')).toMatch(/steers all queued messages/);
  flushSync(()=>textarea().dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',ctrlKey:true,bubbles:true,cancelable:true})));
  await tick();
  expect(steers.map(request=>[request.sessionId,request.itemId,request.action.kind])).toEqual([['s1','q1','steer'],['s1','q2','steer']]);
  expect(notice.current).toBeNull();
  // A steer the Host can no longer apply ends quietly.
  steers.length=0;
  answer=()=>({ok:false,error:{code:'session/queue-item-not-found',message:'gone'}});
  await shared.steerQueue();
  expect(steers).toHaveLength(1);
  expect(notice.current).toBeNull();
  // Any other failure stops and notifies.
  steers.length=0;
  answer=()=>({ok:false,error:{code:'host/boom',message:'boom'}});
  await shared.steerQueue();
  expect(steers).toHaveLength(1);
  expect(notice.current.level).toBe('error');
  expect(notice.current.text).toBe(en['queue.steerFailed']);
  expect(get(c.draft).text).toBe('');
});

it('an informational notice shows as the composer status line; an error notice does not (InputBar.tsx:451-455)',async()=>{
  const c=composer({notice:{level:'info',text:'Exported 3 files',seq:1}});
  await tick();
  const status=c.target.querySelector('[role="status"]');
  expect(status?.textContent).toBe('Exported 3 files');
  expect(c.target.querySelector('[role="alert"]')).toBeNull();
  for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
  const e=composer({notice:{level:'error',text:'Broken',seq:2}});
  await tick();
  expect(e.target.querySelector('[role="status"]')).toBeNull();
});

// The Enter modifiers, key repeat and IME guards are the original keymap's (editor/keymap.ts), replayed by
// ui2-core/editor-replay.config.mts (input-scenarios, lexical-editor-core).
it('a draft whose composer object was unpublished still marks its attachments on page unload (hub.ts:273 enumerates retained drafts)',async()=>{
  const pool=createDraftPool({uploads:()=>({upload:()=>new Promise(()=>{})}),ordinary:()=>true,cancel:async()=>({ok:true}),
    prompt:async()=>({ok:true,value:{accepted:true}})});
  cleanups.push(()=>pool.dispose());
  const held=createConversationSession({sessionId:'held-2',draft:pool.forSession('held-2'),composer:{language:'en'}});
  const unpublish=held.publish();
  pool.forSession('held-2').add([new File(['x'],'notes.txt',{type:'text/plain'})]);
  await tick();
  // A back-forward restore clears the marks it just wrote, then the session is closed while its draft stays pooled.
  window.dispatchEvent(new Event('pagehide'));
  const restored=new Event('pageshow');
  Object.defineProperty(restored,'persisted',{value:true});
  window.dispatchEvent(restored);
  expect(localStorage.getItem('dsh.composer-draft-attachments-unloaded.held-2')).toBeNull();
  unpublish();
  window.dispatchEvent(new Event('pagehide'));
  expect(localStorage.getItem('dsh.composer-draft-attachments-unloaded.held-2')).toBe('1');
  localStorage.removeItem('dsh.composer-draft-attachments-unloaded.held-2');
});

it('a Session whose unloading page held draft attachments reports the loss once, when its composer object is next published (hub.ts:69-91, :237)',async()=>{
  // An upload service that never settles keeps the file attached and uploading.
  const pool=createDraftPool({uploads:()=>({upload:()=>new Promise(()=>{})}),ordinary:()=>true,cancel:async()=>({ok:true}),
    prompt:async()=>({ok:true,value:{accepted:true}})});
  cleanups.push(()=>pool.dispose());
  const held=createConversationSession({sessionId:'held-1',draft:pool.forSession('held-1'),composer:{language:'en'}});
  const unpublish=held.publish();
  pool.forSession('held-1').add([new File(['x'],'notes.txt',{type:'text/plain'})]);
  await tick();
  expect(held.holdsAttachments()).toBe(true);
  window.dispatchEvent(new Event('pagehide'));
  unpublish();
  expect(localStorage.getItem('dsh.composer-draft-attachments-unloaded.held-1')).toBe('1');
  const next=createConversationSession({sessionId:'held-1',composer:{language:'en'}});
  const values=[];
  cleanups.push(next.notice.subscribe(()=>values.push(next.notice.getSnapshot())));
  const stop=next.publish();
  cleanups.push(stop);
  expect(values.at(-1)).toMatchObject({level:'error',text:en['attachments.unavailable']});
  expect(localStorage.getItem('dsh.composer-draft-attachments-unloaded.held-1')).toBeNull();
  // Once: a later publication of the same object does not repeat it.
  stop();
  next.publish();
  expect(values.filter(value=>value?.text===en['attachments.unavailable'])).toHaveLength(1);
});

it('the input state a first subscriber reads is the current draft, even when it changed while nobody listened; draft initialization then keeps it (input/facade.ts:357-372)',async()=>{
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),prompt:async()=>({ok:true,value:{accepted:true}})});
  cleanups.push(()=>pool.dispose());
  const draft=pool.forSession('ws-1');
  const shared=createConversationSession({sessionId:'ws-1',draft,composer:{language:'en'}});
  const facade=shared.inputFacade;
  // The draft changes while nothing subscribes to the input state.
  draft.setText('  ');
  const stop=facade.state.subscribe(()=>{});
  cleanups.push(stop);
  expect(facade.state.getSnapshot().draft).toBe('  ');
  // Later changes still notify and refresh.
  draft.setText('  x');
  expect(facade.state.getSnapshot().draft).toBe('  x');
});

// ---- ui2lex: the bar's intake policy and card focus (InputBar.tsx:245-279, :336-349) ----

function intakeComposer(props) {
  let router;
  const calls=[];
  const c=composer({canUpload:true,addFiles:(files,directories)=>{calls.push([files.map(file=>file.name),directories]);return null;},
    registerFileIntake:target=>{router=target;return ()=>{};},...props});
  return {...c,calls,accepts:()=>router.accepts(),add:(files,directories)=>flushSync(()=>router.add(files,directories))};
}
const png=(name,size=4)=>new File([new Uint8Array(size)],name,{type:'image/png'});
const toastText=()=>[...document.querySelectorAll('[role="alert"]')].map(node=>node.textContent.trim()).join('|');

it('the bar accepts files without the upload service: a desktop path drop becomes a chip through addFiles (InputBar.tsx:281)',async()=>{
  const c=intakeComposer({canUpload:false});
  await tick();
  expect(c.accepts()).toBe(true);
  c.add([new File(['x'],'notes.txt',{type:'text/plain'})]);
  expect(c.calls.map(([names])=>names)).toEqual([['notes.txt']]);
});

it('a continuable subagent child takes images only; a mixed batch is refused whole with the original copy',async()=>{
  const c=intakeComposer({subagent:{address:{mode:'continuable'}}});
  await tick();
  c.add([png('a.png'),new File(['x'],'notes.txt',{type:'text/plain'})]);
  await tick();
  expect(c.calls).toEqual([]);
  expect(toastText()).toContain(en['image.unsupportedType']);
  c.add([png('a.png')]);
  expect(c.calls.map(([names])=>names)).toEqual([['a.png']]);
});

it('an image batch that would break a projected limit is refused whole and announced (count, size, total)',async()=>{
  const limits={mediaTypes:['image/png'],maxImagesPerMessage:2,maxImageBytes:10,maxMessageImageBytes:12};
  const c=intakeComposer({imageLimits:limits});
  await tick();
  c.add([png('a.png'),png('b.png'),png('c.png')]);
  await tick();
  expect(toastText()).toContain(en['image.tooMany'].replace('{count}','2'));
  c.add([png('big.png',11)]);
  await tick();
  expect(c.calls).toEqual([]);
  c.add([png('a.png',7),png('b.png',7)]);
  await tick();
  expect(c.calls).toEqual([]);
  c.add([png('ok.png',5)]);
  expect(c.calls.map(([names])=>names)).toEqual([['ok.png']]);
});

it('a press on the card\'s empty space moves the caret into the editor; a scrollport press does not',async()=>{
  composer({});
  await tick();
  const card=document.querySelector('[data-composer-card]');
  const root=composerInput();
  const press=target=>{const event=new MouseEvent('mousedown',{bubbles:true,cancelable:true,button:0});flushSync(()=>target.dispatchEvent(event));return event;};
  // Inside the scrollport (the editor, or the scrollport's own padding) the browser places the caret itself.
  expect(press(root).defaultPrevented).toBe(false);
  expect(press(document.querySelector('[data-composer-card] [data-input-scroll]')).defaultPrevented).toBe(false);
  // The card's own empty space takes the caret back.
  expect(press(card).defaultPrevented).toBe(true);
  expect(document.activeElement).toBe(root);
});
