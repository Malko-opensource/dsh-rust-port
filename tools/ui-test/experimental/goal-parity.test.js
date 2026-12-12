// Parity of the ui-goal port: the ORIGINAL React components (packages/client/ui-goal/src/client/GoalBar.tsx,
// GoalCommandInputView.tsx, GoalCommandReference.tsx @ 841f76d) and app/src/goal/*.svelte get the same props and the
// same interactions; normalized DOM (portaled tooltips included) and the action calls are compared after every step.
// The cases replay all 19 cases of tests/goalbar.client.spec.tsx, the 2 'GoalDock adapter' cases of
// tests/browser-plugin.client.spec.tsx and the 4 render cases of tests/goal-command-input.client.spec.tsx (same data,
// clicks, keys, text changes, rerenders and promise settlements), each with the spec's own expectations checked on the
// port's DOM. The command input's `conversation.user.text` Factory is the original component fixture on the React side
// and goal/UserTextFixture.svelte (same rules, ported node components) on a real SlotRegistry on the Svelte side; the
// React side carries the Factory outlet anchor the product dispatcher emits.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {readFileSync} from 'node:fs';
import {afterEach,describe,expect,it,vi} from 'vitest';
import {both,run,click,keydown,typeInto,loadReact} from './experimental-ui-kit.js';
import {Context} from '../../../app/src/ported/vendor/cordis/src/index.js';
import {SlotRegistry} from '../../../app/src/client-modules/packages/client/ui-renderer/src/client/registry.js';
import {slotEnvironment} from '../../../app/src/slot-elements.js';
import {boundRenderFactorySlot} from '../../../app/src/slot-dispatch.js';
import {UserTextRegistry} from '../../../app/src/client-modules/packages/client/ui-conversation/src/client/conversation/user-text-registry.js';
import {collapseWhitespaceRule,trimWhitespaceRule} from '../../../app/src/client-modules/packages/client/ui-conversation/src/client/user-text/whitespace-rules.js';
import {sessionReferenceRule} from '../../../app/src/client-modules/packages/client/ui-conversation/src/client/user-text/session-reference-rule.js';
import {makeTranslate} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {GoalBar as OriginalBar,GoalDock as OriginalDock} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-goal/src/client/GoalBar.tsx';
import {GoalCommandInputView as OriginalInput} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-goal/src/client/GoalCommandInputView.tsx';
import {GoalCommandReference as OriginalReference} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-goal/src/client/GoalCommandReference.tsx';
import {createUserTextFixture} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/tests/user-text-component-fixture.client.tsx';
import {quoteRule} from '../../../../dsh-rust-port-checks/original-841f76d/packages/session/message-quotes/src/client/quote-rule.ts';
import {skillReferenceRule} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-skill/src/client/user-text-rules.ts';
import {fileReferenceRule,folderReferenceRule} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-reference/src/client/user-text-rules.ts';
import * as originalLocales from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-goal/src/client/locales.ts';
import GoalBar from '../../../app/src/goal/GoalBar.svelte';
import GoalDock from '../../../app/src/goal/GoalDock.svelte';
import GoalCommandInputView from '../../../app/src/goal/GoalCommandInputView.svelte';
import GoalCommandReference from '../../../app/src/goal/GoalCommandReference.svelte';
import {createSecretRule} from '../../../app/src/secret-mask/secret-rule.js';
import {goalCommandReferenceRule} from '../../../app/src/client-modules/packages/client/ui-goal/src/client/user-text-rules.js';
import * as locales from '../../../app/src/ported/packages/client/ui-goal/src/client/locales.ts';
import UserTextFixture from './goal/UserTextFixture.svelte';

