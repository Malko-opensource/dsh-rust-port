// The composer's claimed phase and reference insertion on the real product hosts (message-feedback/registration-
// bench.js with a draft-pool draft): the input-trigger, commands and reference plugins installed after the composer.
// Original behaviour followed: input/machine.ts (SubmitMachine: claimed → begin-submit, '/' line → adjudicate, release
// follows the leading chip), input/facade.ts (beginCommand :602-625, insertReference :633-639, beginSubmit :905-950,
// sinkSerialized :826-850, addReferences :414-422), editor/keymap.ts (Escape keeps a claim), editor/runtime.ts
// (insertCommand separator rule :336-346, insertReference trailing space :315-324), reference-activation.ts (a click on
// a reference opens its owner). Known difference: the command and reference "chips" are plain text in the textarea.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {get} from 'svelte/store';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {bench,roots,tick} from './message-feedback/registration-bench.js';
import {createDraftPool} from '../../../app/src/composer/draft-pool.js';
import {createConversationSession,occurrenceOf,releaseDraftInput} from '../../../app/src/composer/conversation-session.js';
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
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();vi.unstubAllGlobals();
  document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const ok=value=>({ok:true,value});

async function claims({catalog=[{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}],execute,withReference=false,
  opened=[],uploads,list}={}) {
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
  const b=await bench({plugins,draft,remote:{commands:commandsRemote,
    fileReferences:{list:async()=>ok([{path:'docs/a.md',kind:'file'}])},sessionReferenceResolver:{candidates:async()=>ok([])},
    workspaceFiles:{stat:async()=>ok({kind:'file'})}},
    extra:ctx=>{ctx.provide('shortcuts',{register:()=>()=>{},bind:()=>()=>{}});
      ctx.provide('sidebarRight',{openResource:address=>{opened.push(address);}});}});
  cleanups.push(b.dispose);
  return {...b,draft,pool,prompts,executed,opened};
}
const textarea=()=>document.querySelector('[data-composer-card] textarea');
function type(value,caret=value.length) {
  flushSync(()=>{
    const element=textarea();
    element.value=value;
    element.setSelectionRange(caret,caret);
    element.dispatchEvent(new Event('input',{bubbles:true}));
  });
}
function key(name,init={}) {
  const event=new KeyboardEvent('keydown',{key:name,bubbles:true,cancelable:true,...init});
  flushSync(()=>textarea().dispatchEvent(event));
  return event;
}
const options=()=>[...document.querySelectorAll('[data-trigger-menu] [role="option"]')];
const pick=async label=>{
  await vi.waitFor(()=>expect(options().some(option=>option.textContent.startsWith(label))).toBe(true));
  options().find(option=>option.textContent.startsWith(label)).dispatchEvent(new MouseEvent('mousedown',{bubbles:true,cancelable:true}));
  await tick();
};
const phase=b=>b.ctx.conversation.input.for(b.binding.ctx).state.getSnapshot();

it('a picked command claims the leading token; Enter runs the claim with the text after it and sends no prompt',async()=>{
  const b=await claims();
  type('/');
  await pick('deploy');
  expect(get(b.draft).text).toBe('/deploy ');
  expect(phase(b)).toMatchObject({phase:'claimed',claim:{name:'deploy',token:'/deploy ',hint:'<target>'}});
  type('/deploy prod');
  expect(phase(b).phase).toBe('claimed');
  expect(key('Enter').defaultPrevented).toBe(true);
  await tick();
  expect(b.executed).toEqual([['s1','/deploy prod',[]]]);
  expect(b.prompts).toEqual([]);
  expect(get(b.draft)).toMatchObject({text:'',claim:null,commandPhase:null});
  expect(phase(b).phase).toBe('plain');
});

it('Backspace right after the token deletes it whole and releases the claim; Escape keeps it (keymap.ts:299-307)',async()=>{
  const b=await claims();
  type('/');
  await pick('deploy');
  type('/deploy fix',7);
  expect(key('Escape').defaultPrevented).toBe(false);
  expect(phase(b).phase).toBe('claimed');
  expect(key('Backspace').defaultPrevented).toBe(true);
  expect(get(b.draft).text).toBe(' fix');
  expect(phase(b).phase).toBe('plain');
  expect(phase(b).claim).toBeUndefined();
  // Editing the token out of shape releases it too.
  type('/');
  await pick('deploy');
  type('/deplo ');
  expect(phase(b).phase).toBe('plain');
  // Released: the line is an ordinary message again (a '/' line adjudicates, '/deplo' claims nothing).
  key('Enter');
  await tick();
  expect(b.executed).toEqual([]);
  expect(b.prompts.map(request=>request.content)).toEqual([[{type:'text',text:'/deplo'}]]);
});

