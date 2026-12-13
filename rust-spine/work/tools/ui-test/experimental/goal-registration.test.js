// ui-goal registration: the port (app/src/goal/plugin.js) loads as the Loader loads it on a real SlotRegistry with the
// product locale and a real UiSession over session-bench.js, after the product ui-conversation half (uiConversation:
// its Definition and UserText registries, the `conversation.content` Factory with the `conversation.input.dock` list)
// and the ui-chat half (the Chat target, the keyed `conversation.chat.node` slot). Remotes are stubs.
// - The 'goal' dock entry renders inside the product composer's input dock beside the queue entry.
// - A `/goal` command/run becomes a 'command-input' Chat Node through the plugin's Definition and renders through the
//   keyed chat node slot, its text through the user text Factory stand-in (the product transcript has no renderChatNode call for that key: host position for the lead).
// - The 'command' user text node renders inside the `conversation.user.text` Factory stand-in
//   (secret-mask/user-text-factory.js; the product has no such Factory).
import {afterEach,expect,it,vi} from 'vitest';
import {flushSync} from 'svelte';
import {bench,slot,tick} from './plan/registration-bench.js';
import * as goal from '../../../app/src/goal/plugin.js';
import * as userTextFactory from './secret-mask/user-text-factory.js';
import GoalDock from '../../../app/src/goal/GoalDock.svelte';
import GoalCommandInputView from '../../../app/src/goal/GoalCommandInputView.svelte';
import GoalCommandReference from '../../../app/src/goal/GoalCommandReference.svelte';
import {goalCommandInputDefinition} from '../../../app/src/client-modules/packages/client/ui-goal/src/client/goal-command-input.js';
import {at} from './ui2-core-history.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/index.ts';

const cleanups=[];
afterEach(async()=>{for(const cleanup of cleanups.splice(0).reverse()) await cleanup();document.body.replaceChildren();
  vi.unstubAllGlobals();});
vi.stubGlobal('ResizeObserver',class {observe(){} unobserve(){} disconnect(){}});
// The host-confirmed command facts of a sent '/goal ship it' (UserTextInput facts.commands).
const FACTS={commands:[{start:0,end:5,name:'goal'}]};
const PROJECTION={goal:{id:'g-1',revision:3,objective:'Ship it',phase:'active',maxGoalRounds:8},roundsStarted:1,createdAt:10,updatedAt:20};
function goalsRemote() {
  const calls=[];
  const answer=name=>async(...args)=>{calls.push([name,...args]);return {ok:true,value:{ref:{id:'g-1',revision:3}}};};
  return {calls,goals:{get:async()=>({ok:true,value:{id:'g-1',revision:3,activation:'armed'}}),
    edit:answer('edit'),pause:answer('pause'),resume:answer('resume'),clear:answer('clear')}};
}

it('loads on the real registry: inject list, Definition and UserText rule, dock / chat node / user text entries, dictionaries',async()=>{
  expect(goal.inject).toEqual(['slots','sessions','remote','remote.goals','locale','uiConversation']);
  const remote=goalsRemote();
  const b=await bench({plugins:[userTextFactory,goal],remote:{goals:remote.goals}});
  cleanups.push(b.dispose);
  const service=b.ctx.get('uiConversation');
  expect(service.events.entries()).toContain(goalCommandInputDefinition);
  expect(service.userText.createEvaluator()({text:'/goal ship it',facts:FACTS}).map(node=>node.id)).toContain('command');
  expect(b.host.entriesOf('conversation.input.dock').find(entry=>entry.options.id==='goal'))
    .toMatchObject({component:GoalDock,module:goal.name,options:{id:'goal',order:10},locale:'goal'});
  expect(b.host.entriesOf('conversation.chat.node').find(entry=>entry.options.key==='command-input'))
    .toMatchObject({component:GoalCommandInputView,module:goal.name,locale:'goal'});
  expect(b.host.entriesOf('conversation.user.text.node').find(entry=>entry.options.key==='command'))
    .toMatchObject({component:GoalCommandReference,module:goal.name,options:{priority:100}});
  expect(b.ctx.get('locale').bind('goal')('action.edit')).toBeTruthy();
  await b.fibers.at(-1).dispose();
  expect(b.host.entriesOf('conversation.input.dock').find(entry=>entry.options.id==='goal')).toBeUndefined();
  expect(service.events.entries()).not.toContain(goalCommandInputDefinition);
});

