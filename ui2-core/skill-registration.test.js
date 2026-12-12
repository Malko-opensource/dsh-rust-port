// Registration: app/src/skill/index.js on the product registry (message-feedback/registration-bench.js: real
// SlotRegistry, product locale, real UiSession over session-bench.js, the composer half providing `uiConversation`),
// after app/src/input-trigger and app/src/commands (W2) and app/src/tool/plugin.js (W1; declares the keyed
// `tool.call.toolview` under its `tool-call` Chat node). Checks: (1) the skill row claims `skill` calls inside the
// tool-call node (key 'skill', locale 'skill') and discloses the instructions; (2) the '/' `skill` source joins the
// trigger registry after the commands source (no order, as in ui-commands service.ts:118 / order 2), lists the Session's catalog through remote.skills (one
// fetch per Session) and the `/name` reference rule joins uiConversation.userText; the keyed
// `conversation.user.text.node` entry 'skill' (priority 100) renders in a declaring test root (no product entry
// declares that slot) and opens the skill file in the right sidebar.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {stubBrowserApis} from './client-ui-voice-input-helpers.js';
import {bench,roots,tick} from './message-feedback/registration-bench.js';
import * as inputTrigger from '../../../app/src/input-trigger/index.js';
import * as commands from '../../../app/src/commands/index.js';
import * as tool from '../../../app/src/tool/plugin.js';
import * as skill from '../../../app/src/skill/index.js';
import SkillRow from '../../../app/src/skill/SkillRow.svelte';
import SkillReference from '../../../app/src/skill/SkillReference.svelte';
import {fileAddressFor} from '../../../app/src/ported/packages/util/workspace-path/src/index.ts';
import {en,NS} from '../../../app/src/ported/packages/client/ui-skill/src/client/locales.ts';
import ToolRoot from './ui-tool/RootProbe.svelte';
import TextNodeRoot from './reference/TextNodeRoot.svelte';
import {result,text} from './ui-tool/kit.js';

const TRIGGER='@deepseek-ai/dsh-client-ui-input-trigger';
const COMMANDS='@deepseek-ai/dsh-client-ui-commands';
const NAME='@deepseek-ai/dsh-client-ui-skill';
beforeEach(()=>{stubBrowserApis(vi);Element.prototype.scrollIntoView=()=>{};});
afterEach(async()=>{vi.unstubAllGlobals();document.body.replaceChildren();for(const root of roots.splice(0)) await root.fiber.dispose?.();});
const ok=value=>({ok:true,value});
const SKILLS=[{name:'dsh-manage-issues',description:'Issue workflow',modelInvocable:true,path:'.agents/skills/dsh-manage-issues/SKILL.md'},
  {name:'release',description:'Cut a release',modelInvocable:false,path:'.agents/skills/release/SKILL.md'}];
function remoteOf(log) {
  return {commands:{list:async()=>ok([]),execute:async()=>ok({commandId:'c',result:{kind:'success'}})},
    skills:{list:async request=>{log.push(['list',request]);return ok({skills:SKILLS});}}};
}
const plugins=[[inputTrigger,TRIGGER],[commands,COMMANDS],[tool,tool.name],[skill,NAME]];
const node=root=>({key:'tool:'+root.callId,kind:'tool-call',id:root.callId,target:'chat',anchorSeq:2,location:{kind:'session'},visibility:'visible',data:{root}});

it('claims skill calls inside the tool-call node through the keyed toolview outlet',async()=>{
  const log=[];
  const call=result('skill',{name:'dsh-manage-issues'},{content:text('Follow the issue workflow.')});
  // Without the composer half (whose Chat view also declares `conversation.chat.node`, as in ui2-core's chat mode) the
  // root declares the Chat node slot; uiConversation is a stand-in here (the real one is in the next test).
  const b=await bench({plugins,remote:remoteOf(log),withConversation:false,
    extra:ctx=>{ctx.provide('sidebarRight',{openResource(){}});ctx.provide('uiConversation',{userText:{register:()=>()=>{}}});},
    root:ToolRoot,rootInject:()=>({nodes:[node(call)],owner:{cwd:'/work',openFile(){},inspectCall(){},loadImage:()=>Promise.reject(new Error('unused'))}}),
    children:{'conversation.chat.node':{kind:'keyed',scope:'session'}}});
  try {
    expect(b.host.entriesOf('tool.call.toolview').filter(e=>e.module===NAME).map(e=>[e.options.key,e.locale,e.component]))
      .toEqual([['skill',NS,SkillRow]]);
    const probe=document.querySelector('[data-probe-node="tool:c1"]');
    const view=probe.querySelector('[data-slot="tool.call.toolview"]');
    expect(view.getAttribute('data-plugin')).toBe(NAME);
    const row=view.querySelector('[data-tool="skill"]');
    expect(row.getAttribute('data-state')).toBe('ok');
    const disclosure=row.querySelector('[role="button"]');
    expect(disclosure.textContent).toBe(en['row.title']+'dsh-manage-issues');
    disclosure.click();
    await tick();
    expect(row.querySelector(`[aria-label="${en['row.instructions']}"]`).textContent).toBe(en['row.instructions']+'Follow the issue workflow.');
  } finally {await b.dispose();}
});

it('adds the / skill source after commands, the /name rule, and the skill text node that opens its file',async()=>{
  const log=[],opened=[];
  const b=await bench({plugins,remote:remoteOf(log),extra:ctx=>{ctx.provide('sidebarRight',{openResource:address=>{opened.push(address);}});},
    root:TextNodeRoot,rootInject:()=>({nodes:[{node:{id:'skill',start:0,end:18,data:{name:'dsh-manage-issues'}},raw:'/dsh-manage-issues'}]}),
    children:{'conversation.user.text.node':{kind:'keyed',scope:'session'}}});
  try {
    expect(b.ctx.inputTriggers.live.sources.filter(source=>source.trigger==='/').map(source=>[source.name,source.order]))
      .toEqual([['command',undefined],['skill',2]]);
    const source=b.ctx.inputTriggers.live.sources.find(source=>source.name==='skill');
    const signal=new AbortController().signal;
    expect(await source.candidates({sessionId:'s1'},{query:'',signal})).toEqual([
      {name:'dsh-manage-issues',description:'Issue workflow'},{name:'release',description:`${en['menu.userOnly']} · Cut a release`}]);
    await source.candidates({sessionId:'s1'},{query:'rel',signal});
    expect(log).toEqual([['list',{sessionId:'s1'}]]);
    expect(b.ctx.uiConversation.userText.rules.map(rule=>rule.id)).toContain('skill');
    expect(b.host.entriesOf('conversation.user.text.node').filter(e=>e.module===NAME).map(e=>[e.options.key,e.options.priority,e.component]))
      .toEqual([['skill',100,SkillReference]]);
    const chip=document.querySelector('[data-text-node="skill"] [data-ref-chip]');
    expect(chip.textContent).toContain('/dsh-manage-issues');
    chip.click();
    await tick();
    expect(opened).toEqual([fileAddressFor('s1',undefined,'.agents/skills/dsh-manage-issues/SKILL.md')]);
  } finally {await b.dispose();}
});