it('an unclaimed / line is adjudicated on Enter: a known command runs as a claim, an unknown one is an ordinary prompt',async()=>{
  const b=await claims();
  type('/deploy staging');
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toEqual([['s1','/deploy staging',[]]]));
  expect(b.prompts).toEqual([]);
  await tick();
  expect(get(b.draft).text).toBe('');
  type('/nope hi');
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content).toEqual([{type:'text',text:'/nope hi'}]);
  expect(b.executed).toHaveLength(1);
});

it('an admitted claim clears the draft even when its handler reports an error (commands service.ts execute)',async()=>{
  const b=await claims({execute:()=>ok({commandId:'c1',result:{kind:'error',text:'no target'}})});
  type('/');
  await pick('deploy');
  type('/deploy x');
  key('Enter');
  await tick();
  expect(b.executed).toEqual([['s1','/deploy x',[]]]);
  // An admitted command reports success (the Host logs its outcome); a refused line throws.
  expect(get(b.draft).text).toBe('');
});

it('a refused claim keeps the draft and its claim, and shows the error',async()=>{
  const refused=await claims({execute:()=>({ok:false,error:{code:'x',message:'refused'}})});
  type('/');
  await pick('deploy');
  type('/deploy y');
  key('Enter');
  await tick();
  expect(get(refused.draft)).toMatchObject({text:'/deploy y',commandPhase:null});
  expect(phase(refused).phase).toBe('claimed');
  expect(refused.shared.notice.getSnapshot()).toMatchObject({level:'error'});
  expect(refused.shared.notice.getSnapshot().text).toContain('refused');
});

it('selecting an @ file candidate inserts the reference with a trailing space; Enter sends its model form; a click opens it',async()=>{
  const b=await claims({withReference:true});
  b.sessions.sessions.list.update(draft=>{draft.byId.s1={...draft.byId.s1,cwd:'/workspace'};});
  type('see @');
  await pick('a.md');
  const text=get(b.draft).text;
  expect(text).toBe('see @/workspace/docs/a.md ');
  expect(get(b.draft).occurrences).toMatchObject([{offset:4,length:text.length-5,source:'reference',appearance:'file',clipboardText:'@/workspace/docs/a.md'}]);
  // A click inside the reference opens it through its source.
  flushSync(()=>{textarea().setSelectionRange(8,8);textarea().dispatchEvent(new MouseEvent('click',{bubbles:true,button:0,detail:1}));});
  expect(b.opened).toEqual([fileAddressFor('s1','/workspace','/workspace/docs/a.md')]);
  // Typing elsewhere keeps the occurrence; Enter sends.
  type(text+'please');
  expect(get(b.draft).occurrences).toHaveLength(1);
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content.at(-1).text).toContain('docs/a.md');
});

it('a click on a known /skill token in the draft routes to its owner (reference-activation.ts)',async()=>{
  const b=await claims();
  const openedRefs=[];
  b.ctx.effect(()=>b.ctx.inputTriggers.registerSource({trigger:'/',name:'skillprobe',order:2,
    candidates:async()=>[],lexicon:()=>['dsh-x'],subscribeLexicon:()=>()=>{},
    onPick:()=>undefined,openReference:(_session,reference)=>{openedRefs.push(reference.ref);return true;}}));
  await tick();
  type('run /dsh-x now');
  flushSync(()=>{textarea().setSelectionRange(7,7);textarea().dispatchEvent(new MouseEvent('click',{bubbles:true,button:0,detail:1}));});
  expect(openedRefs).toEqual(['/dsh-x']);
  // A double click or a range selection opens nothing.
  flushSync(()=>{textarea().dispatchEvent(new MouseEvent('click',{bubbles:true,button:0,detail:2}));});
  expect(openedRefs).toHaveLength(1);
});