it('renders the GoalBar in the product input dock from the goal projection and pauses through remote.goals',async()=>{
  const remote=goalsRemote();
  const b=await bench({plugins:[goal],remote:{goals:remote.goals}});
  cleanups.push(b.dispose);
  b.binding.session.projections.faceOf('goal').set(PROJECTION);
  await tick(10);
  const dock=slot('conversation.input.dock');
  const item=dock.querySelector(`[data-plugin="${goal.name}"]`);
  expect(item).toBeTruthy();
  const bar=item.querySelector('[data-goal-bar]');
  expect(bar.textContent).toContain('Ship it');
  const t=b.ctx.get('locale').bind('goal');
  const pause=bar.querySelector(`button[aria-label="${t('action.pause')}"]`);
  expect(pause).toBeTruthy();
  flushSync(()=>pause.click());
  await tick(5);
  expect(remote.calls).toEqual([['pause','s1',{id:'g-1',revision:3}]]);
  // The dock sits above the composer bar (ConversationContent.tsx:171-180).
  expect(dock.compareDocumentPosition(slot('conversation.composer.bar'))&Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
});

it('projects /goal into a command-input Chat Node rendered through the keyed chat node slot',async()=>{
  const remote=goalsRemote();
  // The probe's Node source relays the Chat target's command-input Node once the target exists.
  const node=createSnapshotStore(undefined);
  const find=target=>target.getSnapshot()?.nodes.values().find(value=>value.kind==='command-input');
  const b=await bench({plugins:[userTextFactory,goal],remote:{goals:remote.goals},mode:'chatNode',owner:{hooks:{node}},main:false,
    children:{'conversation.chat.node':{kind:'keyed',scope:'session'}}});
  cleanups.push(b.dispose);
  b.sessions.retainInfo('s1').set({referenceCount:1,retainedBy:{mainView:1},retainedFacets:{conversation:1}});
  const binding=b.ctx.get('uiConversation').binding('s1');
  binding.activate('chat');
  const chatTarget=binding.target('chat');
  const unsubscribe=chatTarget.subscribe(()=>node.set(find(chatTarget)));
  cleanups.push(unsubscribe);
  b.binding.eventSource.append(at(1,'turn/start',{turn:1}));
  b.binding.eventSource.append(at(2,'command/run',{commandId:'command-goal',name:'goal',args:' ship it',source:{kind:'user'}}));
  await expect.poll(()=>node.getSnapshot()?.data.text).toBe('/goal ship it');
  await tick(10);
  const outlet=document.querySelector('[data-probe-node] [data-slot="conversation.chat.node"]');
  expect(outlet.getAttribute('data-plugin')).toBe(goal.name);
  const group=outlet.querySelector('[data-command-input]');
  expect(group.textContent).toBe('/goal ship it');
  expect([...group.querySelectorAll('[data-ref-chip]')].map(chip=>[chip.getAttribute('data-ref-chip'),chip.textContent]))
    .toEqual([['command','/goal']]);
});

it('renders the /goal command reference inside the user text Factory',async()=>{
  const b=await bench({plugins:[userTextFactory,goal],remote:{goals:goalsRemote().goals},mode:'userText',owner:{text:'/goal ship it',facts:FACTS}});
  cleanups.push(b.dispose);
  const root=document.querySelector('[data-probe-user-text]');
  const command=[...root.querySelectorAll('[data-slot="conversation.user.text.node"]')].find(item=>item.getAttribute('data-plugin')===goal.name);
  expect(command.querySelector('[data-ref-chip="command"]').textContent).toBe('/goal');
  expect(root.textContent).toBe('/goal ship it');
});
