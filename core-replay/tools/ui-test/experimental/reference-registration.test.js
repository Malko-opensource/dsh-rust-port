// Registration: app/src/reference/index.js on the product registry (message-feedback/registration-bench.js: real
// SlotRegistry, product locale, real UiSession over session-bench.js, the composer half providing `uiConversation`),
// after app/src/input-trigger (W2; `inputTriggers`). Checks: the '@' `reference` source joins the trigger registry;
// the file and folder user-text rules join uiConversation.userText; the keyed `conversation.user.text.node` entries
// 'file' / 'folder' (priority 100) render inside the production `conversation.user.text` Factory (the composer plugin's,
// rendered by reference/TextNodeRoot.svelte) once the Host confirms the path, and a click opens the Session-relative file in
// the right sidebar. With the product context-menu plugin (app/src/context-menu, `contextMenus` and the root
// `useContextMenu` prop) and the composer's root `conversation` service (composer/conversation-service.js,
// input.for), the file menu provider registers, and its Add to chat row inserts the reference into the Session draft.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {bench,roots,tick} from './message-feedback/registration-bench.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as reference from '../../../app/src/reference/index.js';
import FileReference from '../../../app/src/reference/FileReference.svelte';
import FolderReference from '../../../app/src/reference/FolderReference.svelte';
import TextNodeRoot from './reference/TextNodeRoot.svelte';
import * as contextMenu from '../../../app/src/context-menu/index.js';
import {en} from '../../../app/src/client-modules/packages/client/ui-reference/src/client/locales.js';
import {fileAddressFor} from '../../../app/src/ported/packages/util/workspace-path/src/index.ts';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const NAME='@deepseek-ai/dsh-client-ui-reference';
beforeEach(()=>{stubBrowserApis(vi);Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{vi.unstubAllGlobals();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const ok=value=>({ok:true,value});
const MENU='@deepseek-ai/dsh-client-ui-context-menu';
const shortcuts=ctx=>{ctx.provide('shortcuts',{register:()=>()=>{},bind:()=>()=>{}});};
// Sent texts the production user-text Factory parses into the file and folder nodes.
const TEXTS=[{id:'file',text:'@"docs/a b.md"'},{id:'folder',text:'@docs/'}];

it('registers the @ source, the text rules and the file/folder text nodes; a confirmed file opens in the right sidebar',async()=>{
  const opened=[],stats=[];
  const b=await bench({plugins:[[inputTrigger,TRIGGER],[contextMenu,MENU],[reference,NAME]],
    remote:{fileReferences:{list:async()=>ok([])},sessionReferenceResolver:{candidates:async()=>ok([])},
      workspaceFiles:{stat:async(sessionId,path)=>{stats.push([sessionId,path]);return ok({kind:path.endsWith('/')?'directory':'file'});}}},
    extra:ctx=>{shortcuts(ctx);ctx.provide('sidebarRight',{openResource:address=>{opened.push(address);}});},
    root:TextNodeRoot,rootInject:()=>({texts:TEXTS})});
  try {
    expect(b.ctx.inputTriggers.live.sources.filter(source=>source.trigger==='@').map(source=>source.name)).toEqual(['reference']);
    expect(b.ctx.uiConversation.userText.rules.map(rule=>rule.id)).toEqual(expect.arrayContaining(['file','folder']));
    expect(b.host.entriesOf('conversation.user.text.node').filter(e=>e.module===NAME)
      .map(e=>[e.options.key,e.options.priority,e.locale,e.component])).toEqual([['file',100,'reference',FileReference],['folder',100,undefined,FolderReference]]);
    await tick(20);
    expect(stats.length).toBeGreaterThan(0);
    const file=document.querySelector('[data-text-node="file"]');
    const folder=document.querySelector('[data-text-node="folder"]');
    expect(file.querySelector('[data-slot="conversation.user.text.node"]').getAttribute('data-plugin')).toBe(NAME);
    expect(folder.querySelector('[data-ref-chip]')).toBeTruthy();
    const chip=file.querySelector('[role="button"], button');
    expect(chip.textContent).toContain('a b.md');
    chip.click();
    await tick();
    expect(opened).toEqual([fileAddressFor('s1',undefined,'docs/a b.md')]);
  } finally {await b.dispose();}
});

const menuBench=()=>bench({plugins:[[inputTrigger,TRIGGER],[contextMenu,MENU],[reference,NAME]],
  remote:{fileReferences:{list:async()=>ok([])},sessionReferenceResolver:{candidates:async()=>ok([])},workspaceFiles:{stat:async()=>ok({kind:'file'})}},
  extra:ctx=>{shortcuts(ctx);ctx.provide('sidebarRight',{openResource(){}});}});

it('registers the file menu provider once contextMenus and the root conversation service are up',async()=>{
  const b=await menuBench();
  try {
    // Nothing else registers a file provider in this bench: the kind comes from 'reference.file'.
    expect(b.ctx.contextMenus.registeredKinds.getSnapshot()).toEqual(['file']);
    // The composer's input facade (conversation.input.for) carries the reference insertion the row needs
    // (input/facade.ts:414-422 canInsertReferences/addReferences).
    const input=b.ctx.conversation.input.for(b.binding.ctx);
    expect([typeof input.canInsertReferences,typeof input.addReferences]).toEqual(['function','function']);
  } finally {await b.dispose();}
});

it('ends the shared file menu with Add to chat, which inserts the reference into the Session draft',async()=>{
  const b=await menuBench();
  try {
    b.sessions.sessions.list.update(draft=>{draft.byId.s1={...draft.byId.s1,cwd:'/workspace'};});
    b.ctx.contextMenus.register({id:'open',target:'file',order:100,resolve:()=>[{id:'preview',label:'Preview'}]});
    const menu=b.ctx.contextMenus.resolve({kind:'file',value:{sessionId:'s1',path:'docs/a b.md'}});
    await menu.ready;
    expect(menu.source.getSnapshot().map(row=>row.label)).toEqual(['Preview',en['menu.addToChat']]);
    expect(menu.source.getSnapshot().at(-1)).toMatchObject({separatorBefore:true,disabled:false});
    menu.select('reference.file/addToChat');
    await tick();
    expect(b.ctx.conversation.input.for(b.binding.ctx).state.getSnapshot().draft).toBe('@"/workspace/docs/a b.md" ');
    menu.dispose();
  } finally {await b.dispose();}
});