it('an inserted reference is sent in its owner\'s model form; one edited out of shape is no longer a reference (facade.ts:826-850)',async()=>{
  const b=await claims();
  b.ctx.effect(()=>b.ctx.inputTriggers.registerSource({trigger:'@',name:'probe',
    candidates:async()=>[{name:'R',value:'r1'}],
    onPick:()=>({insert:{source:'probe',ref:'r1',label:'R',appearance:'file',clipboardText:'@R'}}),
    codec:{serialize:ref=>Promise.resolve(`<ref>${ref}</ref>`)}}));
  type('a @');
  await pick('R');
  expect(get(b.draft).text).toBe('a @R ');
  type('a @R and more');
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content).toEqual([{type:'text',text:'a <ref>r1</ref> and more'}]);
  type('x @');
  await pick('R');
  type('x @Rz');
  // Text typed after it leaves it intact (the chip is atomic); an edit inside it removes it.
  expect(get(b.draft).occurrences).toHaveLength(1);
  type('x @z');
  expect(get(b.draft).occurrences).toEqual([]);
});

// ---- ui2l: the transaction guards of the pinned facade ----

it('a send serializing its references is frozen from Enter through settlement: a later edit is refused, not cleared (facade.ts:842)',async()=>{
  const b=await claims();
  let resolve;
  b.ctx.effect(()=>b.ctx.inputTriggers.registerSource({trigger:'@',name:'slow',candidates:async()=>[{name:'R'}],
    onPick:()=>({insert:{source:'slow',ref:'r1',label:'R',clipboardText:'@R'}}),
    codec:{serialize:ref=>new Promise(done=>{resolve=()=>done(`<${ref}>`);})}}));
  type('a @');
  await pick('R');
  type('a @R b');
  key('Enter');
  await tick();
  expect(phase(b).phase).toBe('sending');
  expect(textarea().readOnly).toBe(true);
  expect(b.draft.setText('a @R b and more')).toBe(false);
  resolve();
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content).toEqual([{type:'text',text:'a <r1> b'}]);
  await tick();
  expect(get(b.draft).text).toBe('');
  expect(phase(b).phase).toBe('plain');
});

it('a reference without a serializer settles the send as failed and keeps an editable draft; the next send goes out',async()=>{
  const prompts=[];
  const pool=createDraftPool({uploads:()=>undefined,cancel:async()=>({ok:true}),
    prompt:async request=>{prompts.push(request);return {ok:true,value:{accepted:true}};}});
  cleanups.push(()=>pool.dispose());
  const draft=pool.forSession('lone-1');
  const shared=createConversationSession({sessionId:'lone-1',draft,composer:{language:'en'}});
  cleanups.push(shared.publish());
  draft.setInput({text:'@r x',occurrences:[occurrenceOf({source:'gone',ref:'r'},0,'@r')]});
  shared.submitDraft('queue');
  await tick();
  expect(shared.notice.getSnapshot()).toMatchObject({level:'error'});
  expect(get(draft)).toMatchObject({text:'@r x',commandPhase:null});
  expect(draft.setText('hello')).toBe(true);
  shared.submitDraft('queue');
  await vi.waitFor(()=>expect(prompts).toHaveLength(1));
  expect(prompts[0].content).toEqual([{type:'text',text:'hello'}]);
});

it('a command that accepts attachments receives the captured ones serialized and releases them only on success (facade.ts:905-935)',async()=>{
  const uploads={upload:async()=>({ok:true,value:{receiptId:'rc-1'}})};
  const b=await claims({uploads,catalog:[{name:'deploy',description:'Deploy it',input:{hint:'<target>',attachments:true}}]});
  type('/');
  await pick('deploy');
  b.draft.add([new File(['x'],'notes.txt',{type:'text/plain'})]);
  await vi.waitFor(()=>expect(Object.values(get(b.draft).uploads)[0]?.status).toBe('ready'));
  type('/deploy prod');
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toHaveLength(1));
  expect(b.executed[0]).toEqual(['s1','/deploy prod',[{type:'file',receiptId:'rc-1'}]]);
  await tick();
  expect(get(b.draft).attachments).toEqual([]);
  expect(b.prompts).toEqual([]);
});

