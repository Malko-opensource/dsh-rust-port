// ui2-core desktop path: the opened Session in the desktop workspace view (app/src/composer/OpenedSession.svelte,
// rendered by WorkspaceSessions.svelte) on a command context with no `sessions` service and no Session scope adapter,
// as the desktop shell runs today. With the ui-conversation half installed and 'main' declared (the layout root,
// shell-views/layout-plugin.js:52), the content renders through ConversationHost over the explicit Session binding;
// a plugin entry in an InputBar seat lands in the real composer; the binding's `access` hook answers through the
// remoteAccess service (false without it). Without the plugin or the 'main' declaration, the transcript, queue dock
// and composer render directly. The composer is mounted once either way. Desktop IPC is the Tauri mock.
import {afterEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {mountComponent} from '../mount.svelte.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {installProductLocale} from '../../../app/src/product-locale.js';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import {conversationSession} from '../../../app/src/composer/conversation-session.js';
import * as conversation from '../../../app/src/composer/plugin.js';
import * as chat from '../../../app/src/transcript-reasoning/plugin.js';
import * as readAloud from '../../../app/src/experimental/client-ui-read-aloud/register.js';
import OpenedSession from '../../../app/src/composer/OpenedSession.svelte';
import Probe from './ui2-core-probe.svelte';
import {completedTurn,serveHistory} from './ui2-core-history.js';

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();});
const tick=async(n=10)=>{for(let i=0;i<n;i++){await new Promise(r=>setTimeout(r));flushSync();}};
function idleStream() {
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){await ended;},dispose:async()=>{end();}};
}
/** The read-aloud status stream reports synthesis ready once; other streams stay idle. */
function streamFor(options) {
  if(options.name!=='Read-aloud status') return idleStream();
  let end;
  const ended=new Promise(resolve=>{end=resolve;});
  return {async *[Symbol.asyncIterator](){yield {value:{state:'ready'},accept(){}};await ended;},dispose:async()=>{end();}};
}
function install(ctx,module) {
  return ctx.plugin({name:module.name,inject:module.inject,apply(scope){
    scope.fiber.entry={options:{name:module.name+'/client'}};
    return module.apply(scope);
  }});
}

async function desktop({plugin=true,main=true,plugins=[],access,records=[]}={}) {
  cleanups.push((await serveHistory({s1:{workspace:'w',records}})).cleanup);
  const ctx=new Context();
  const readAloudRemote={follow:()=>idleStream(),plan:async()=>({ok:true,value:[]}),synthesize:()=>idleStream(),sample:()=>idleStream(),
    configure:async()=>({ok:true})};
  ctx.provide('remote',{$mount:async()=>async()=>{},$on:()=>()=>{},$stream:streamFor,readAloud:readAloudRemote,
    session:{modelCatalog:()=>new Promise(()=>{}),selectModel:async()=>({ok:true}),prompt:()=>new Promise(()=>{}),cancel:async()=>{}}});
  ctx.provide('remote.readAloud',readAloudRemote);
  const accessCalls=[];
  if(access!==undefined) ctx.provide('remoteAccess',{source:(kind,id,action)=>{
    accessCalls.push([kind,id,action]);
    return {getSnapshot:()=>access==='grant',subscribe:()=>()=>{}};
  }});
  const slots=new SlotRegistry(ctx);
  const locale=installProductLocale(ctx,{languages:['en']});
  slots.installLocale(locale);
  // The layout root's 'main' declaration (shell-views/layout-plugin.js:52); the probe never renders.
  const root=main ? slots.register({name:'root',children:{main:{kind:'keyed',scope:'root'}}},Probe) : undefined;
  if(plugin) {
    await install(ctx,conversation).await?.();
    ctx.plugin({name:'probe',inject:['slots'],apply(scope){
      scope.fiber.entry={options:{name:'probe/client'}};
      scope.slots.inject('conversation.input.left',()=>scope.slots.register({name:'conversation.input.left',id:'probe-left',
        inject:()=>({label:'probe-left',keys:['sessionId']})},Probe));
    }});
  }
  for(const module of plugins) await install(ctx,module).await?.();
  await tick();
  const drafts=createDraftPool({uploads:()=>undefined,prompt:()=>new Promise(()=>{}),cancel:async()=>{}});
  cleanups.push(()=>drafts.dispose());
  const target=document.body.appendChild(document.createElement('div'));
  const view=mountComponent(OpenedSession,target,{useContextMenu:()=>()=>{},commandContext:ctx,workspaceId:'w',sessionId:'s1',
    directory:'/work',title:'Session',language:'en',base:{close:'Close',retry:'Retry',cancel:'Cancel'},draft:drafts.forSession('s1'),onClose(){}});
  cleanups.push(()=>view.destroy());
  await tick(20);
  return {ctx,slots,target,root,accessCalls};
}
const composers=()=>document.querySelectorAll('[data-composer-card]').length;

