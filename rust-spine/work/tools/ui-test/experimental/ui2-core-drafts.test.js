// ui2-core composer drafts: the `conversation.content` Factory's moveDraft (app/src/composer/plugin.js, after
// apply.ts:370-395) over the product draft pool (app/src/composer/draft-pool.js), and the bar's lock and Workspace
// trigger on the product editor (SessionComposer.svelte as the `conversation.composer.bar` body, after
// InputBar.tsx:159-175, :364-369, :379-410, :464-467).
import {afterEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {get} from 'svelte/store';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import {createConversationSession} from '../../../app/src/composer/conversation-session.js';
import * as conversation from '../../../app/src/composer/plugin.js';
import SessionComposer from '../../../app/src/composer/SessionComposer.svelte';
import Probe from './ui2-core-probe.svelte';

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});
const tick=async(n=5)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};

/** The registered Factory's moveDraft for a Session, with drafts from one product pool. */
async function moves() {
  const ctx=new Context();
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
    return {ok:true,value:{receiptId:'receipt-'+sessionId+'-'+file.name}};}};
  ctx.provide('fileUpload',fileUpload);
  const pool=createDraftPool({uploads:()=>fileUpload,cancel:async()=>({ok:true}),
    prompt:request=>new Promise(resolve=>{prompts.push({request,resolve});})});
  cleanups.push(()=>pool.dispose(),()=>ctx.fiber.dispose?.());
  const open=id=>{
    const shared=createConversationSession({sessionId:id,draft:pool.forSession(id)});
    cleanups.push(shared.publish());
    return shared;
  };
  const definition=slots.hostFace().factoryOf('conversation.content');
  return {pool,prompts,uploads,open,moveDraft:(from,to)=>definition.inject(from).moveDraft(to)};
}

it('moves draft text to an idle destination and clears the source only then',async()=>{
  const m=await moves();
  const source=m.open('a'),destination=m.open('b');
  source.draft.setText('unsent');
  m.moveDraft('a','b');
  expect(get(destination.draft).text).toBe('unsent');
  expect(get(source.draft).text).toBe('');
});

it('keeps the source draft when the destination is admitting a submission',async()=>{
  const m=await moves();
  const source=m.open('a'),destination=m.open('b');
  destination.draft.setText('in flight');
  void destination.draft.send('queue');
  expect(get(destination.draft).sending).toBe(true);
  source.draft.setText('unsent');
  m.moveDraft('a','b');
  expect(get(source.draft).text).toBe('unsent');
  expect(get(destination.draft).text).toBe('in flight');
  // A source with its own submission in flight stays with it, too.
  m.moveDraft('b','a');
  expect(get(destination.draft).text).toBe('in flight');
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
  expect(m.prompts.at(-1).request).toMatchObject({sessionId:'b',content:[{type:'file',receiptId:'receipt-b-one.txt'},
    {type:'file',receiptId:'receipt-b-two.txt'},{type:'text',text:'with files'}]});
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
function composer(props) {
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),prompt:vi.fn(()=>new Promise(()=>{}))});
  const draft=pool.forSession('s1');
  const target=document.body.appendChild(document.createElement('div'));
  const regions={attachments:()=>{}};
  const view=mountComponent(SessionComposer,target,{draft,language:'en',running:false,canUpload:false,sessionId:'s1',regions,...props});
  cleanups.push(()=>view.destroy(),()=>pool.dispose());
  return {draft,target,pool};
}
const textarea=()=>document.querySelector('textarea');
const type=value=>flushSync(()=>{textarea().value=value;textarea().dispatchEvent(new Event('input',{bubbles:true}));});
const enter=()=>flushSync(()=>textarea().dispatchEvent(new KeyboardEvent('keydown',{key:'Enter',bubbles:true,cancelable:true})));
const submitButton=()=>document.querySelector('button[type="submit"]');

it('a locked bar neither edits nor submits its draft, and shows the owner placeholder',async()=>{
  const c=composer({locked:true,blocked:true,placeholder:'Choose a model'});
  c.draft.setText('kept');
  await tick();
  expect(textarea().disabled).toBe(true);
  expect(textarea().getAttribute('placeholder')).toBe('Choose a model');
  type('changed');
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
  expect(textarea().disabled).toBe(false);
  expect(textarea().readOnly).toBe(true);
  expect(textarea().getAttribute('aria-haspopup')).toBe('menu');
  flushSync(()=>document.querySelector('[data-composer-card]').click());
  enter();
  flushSync(()=>textarea().dispatchEvent(new KeyboardEvent('keydown',{key:' ',bubbles:true,cancelable:true})));
  expect(requests).toEqual(['open','open','open']);
  type('ignored');
  expect(get(c.draft).text).toBe('');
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