it('a pending command never executes after its Session draft is disposed: the outstanding attempt is released (hub.ts:219, facade.ts:705)',async()=>{
  let release;
  const gate=new Promise(done=>{release=done;});
  const b=await claims({list:async()=>{await gate;return ok([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);}});
  type('/deploy now');
  key('Enter');
  await tick();
  expect(phase(b).phase).toBe('adjudicating');
  b.pool.dispose();
  release();
  await tick(20);
  expect(b.executed).toEqual([]);
});

it('deleting the first of two equal reference texts removes that occurrence, not the other (projection.ts identity)',async()=>{
  const b=await claims();
  b.draft.setInput({text:'@r @r ',occurrences:[occurrenceOf({source:'s',ref:'first'},0,'@r'),occurrenceOf({source:'s',ref:'second'},3,'@r')]});
  await tick();
  flushSync(()=>{
    const element=textarea();
    element.setSelectionRange(0,3);
    element.dispatchEvent(new InputEvent('beforeinput',{inputType:'deleteContentBackward',bubbles:true,cancelable:true}));
    element.value='@r ';
    element.setSelectionRange(0,0);
    element.dispatchEvent(new Event('input',{bubbles:true}));
  });
  expect(get(b.draft).occurrences).toMatchObject([{ref:'second',offset:0,length:2}]);
  // A collapsed Backspace removes the character before the caret: inside the remaining reference, it goes.
  flushSync(()=>{
    const element=textarea();
    element.setSelectionRange(3,3);
    element.dispatchEvent(new InputEvent('beforeinput',{inputType:'deleteContentBackward',bubbles:true,cancelable:true}));
    element.value='@r';
    element.setSelectionRange(2,2);
    element.dispatchEvent(new Event('input',{bubbles:true}));
  });
  expect(get(b.draft).occurrences).toHaveLength(1);
});

it('a bare command handled while its line is adjudicated consumes its token, so a second Enter cannot run it again (commands service.ts:296)',async()=>{
  let release;
  const gate=new Promise(done=>{release=done;});
  const b=await claims({list:async()=>{await gate;return ok([{name:'foo',description:'bare'}]);}});
  type('/foo');
  key('Enter');
  await tick();
  expect(phase(b).phase).toBe('adjudicating');
  release();
  await vi.waitFor(()=>expect(b.executed).toEqual([['s1','/foo',[]]]));
  await tick();
  expect(get(b.draft).text).toBe('');
  expect(phase(b).phase).toBe('plain');
  // Consumption reports only an applied edit.
  expect(b.shared.slashActions.triggerConsumeToken({kind:'token',token:'/foo'})).toBe(false);
});

it('a typed command whose handler refuses returns to plain, while a refused picked command keeps its claim (submit-machine spec:342)',async()=>{
  const b=await claims({execute:()=>({ok:false,error:{code:'x',message:'refused'}})});
  type('/deploy x');
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toHaveLength(1));
  await tick();
  expect(get(b.draft).text).toBe('/deploy x');
  expect(phase(b).phase).toBe('plain');
});

it('the input facade publishes pinned occurrences and notifies when only they change; claimed drafts refuse quotes but take initialization',async()=>{
  const b=await claims();
  const input=b.ctx.conversation.input.for(b.binding.ctx);
  let calls=0;
  const stop=input.state.subscribe(()=>{calls++;});
  cleanups.push(stop);
  b.draft.setInput({text:'@r ',occurrences:[occurrenceOf({source:'s',ref:'r',label:'R',appearance:'file'},0,'@r')]});
  const seen=calls;
  expect(input.state.getSnapshot().occurrences).toEqual([expect.objectContaining({occurrenceId:expect.any(Number),source:'s',ref:'r',
    offset:0,length:2,label:'R',appearance:'file',clipboardText:'@r'})]);
  b.draft.setInput({occurrences:[]});
  expect(calls).toBeGreaterThan(seen);
  type('/');
  await pick('deploy');
  expect(phase(b).phase).toBe('claimed');
  expect(input.insertQuote('quoted')).toBe(false);
  expect(b.ctx.conversation.input.requestDraftInitialization(b.binding,{prompt:'fresh',whenDraftExists:'replace'})).toBe('applied');
  expect(get(b.draft).text).toBe('fresh');
});

it('an Enter that closes an IME composition does not submit: keyCode 229 and the interval after compositionend (keymap.ts:56-60)',async()=>{
  const b=await claims();
  type('hello');
  key('Enter',{keyCode:229});
  flushSync(()=>{textarea().dispatchEvent(new CompositionEvent('compositionstart',{bubbles:true}));
    textarea().dispatchEvent(new CompositionEvent('compositionend',{bubbles:true}));});
  key('Enter');
  await tick();
  expect(b.prompts).toEqual([]);
  await new Promise(done=>setTimeout(done,20));
  key('Enter');
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
});