// jsdom has no ResizeObserver; both InlineEditors observe the textarea for refitting (InlineEditor.tsx:40).
globalThis.ResizeObserver??=class {observe(){} unobserve(){} disconnect(){}};
const ORIGINAL=ORIGINAL_ROOT+'/packages/client/ui-goal/src/';
afterEach(()=>{vi.useRealTimers();document.body.replaceChildren();});
const t=makeTranslate(locales.zh,commonZh);
const same=([expected,actual])=>expect(actual).toEqual(expected);
const makeGoal=(over={})=>({id:'g1',revision:1,objective:'Ship the redesign',phase:'active',maxGoalRounds:4,...over});
const OK={ok:true,value:undefined};
/** Actions that log their calls; `answers[name]` (a function returning a promise) overrides the default success. */
function actions(log,answers={}) {
  const verb=name=>(...args)=>{log.push(name+' '+JSON.stringify(args));return (answers[name]??(()=>Promise.resolve(OK)))(...args);};
  return {onEdit:verb('onEdit'),onPause:verb('onPause'),onResume:verb('onResume'),onClear:verb('onClear')};
}
const barProps=(goal,activation,answers)=>(framework,log)=>({goal,...activation===undefined?{}:{activation},...actions(log,answers),t});
const labels=({queryAll})=>queryAll('button').map(button=>button.getAttribute('aria-label'));
const button=name=>`button[aria-label="${name}"]`;
const BOX='textarea[aria-label="目标内容"]';
const rerender=(goal)=>[`rerender ${goal===null?'null':goal.id}`,({update})=>update({goal})];
const expectText=(text,present=true)=>['expect '+text,({target})=>{
  expect(document.body.textContent.includes(text)).toBe(present);void target;}];
const keyEvent=(key,init={})=>['keydown '+key+JSON.stringify(init),async({query,dispatch,log})=>{
  dispatch(()=>{const event=new KeyboardEvent('keydown',{key,bubbles:true,cancelable:true,...init});
    query(BOX).dispatchEvent(event);log.push('prevented '+event.defaultPrevented);});
}];
const deferred=()=>{let resolve;const promise=new Promise(r=>{resolve=r;});return {promise,resolve};};

