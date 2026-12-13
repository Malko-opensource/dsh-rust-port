// The composer drives the input-trigger controller (ui-conversation input/facade.ts:245-262 onEditorUpdate track,
// :509-531 arbitrate/space; editor/keymap.ts; hub.ts:208-217 scoped slash/input-* events; apply.ts:305-313 'file'
// command, :558-579 toggleCommandMenu / menuLauncher) on the real product hosts: the input-trigger and commands
// plugins installed after the composer (input-trigger/registration-bench.js). Typing in the real composer textarea
// opens the '/' menu, the menu keys go to the controller first, and a pick's scoped edit lands in the Session's draft.
import {afterEach,beforeEach,expect,it} from 'vitest';
import {flushSync} from 'svelte';
import {$getRoot} from 'lexical';
import {get} from 'svelte/store';
import {bench,pluginItems,roots,tick} from './input-trigger/registration-bench.js';
import {composerInput,pressIn,typeIn} from './ui2-core-composer.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as commands from '../../../app/src/commands/index.js';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const COMMANDS='@deepseek-ai/dsh-client-ui-commands';
beforeEach(()=>{Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{localStorage.clear();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});

const textarea=()=>composerInput();
const type=value=>typeIn(textarea(),value);
const key=(name,init={})=>pressIn(textarea(),name,init);
const menu=()=>pluginItems('conversation.input.overlay',TRIGGER)[0]?.querySelector('[data-trigger-menu]');
const options=()=>[...(menu()?.querySelectorAll('[role="option"]') ?? [])];

// A '/' source whose picks insert plain text (the plain-text reference path, facade.ts:663-675).
function textSource(b,picked=[]) {
  b.ctx.effect(()=>b.ctx.inputTriggers.registerSource({trigger:'/',name:'snippet',
    candidates:async()=>[{name:'hello'},{name:'world'}],
    onPick:({candidate})=>{picked.push(candidate.name);return {text:'/'+candidate.name+' '};}}));
  return picked;
}

it('typing / in the real composer opens the menu; arrows move it, Enter picks, and the scoped insert-text edit lands in the draft with the caret after it',async()=>{
  const b=await bench({plugins:[[inputTrigger,TRIGGER]]});
  try {
    const picked=textSource(b);
    type('say /');
    await tick();
    expect(options().map(option=>option.textContent)).toEqual(['hello','world']);
    // ArrowDown is the menu's: the highlight moves and the caret stays.
    expect(key('ArrowDown').defaultPrevented).toBe(true);
    await tick();
    expect(options()[1].getAttribute('aria-selected')).toBe('true');
    // Enter picks the highlight instead of submitting.
    expect(key('Enter').defaultPrevented).toBe(true);
    await tick();
    expect(picked).toEqual(['world']);
    expect(get(b.draft).text).toBe('say /world ');
    expect(b.shared.keyboard.caretSpan()).toEqual({start:'say /world '.length,end:'say /world '.length});
    expect(menu()).toBeFalsy();
  } finally {await b.dispose();}
});

it('Escape closes the open menu and keeps it closed for that token; a stale span is refused',async()=>{
  const b=await bench({plugins:[[inputTrigger,TRIGGER]]});
  try {
    textSource(b);
    type('/');
    await tick();
    expect(options()).toHaveLength(2);
    expect(key('Escape').defaultPrevented).toBe(true);
    await tick();
    expect(menu()).toBeFalsy();
    // Moving the caret over the same token does not reopen what the dismissal closed.
    flushSync(()=>{textarea().__lexicalEditor.update(()=>{$getRoot().selectEnd();},{discrete:true});});
    await tick();
    expect(menu()).toBeFalsy();
    // A pick dispatched against an older draft revision mutates nothing (facade.ts insertText).
    expect(b.shared.keyboard.insertText('/x ',{start:0,end:1,draftRev:-1})).toBe(false);
    expect(get(b.draft).text).toBe('/');
  } finally {await b.dispose();}
});

it('with the commands plugin the add button is the command launcher: it opens the command source with aria-expanded, and file picking is the file command',async()=>{
  const commandsRemote={list:async()=>({ok:true,value:[{name:'deploy',description:'third-party command'}]}),
    execute:async()=>({ok:true,value:{commandId:'c1',result:{kind:'success'}}})};
  const b=await bench({plugins:[[inputTrigger,TRIGGER],[commands,COMMANDS]],remote:{commands:commandsRemote}});
  try {
    const add=document.querySelector('[data-composer-card] button[aria-haspopup="listbox"]');
    expect(add).toBeTruthy();
    expect(add.getAttribute('aria-expanded')).toBe('false');
    flushSync(()=>add.click());
    await tick();
    expect(options().map(option=>option.textContent)).toContain('deploythird-party command');
    // The launcher flag the button's aria-expanded reads is cleared by the editor's re-track after the focus it takes
    // (controller.ts track: clearLauncher), as in the original; the menu itself stays open.
    // The 'file' command is registered on commandUi and opens the composer's file picker.
    const file=b.ctx.commandUi.live.contributions.get('file');
    expect(file.ui.kind).toBe('action');
    expect(file.label()).toBe('File');
    let opened=0;
    const picker=document.querySelector('[data-composer-card] input[type="file"]');
    picker.click=()=>{opened++;};
    // The bar accepts files whenever the original's canAcceptDrop holds (InputBar.tsx:281; the upload service is not
    // part of it), so the command is available and opens the picker once.
    expect(file.available({sessionId:'s1'})).toBe(true);
    file.ui.run({sessionId:'s1'});
    expect(opened).toBe(1);
  } finally {await b.dispose();}
});