// ---- ui2m: Codex probes ported as tests ----

const gated=(catalog)=>{let release;const gate=new Promise(done=>{release=done;});
  return {release,list:async()=>{await gate;return ok(catalog);}};};

it('a line sent after adjudication falls through sends the text captured at Enter, not a later scoped insertion (facade.ts:791)',async()=>{
  const g=gated([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);
  const b=await claims({list:g.list});
  type('/unknown');
  key('Enter');
  await tick();
  expect(phase(b).phase).toBe('adjudicating');
  const rev=b.ctx.conversation.input.for(b.binding.ctx).state.getSnapshot().draftRev;
  expect(b.shared.slashActions.triggerInsertText(' later',{start:8,end:8,draftRev:rev})).toBe(true);
  g.release();
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  expect(b.prompts[0].content).toEqual([{type:'text',text:'/unknown'}]);
});

it('a send refused for an unfinished upload reports it and keeps the draft, even after an earlier accepted send (service.ts:252)',async()=>{
  const b=await claims({uploads:{upload:()=>new Promise(()=>{})}});
  const input=b.ctx.conversation.input.for(b.binding.ctx);
  type('one');
  input.submit();
  await vi.waitFor(()=>expect(b.prompts).toHaveLength(1));
  await tick();
  b.draft.add([new File(['x'],'notes.txt',{type:'text/plain'})]);
  type('two');
  input.submit();
  await tick(20);
  expect(b.prompts).toHaveLength(1);
  expect(get(b.draft).text).toBe('two');
  expect(get(b.draft).attachments).toHaveLength(1);
  expect(b.shared.notice.getSnapshot()).toMatchObject({level:'error'});
  expect(b.shared.notice.getSnapshot().text).toContain('not finished uploading');
  expect(phase(b).phase).toBe('plain');
});

it('a command receives a staged image as its bytes (service.ts:493-499)',async()=>{
  const uploads={uploadImage:async()=>({ok:true,value:{receiptId:'stage'}}),upload:async()=>({ok:true,value:{receiptId:'f'}})};
  const b=await claims({uploads,catalog:[{name:'deploy',description:'Deploy it',input:{hint:'<target>',attachments:true}}]});
  type('/');
  await pick('deploy');
  b.draft.add([new File([new Uint8Array([137,80,78,71])],'shot.png',{type:'image/png'})]);
  await vi.waitFor(()=>expect(Object.values(get(b.draft).uploads)[0]?.status).toBe('ready'));
  type('/deploy');
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toHaveLength(1));
  expect(b.executed[0][2]).toEqual([{type:'image',mediaType:'image/png',data:'iVBORw==',name:'shot.png'}]);
});

it('ending the Session binding releases a pending adjudication: its command never executes (hub.ts:219)',async()=>{
  const g=gated([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);
  const b=await claims({list:g.list});
  type('/deploy now');
  key('Enter');
  await tick();
  expect(phase(b).phase).toBe('adjudicating');
  await b.sessions.release('s1');
  g.release();
  await tick(20);
  expect(b.executed).toEqual([]);
  expect(get(b.draft).commandPhase).toBe(null);
});

function edit(value,{start,end,inputType,caret=value.length}) {
  flushSync(()=>{
    const element=textarea();
    element.setSelectionRange(start,end);
    element.dispatchEvent(new InputEvent('beforeinput',{inputType,bubbles:true,cancelable:true}));
    element.value=value;
    element.setSelectionRange(caret,caret);
    element.dispatchEvent(new Event('input',{bubbles:true}));
  });
}

it('a paste of the same text over a reference replaces it; undo brings the reference back with its text',async()=>{
  const b=await claims();
  b.draft.setInput({text:'@r x',occurrences:[occurrenceOf({source:'s',ref:'one'},0,'@r')]});
  await tick();
  edit('@r x',{start:0,end:2,inputType:'insertFromPaste',caret:2});
  expect(get(b.draft).occurrences).toEqual([]);
  edit('@r x',{start:2,end:2,inputType:'historyUndo'});
  expect(get(b.draft).occurrences).toMatchObject([{ref:'one',offset:0}]);
});

it('an edit report the texts do not confirm never reattaches a reference to the wrong text (composition, autocorrect)',async()=>{
  const b=await claims();
  b.draft.setInput({text:'@r @r ',occurrences:[occurrenceOf({source:'s',ref:'first'},0,'@r'),occurrenceOf({source:'s',ref:'second'},3,'@r')]});
  await tick();
  // The browser removed the first '@r ' while the report names the caret at the end.
  edit('@r ',{start:6,end:6,inputType:'insertReplacementText'});
  expect(get(b.draft).occurrences.map(item=>item.ref)).not.toContain('first');
});

it('a picked command restores in a Session only through that Session\'s own resolver; a moved claim is not carried',async()=>{
  const b=await claims();
  b.draft.setInput({text:'/deploy x'});
  await b.shared.restoreCommand('/deploy ');
  expect(phase(b)).toMatchObject({phase:'claimed',claim:{name:'deploy'}});
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toEqual([['s1','/deploy x',[]]]));
});