describe('GoalBar parity (goalbar.client.spec.tsx)',()=>{
  it('carries the original dictionaries and CSS modules',()=>{
    expect(locales).toEqual(originalLocales);
    for(const file of ['GoalBar.module.css','GoalCommandInputView.module.css'])
      expect(readFileSync('app/src/ported/packages/client/ui-goal/src/client/'+file,'utf8')).toBe(readFileSync(ORIGINAL+'client/'+file,'utf8'));
  });

  it('renders nothing while loading, absent, or when the goal is complete',async()=>{
    for(const goal of [undefined,null,makeGoal({phase:'complete'})]) {
      const result=await both(OriginalBar,GoalBar,barProps(goal),[]);
      same(result);
      expect(result[1][0].root).toEqual([]);
    }
  });

  it('active goal: goal glyph, label, objective, edit and clear actions',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal()),[
      expectText('进行中的目标'),expectText('Ship the redesign'),['clear',click(button('清除目标'))],
      ['calls',({log})=>{expect(log.filter(entry=>entry.startsWith('onClear'))).toHaveLength(1);}],
    ]));
  });

  it('single-flights rapid clear clicks and hides the committed goal before its projection catches up',async()=>{
    const gates={react:deferred(),svelte:deferred()};
    let framework;
    const props=(fw,log)=>{framework=fw;return barProps(makeGoal(),undefined,{onClear:()=>gates[fw].promise})(fw,log);};
    same(await both(OriginalBar,GoalBar,props,[
      ['double click',({query,dispatch})=>{dispatch(()=>{query(button('清除目标')).click();query(button('清除目标')).click();});}],
      ['pending',({query,log})=>{expect(log.filter(entry=>entry.startsWith('onClear'))).toHaveLength(1);expect(query(button('清除目标')).disabled).toBe(true);}],
      ['resolve',async()=>{gates[framework].resolve(OK);await Promise.resolve();}],
      ['hidden',({target})=>{expect(target.children).toHaveLength(0);}],
      rerender(makeGoal({id:'g2',objective:'Next goal'})),expectText('Next goal'),
    ]));
  });

  it('edit swaps the strip for a prefilled form; Enter saves, empty stays disabled',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal()),[
      ['edit',click(button('编辑目标'))],
      ['prefilled',({query})=>{expect(query(BOX).value).toBe('Ship the redesign');}],
      ['blank',typeInto(BOX,'   ')],
      ['save disabled',({query})=>{expect(query(button('保存目标')).disabled).toBe(true);}],
      ['type',typeInto(BOX,'Ship v2')],
      keyEvent('Enter'),
      ['saved',({log})=>{expect(log).toContain('onEdit ["Ship v2"]');}],
      expectText('进行中的目标'),
    ]));
  });

  it('edits a multi-line objective: Shift+Enter and IME confirmation do not save',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal({objective:'Line one\nLine two'})),[
      ['edit',click(button('编辑目标'))],
      ['prefilled',({query})=>{expect(query(BOX).value).toBe('Line one\nLine two');}],
      keyEvent('Enter',{shiftKey:true}),keyEvent('Enter',{isComposing:true}),keyEvent('Enter',{keyCode:229}),
      ['not saved',({log})=>{expect(log.some(entry=>entry.startsWith('onEdit'))).toBe(false);}],
      ['type',typeInto(BOX,'Line one\nLine three')],
      keyEvent('Enter'),
      ['saved',({log})=>{expect(log).toContain('prevented true');expect(log).toContain('onEdit ["Line one\\nLine three"]');}],
    ]));
  });

  it('Esc cancels the edit without calling onEdit',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal()),[
      ['edit',click(button('编辑目标'))],keyEvent('Escape'),
      ['not saved',({log})=>{expect(log.some(entry=>entry.startsWith('onEdit'))).toBe(false);}],expectText('进行中的目标'),
    ]));
  });

  it('the cancel button exits the form and drops the draft (re-edit starts from the objective)',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal()),[
      ['edit',click(button('编辑目标'))],['type',typeInto(BOX,'abandoned draft')],['cancel',click(button('取消编辑'))],
      expectText('进行中的目标'),['edit again',click(button('编辑目标'))],
      ['prefilled',({query})=>{expect(query(BOX).value).toBe('Ship the redesign');}],
    ]));
  });

  it('Enter with a blank draft neither saves nor closes the form',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal()),[
      ['edit',click(button('编辑目标'))],['blank',typeInto(BOX,'   ')],keyEvent('Enter'),
      ['open',({query,log})=>{expect(query(BOX)).not.toBeNull();expect(log.some(entry=>entry.startsWith('onEdit'))).toBe(false);}],
    ]));
  });

  it('active goal: the pause action follows edit and clear, and pauses',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal(),'armed'),[
      ['order',context=>{expect(labels(context)).toEqual(['编辑目标','清除目标','暂停目标']);}],
      ['pause',click(button('暂停目标'))],['called',({log})=>{expect(log).toContain('onPause []');}],
    ]));
  });

  it('active goal with unknown activation: keeps a disabled pause after edit and clear',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal()),[
      ['order',context=>{expect(labels(context)).toEqual(['编辑目标','清除目标','暂停目标']);
        expect(context.query(button('暂停目标')).hasAttribute('disabled')).toBe(true);}],
    ]));
  });

  it('active disarmed goal: resume instead of pause',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal(),'disarmed'),[
      expectText('待继续的目标'),expectText('已暂停的目标',false),['resume',click(button('恢复目标'))],
      ['called',({log,query})=>{expect(log).toContain('onResume []');expect(query(button('暂停目标'))).toBeNull();}],
    ]));
  });

  it('paused goal: resume after edit and clear',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal({phase:'paused'})),[
      expectText('已暂停的目标'),['order',context=>{expect(labels(context)).toEqual(['编辑目标','清除目标','恢复目标']);}],
      ['resume',click(button('恢复目标'))],['called',({log})=>{expect(log).toContain('onResume []');}],
    ]));
  });

  it('portals an action tooltip out of the strip',async()=>{
    vi.useFakeTimers();
    same(await both(OriginalBar,GoalBar,barProps(makeGoal(),'armed'),[
      ['hover',({query,dispatch})=>{dispatch(()=>{const anchor=query(button('暂停目标'));
        anchor.dispatchEvent(new PointerEvent('pointerover',{bubbles:true}));
        anchor.dispatchEvent(new PointerEvent('pointerenter',{bubbles:false}));});}],
      ['wait',({dispatch})=>{dispatch(()=>{vi.advanceTimersByTime(500);});}],
      ['tooltip',({query})=>{const tooltip=query('[role="tooltip"]');expect(tooltip.textContent).toBe('暂停目标');
        expect(tooltip.parentElement).toBe(document.body);}],
    ]));
  });

  it('a new goal identity drops the edit form',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal()),[
      ['edit',click(button('编辑目标'))],['type',typeInto(BOX,'stale draft')],
      rerender(makeGoal({id:'g2',objective:'New goal'})),
      ['closed',({query})=>{expect(query('textarea')).toBeNull();}],expectText('进行中的目标'),expectText('New goal'),
      rerender(null),expectText('进行中的目标',false),
    ]));
  });

  it('blocked goal: the block reason is the strip tooltip; resume and no pause; no reason, no title',async()=>{
    same(await both(OriginalBar,GoalBar,barProps(makeGoal({phase:'blocked',blockedReason:{code:'stalled',message:'No progress in 3 rounds'}})),[
      ['title',({query})=>{expect(query('[title]').getAttribute('title')).toBe('No progress in 3 rounds');}],
    ]));
    same(await both(OriginalBar,GoalBar,barProps(makeGoal({phase:'blocked'})),[
      expectText('受阻的目标'),['no title',({query})=>{expect(query('[title]')).toBeNull();expect(query(button('暂停目标'))).toBeNull();}],
      ['resume',click(button('恢复目标'))],['called',({log})=>{expect(log).toContain('onResume []');}],
    ]));
  });

  it('keeps the edit draft open and reports a failed save',async()=>{
    const failure={ok:false,error:{code:'session/agent-busy',message:'stale revision'}};
    same(await both(OriginalBar,GoalBar,barProps(makeGoal(),undefined,{onEdit:()=>Promise.resolve(failure)}),[
      ['edit',click(button('编辑目标'))],['type',typeInto(BOX,'retry this draft')],['save',click(button('保存目标'))],
      ['alert',({query})=>{expect(query('[role="alert"]').textContent).toBe('stale revision (session/agent-busy)');
        expect(query(BOX).value).toBe('retry this draft');}],
    ]));
  });

  it('reports resume and clear failures without hiding the goal',async()=>{
    let clears=0;
    const answers={onResume:()=>Promise.resolve({ok:false,error:{code:'gateway/internal',message:'resume failed'}}),
      onClear:()=>Promise.resolve(++clears%2===1?{ok:false,error:{code:'session/agent-busy',message:'clear failed'}}:OK)};
    same(await both(OriginalBar,GoalBar,barProps(makeGoal({phase:'paused'}),undefined,answers),[
      ['resume',click(button('恢复目标'))],
      ['alert',({query})=>{expect(query('[role="alert"]').textContent).toBe('resume failed (gateway/internal)');}],
      rerender(makeGoal()),['clear',click(button('清除目标'))],
      ['alert 2',({query})=>{expect(query('[role="alert"]').textContent).toBe('clear failed (session/agent-busy)');}],
      expectText('Ship the redesign'),['clear again',click(button('清除目标'))],
      ['calls',({log})=>{expect(log.filter(entry=>entry.startsWith('onClear'))).toHaveLength(2);}],
    ]));
  });
});