it('renders through the conversation.content host without a sessions service; an InputBar entry lands in the composer',async()=>{
  const d=await desktop();
  expect(d.ctx.get('sessions')).toBeUndefined();
  expect(d.slots.hostFace().scope('session')).toBeUndefined();
  const factory=d.target.querySelector('[data-slot-factory="conversation.content"]');
  expect(factory.getAttribute('data-plugin')).toBe(conversation.name);
  const content=factory.querySelector('[data-conversation-content]');
  expect(content.getAttribute('data-conversation-session')).toBe('s1');
  // The composer is the conversation.composer.bar entry and is mounted once.
  expect(composers()).toBe(1);
  expect(document.querySelectorAll('textarea').length).toBe(1);
  const card=document.querySelector('[data-composer-card]');
  expect(card.closest('[data-slot="conversation.composer.bar"]')).toBeTruthy();
  const left=card.querySelector('[data-slot="conversation.input.left"]');
  expect(left.querySelector(':scope > [data-plugin="probe"][data-slot-item] > [data-entry="probe-left"]').getAttribute('data-owner'))
    .toBe('{"sessionId":"s1"}');
  // The transcript is the conversation.session entry; the queue is the dock's 'queue' entry over the same shared object.
  expect(content.querySelector('[data-slot="conversation.session"]')).toBeTruthy();
  const shared=conversationSession('s1');
  flushSync(()=>shared.setQueue([{id:'m1',source:{kind:'user'},content:[{type:'text',text:'queued words'}]}]));
  await tick();
  const dock=content.querySelector('[data-slot="conversation.input.dock"] [data-queue-dock]');
  expect(dock.textContent).toContain('queued words');
  expect(document.querySelectorAll('[data-queue-dock]').length).toBe(1);
  // Typing goes to the Session's draft, which the shared input face reports.
  const textarea=card.querySelector('textarea');
  flushSync(()=>{textarea.value='hello';textarea.dispatchEvent(new Event('input',{bubbles:true}));});
  await tick();
  expect(shared.input.getSnapshot().draft).toBe('hello');
});

it('keeps the direct transcript, queue dock and composer when the conversation plugin is not registered',async()=>{
  const d=await desktop({plugin:false});
  expect(d.target.querySelector('[data-slot-factory]')).toBeNull();
  expect(composers()).toBe(1);
  expect(document.querySelectorAll('textarea').length).toBe(1);
  expect(document.querySelector('[data-composer-overlay]')).toBeNull();
  const shared=conversationSession('s1');
  flushSync(()=>shared.setQueue([{id:'m1',source:{kind:'user'},content:[{type:'text',text:'queued words'}]}]));
  await tick();
  expect(document.querySelectorAll('[data-queue-dock]').length).toBe(1);
});

it('installs the content group with the main declaration and withdraws it with that declaration',async()=>{
  const none=await desktop({main:false});
  expect(none.target.querySelector('[data-slot-factory]')).toBeNull();
  expect(none.slots.hostFace().factoryOf('conversation.content')).toBeUndefined();
  expect(composers()).toBe(1);
  for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
  document.body.replaceChildren();
  const d=await desktop();
  expect(d.target.querySelector('[data-slot-factory="conversation.content"]')).toBeTruthy();
  // The layout root goes away: the Factory and its entries leave, and the Session falls back to the direct composer.
  d.root();
  await tick(20);
  expect(d.slots.hostFace().factoryOf('conversation.content')).toBeUndefined();
  expect(d.target.querySelector('[data-slot-factory]')).toBeNull();
  expect(composers()).toBe(1);
  expect(d.target.querySelector('[data-composer-overlay]')).toBeNull();
});

const READ=/Read aloud|朗读/;
async function readAloudTail(access) {
  const d=await desktop({plugins:[chat,readAloud],access,records:completedTurn(1,1)});
  await expect.poll(()=>d.target.querySelector('[data-turn-tail="1"]')).toBeTruthy();
  await tick(10);
  const tail=d.target.querySelector('[data-turn-tail="1"]');
  const actions=[...tail.querySelectorAll('[data-slot="conversation.chat.assistant-actions"] [data-plugin="'+readAloud.name+'"]')];
  return {d,tail,actions};
}

it('answers the read-aloud access through the remoteAccess service on the desktop binding: granted',async()=>{
  const {d,actions}=await readAloudTail('grant');
  expect(actions.length).toBe(1);
  expect(actions[0].querySelector('button')).toBeTruthy();
  expect(d.accessCalls).toContainEqual(['session','s1','readAloud/synthesize']);
});

it('answers the read-aloud access through the remoteAccess service on the desktop binding: denied, and absent',async()=>{
  const denied=await readAloudTail('deny');
  expect(denied.actions.length).toBe(1);
  expect(denied.actions[0].querySelector('button')).toBeNull();
  expect(denied.d.accessCalls).toContainEqual(['session','s1','readAloud/synthesize']);
  for(const cleanup of cleanups.splice(0).reverse()) await cleanup();
  document.body.replaceChildren();
  // Without the service every answer is false (remote-access/index.js:11-12): no read-aloud control.
  const absent=await readAloudTail(undefined);
  expect(absent.actions.length).toBe(1);
  expect(absent.actions[0].querySelector('button')).toBeNull();
});

it('dispatches each consecutive assistant image group through the declared conversation.chat.message.images slot',async()=>{
  const image=name=>({type:'image',attachment:{id:name,name,mediaType:'image/png'}});
  const imagesProbe={name:'images-probe',inject:['slots'],apply(scope){
    scope.fiber.entry={options:{name:'images-probe/client'}};
    scope.slots.inject('conversation.chat.message.images',()=>scope.slots.register({name:'conversation.chat.message.images',
      priority:200,inject:()=>({label:'images',keys:['images','align']})},Probe));
  }};
  const d=await desktop({plugins:[chat,imagesProbe],records:completedTurn(1,1,{content:[image('one.png'),image('two.png'),
    {type:'text',text:'Between'},image('three.png')]})});
  await expect.poll(()=>d.target.querySelectorAll('[data-entry="images"]').length).toBe(2);
  const groups=[...d.target.querySelectorAll('[data-slot="conversation.chat.message.images"] [data-entry="images"]')]
    .map(entry=>JSON.parse(entry.getAttribute('data-owner')));
  expect(groups).toEqual([
    {images:[{attachment:image('one.png').attachment},{attachment:image('two.png').attachment}],align:'start'},
    {images:[{attachment:image('three.png').attachment}],align:'start'}]);
  expect(d.target.textContent).toContain('Between');
});