it('removing a reference advances the draft revision; a plain replacement drops the chip; a typed command exposes its in-flight claim',async()=>{
  const g=gated([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);
  const b=await claims({list:g.list,execute:()=>new Promise(()=>{})});
  const input=b.ctx.conversation.input.for(b.binding.ctx);
  b.draft.setInput({text:'@r ',occurrences:[occurrenceOf({source:'s',ref:'r'},0,'@r')]});
  const before=input.state.getSnapshot().draftRev;
  b.draft.setInput({occurrences:[]});
  expect(input.state.getSnapshot().draftRev).not.toBe(before);
  g.release();
  type('/');
  await pick('deploy');
  type('/deploy x');
  expect(phase(b).phase).toBe('claimed');
  input.setDraft('/deploy y');
  expect(phase(b).phase).toBe('plain');
  expect(phase(b).claim).toBeUndefined();
  key('Enter');
  await vi.waitFor(()=>expect(b.executed).toHaveLength(1));
  expect(phase(b)).toMatchObject({phase:'submitting',claim:{name:'deploy'}});
});

// ---- ui2n ----

it('a Session reached only through conversation.input.for(scope) releases its pending command when that binding ends',async()=>{
  const g=gated([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);
  const b=await claims({list:g.list});
  const other=b.sessions.binding('s2');
  const input=b.ctx.conversation.input.for(other.ctx);
  input.setDraft('/deploy now');
  input.submit();
  await tick();
  expect(input.state.getSnapshot().phase).toBe('adjudicating');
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
  draft.setText('hi');
  shared.submitDraft('queue');
  releaseDraftInput(draft);
  await tick(10);
  expect(prompts).toEqual([]);
  expect(get(draft)).toMatchObject({text:'hi',commandPhase:null});
});

it('a destination whose claim a move cleared without changing its text no longer runs that claim on Enter',async()=>{
  const g=gated([{name:'deploy',description:'Deploy it',input:{hint:'<target>'}}]);
  g.release();
  const b=await claims({list:g.list});
  type('/');
  await pick('deploy');
  type('/deploy x');
  expect(phase(b).phase).toBe('claimed');
  // What moveDraft writes into the destination: the incoming plain draft with the same spelling.
  b.draft.setInput({text:'/deploy x',claim:null,occurrences:[]});
  expect(phase(b).phase).toBe('plain');
  key('Enter');
  // A plain '/' line is adjudicated first; the stale claim would have gone straight to submitting.
  expect(phase(b).phase).toBe('adjudicating');
});

it('an unconfirmed edit never sends a reference the user may have deleted: a repeated spelling becomes plain text',async()=>{
  const b=await claims();
  b.draft.setInput({text:'@r @r ',occurrences:[occurrenceOf({source:'s',ref:'first'},0,'@r')]});
  await tick();
  edit('@r ',{start:6,end:6,inputType:'insertReplacementText'});
  expect(get(b.draft).occurrences).toEqual([]);
});

it('an accepted send clears the undo history (facade.ts:813)',async()=>{
  const b=await claims();
  type('hello');
  expect(get(b.draft).history?.entries.length).toBeGreaterThan(0);
  b.ctx.conversation.input.for(b.binding.ctx).submit();
  await tick(10);
  expect(get(b.draft).text).toBe('');
  // The history starts over at the committed document: the sent text is no longer an undo state.
  expect((get(b.draft).history?.entries ?? []).map(entry=>entry.text)).not.toContain('hello');
});