describe('GoalDock parity (browser-plugin.client.spec.tsx GoalDock adapter)',()=>{
  const projection={goal:{id:'g-1',revision:3,objective:'Ship it',phase:'active',maxGoalRounds:8},roundsStarted:1,createdAt:10,updatedAt:20};
  const dockProps=(value,activation)=>(framework,log)=>({useProjection:()=>value,
    useGoalActivation:select=>select(activation),...actions(log),t});
  it('renders the projected goal snapshot and nothing for absent/null',async()=>{
    const shown=await both(OriginalDock,GoalDock,dockProps(projection,{id:'g-1',revision:3,activation:'armed'}),[expectText('Ship it')]);
    same(shown);
    for(const value of [null,undefined]) {
      const result=await both(OriginalDock,GoalDock,dockProps(value,{id:'g-1',revision:3,activation:'armed'}),[]);
      same(result);
      expect(result[1][0].root).toEqual([]);
    }
  });
  it('matches activation by goal id and revision from the injected hook',async()=>{
    same(await both(OriginalDock,GoalDock,dockProps(projection,{id:'g-1',revision:3,activation:'disarmed'}),[
      expectText('待继续的目标'),['buttons',({query})=>{expect(query(button('恢复目标'))).not.toBeNull();expect(query(button('暂停目标'))).toBeNull();}],
    ]));
    // A different revision leaves the activation unknown: a disabled pause.
    same(await both(OriginalDock,GoalDock,dockProps(projection,{id:'g-1',revision:2,activation:'disarmed'}),[
      ['pause',({query})=>{expect(query(button('暂停目标')).disabled).toBe(true);}],
    ]));
  });
});

// ---- command input --------------------------------------------------------------------------------------------------
const FACTORY_MODULE='@deepseek-ai/dsh-client-ui-conversation';
/** A real SlotRegistry whose `conversation.user.text` Factory is the Svelte fixture over the same rules. */
function svelteFactoryHost(inputs) {
  const ctx=new Context();
  const slots=new SlotRegistry(ctx);
  const registry=new UserTextRegistry(ctx);
  for(const rule of [quoteRule,createSecretRule(),sessionReferenceRule,skillReferenceRule,fileReferenceRule,folderReferenceRule,
    goalCommandReferenceRule,collapseWhitespaceRule,trimWhitespaceRule]) registry.register(rule);
  ctx.plugin({name:FACTORY_MODULE,apply(plugin){
    plugin.fiber.entry={options:{name:FACTORY_MODULE+'/client'}};
    plugin.slots.registerFactory({name:'conversation.user.text',scope:'root',inline:true,
      inject:()=>({evaluate:input=>{inputs?.(input);return registry.createEvaluator()(input);},t})},UserTextFixture);
  }});
  const host=slots.hostFace();
  return {ctx,context:()=>new Map([[slotEnvironment,{host,binding:{props:{},hooks:{},keyedHooks:{},key:'s1'}}]]),
    renderFactorySlot:boundRenderFactorySlot({module:'@deepseek-ai/dsh-client-ui-goal',options:{key:'command-input'}})};
}
async function inputParity(nodeValue,steps=[],inputs) {
  const svelteHost=svelteFactoryHost(inputs?.svelte);
  const renderText=createUserTextFixture();
  const {React}=await loadReact();
  const reactFactory=(name,input)=>{
    if(name!=='conversation.user.text') throw new Error('Unexpected Goal Factory: '+name);
    inputs?.react?.(input);
    return React.createElement('span',{'data-plugin':FACTORY_MODULE,'data-slot-factory':name,style:{display:'contents'}},renderText(input));
  };
  const props=framework=>({node:nodeValue,t,renderFactorySlot:framework==='react'?reactFactory:svelteHost.renderFactorySlot});
  const expected=await run('react',OriginalInput,props,steps);
  const actual=await run('svelte',GoalCommandInputView,props,steps,{context:svelteHost.context});
  await svelteHost.ctx.fiber.dispose();
  return [expected,actual];
}
const bubble=({query})=>query('[role="group"][aria-label="指令输入"]');
const chips=context=>[...bubble(context).querySelectorAll('[data-ref-chip]')].map(chip=>[chip.getAttribute('data-ref-chip'),chip.textContent]);

describe('GoalCommandInputView parity (goal-command-input.client.spec.tsx)',()=>{
  it('renders the user-style command bubble without ordinary message actions',async()=>{
    same(await inputParity({key:'goal-command-input:one',data:{commandId:'command-goal',text:'/goal ship it',time:1_700_000_000_000}},[
      ['bubble',context=>{expect(bubble(context).textContent).toBe('/goal ship it');expect(bubble(context).querySelector('button')).toBeNull();
        expect(chips(context)).toEqual([['command','/goal']]);}],
    ]));
  });
  it('keeps command facts stable when the input row rerenders',async()=>{
    const seen={react:[],svelte:[]};
    const node={key:'goal-command-input:stable',data:{commandId:'command-goal',text:'/goal ship it',time:1}};
    same(await inputParity(node,[
      ['rerender',({update})=>update({node:{...node}})],
      ['text',context=>{expect(bubble(context).textContent).toBe('/goal ship it');}],
    ],{react:input=>seen.react.push(input.facts.commands),svelte:input=>seen.svelte.push(input.facts.commands)}));
    for(const commands of [seen.react,seen.svelte]) {
      expect(commands.length).toBeGreaterThanOrEqual(1);
      expect(commands[0]).toEqual([{start:0,end:5,name:'goal'}]);
      for(const each of commands) expect(each).toBe(commands[0]);
    }
  });
  it('renders a bare /goal as one command chip and nothing else',async()=>{
    same(await inputParity({key:'goal-command-input:bare',data:{commandId:'command-goal',text:'/goal',time:1}},[
      ['bubble',context=>{expect(bubble(context).textContent).toBe('/goal');expect(chips(context).map(([,text])=>text)).toEqual(['/goal']);}],
    ]));
  });
  it('decorates only the leading command token: a /goal inside the objective stays plain',async()=>{
    same(await inputParity({key:'goal-command-input:two',data:{commandId:'command-goal',text:'/goal 检查 /goal 的语法',time:1}},[
      ['bubble',context=>{expect(bubble(context).textContent).toBe('/goal 检查 /goal 的语法');expect(chips(context).map(([,text])=>text)).toEqual(['/goal']);}],
    ]));
  });
  it('GoalCommandReference renders the same chip',async()=>{
    same(await both(OriginalReference,GoalCommandReference,()=>({node:{id:'command',start:0,end:5,data:{name:'goal'}},raw:'/goal',interactive:false}),[]));
  });
});
