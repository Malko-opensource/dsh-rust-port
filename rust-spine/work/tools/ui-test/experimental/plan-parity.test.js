// Parity of the ui-plan port: the ORIGINAL React components (packages/client/ui-plan/src/client/PlanModeControl.tsx,
// PlanCard.tsx, PlanPreview.tsx @ 841f76d) and app/src/plan/*.svelte get the same props and the same interactions;
// normalized DOM and the callback calls are compared after every step. The cases replay all 7 cases of
// tests/plan-mode-control.client.spec.tsx and the 12 rendering cases of tests/plan-preview.client.spec.tsx (same data,
// clicks, rerenders, store and projection changes, unmount/remount), each with the spec's own expectations checked on
// the port's DOM. Each framework gets its own stores (a scenario runs once per framework); hooks are live
// observable hooks on both sides (`observe`), keyed hooks resolve one source per key.
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {readFileSync} from 'node:fs';
import {afterEach,describe,expect,it,vi} from 'vitest';
import {both,run,click,observe,loadReact} from './experimental-ui-kit.js';
import {bindSnapshotSelector} from '../../../app/src/sidebar-snapshot.js';
import {createSnapshotStore} from '../../../app/src/ported/packages/client/store/src/index.ts';
import {makeTranslate} from '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {en as commonEn} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/en.ts';
import {keyedObservableHook} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-renderer/src/client/bindings.tsx';
import {ChatSnapshotBuilder,chatViewDefinition} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-chat/src/client/conversation-nodes/chat-snapshot-builder.ts';
import {ConversationNodeAssembler} from '../../../app/src/client-modules/packages/client/ui-conversation/src/client/conversation/assembler.js';
import {PlanChip as OriginalChip} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-plan/src/client/PlanModeControl.tsx';
import {PlanCards as OriginalCards,PlanReviewOpen as OriginalReviewOpen} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-plan/src/client/PlanCard.tsx';
import {PlanPreview as OriginalPreview,PlanTitle as OriginalTitle} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-plan/src/client/PlanPreview.tsx';
import * as originalLocales from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-plan/src/client/locales.ts';
import {createPlanReviewStore as originalReviewStore} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-plan/src/client/review-store.ts';
import {extractMarkdownPlainText as originalPlainText} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-primitives/src/client/markdown/plain-text.ts';
import {extractMarkdownPlainText} from '../../../app/src/markdown/generated/plain-text.js';
import PlanChip from '../../../app/src/plan/PlanChip.svelte';
import PlanCards from '../../../app/src/plan/PlanCards.svelte';
import PlanReviewOpen from '../../../app/src/plan/PlanReviewOpen.svelte';
import PlanPreview from '../../../app/src/plan/PlanPreview.svelte';
import PlanTitle from '../../../app/src/plan/PlanTitle.svelte';
import * as locales from '../../../app/src/ported/packages/client/ui-plan/src/client/locales.ts';
import {createPlanReviewStore} from '../../../app/src/ported/packages/client/ui-plan/src/client/review-store.ts';
import {planDefinition} from '../../../app/src/client-modules/packages/client/ui-plan/src/client/plan-definition.js';
import {planAddress,submittedPlan} from '../../../app/src/client-modules/packages/client/ui-plan/src/client/plan.js';
import {reviewPreviewAddress} from '../../../app/src/client-modules/packages/client/ui-plan/src/client/review-preview.js';

const ORIGINAL=ORIGINAL_ROOT+'/packages/client/ui-plan/src/';
afterEach(()=>{document.body.replaceChildren();});
const same=([expected,actual])=>expect(actual).toEqual(expected);
/** Run one scenario per framework (each with its own state) and return [expected, actual]. */
async function pair(scenario) {return [await scenario('react'),await scenario('svelte')];}
/** A keyed `usePlans(key)` hook over `resolve(key)` for either framework. */
function keyedHook(resolve,framework) {
  if(framework==='react') return keyedObservableHook(resolve);
  const bound=new Map();
  return (key,select=v=>v,equal)=>{
    const source=resolve(key);
    if(!bound.has(source)) bound.set(source,bindSnapshotSelector(source));
    return bound.get(source)(select,equal);
  };
}

// ---- PlanChip -------------------------------------------------------------------------------------------------------
const tZh=makeTranslate(locales.zh,commonZh);
const CHIP='button[aria-label="计划模式已开启，按下关闭"]';
function chipProps(plans,exitPlanMode,locked=false) {
  return (framework,log,React)=>{
    const source=plans[framework];
    return {useProjection:(key,select=v=>v)=>observe(source,framework,React)(state=>select(state.value)),locked,
      exitPlanMode:(...args)=>{log.push('exit');return exitPlanMode[framework](...args);},t:tZh};
  };
}
const stores=value=>({react:createSnapshotStore({value}),svelte:createSnapshotStore({value})});
const both2=fn=>({react:fn('react'),svelte:fn('svelte')});

describe('PlanChip parity (plan-mode-control.client.spec.tsx)',()=>{
  it('carries the original dictionaries, review store and CSS modules',()=>{
    expect(locales).toEqual(originalLocales);
    for(const file of ['PlanModeControl.module.css','PlanPreview.module.css'])
      expect(readFileSync('app/src/ported/packages/client/ui-plan/src/client/'+file,'utf8')).toBe(readFileSync(ORIGINAL+'client/'+file,'utf8'));
    const ported=createPlanReviewStore().create(),original=originalReviewStore().create();
    ported.actions.markOpened('call:x');original.actions.markOpened('call:x');
    expect(ported.getSnapshot()).toEqual(original.getSnapshot());
    for(const text of ['# Temporary\n\nComplete body','**Bold** title\nmore','plain'])
      expect(extractMarkdownPlainText(text,{mode:'first-line'})).toBe(originalPlainText(text,{mode:'first-line'}));
  });

  it('renders nothing for an absent capability or a default-mode target',async()=>{
    for(const plan of [undefined,{active:false,pending:false},{active:true,pending:true}]) {
      const result=await both(OriginalChip,PlanChip,chipProps(stores(plan),both2(()=>()=>Promise.resolve(null))),[]);
      same(result);
      expect(result[1][0].root).toEqual([]);
    }
  });

  it('renders the Plan status for active and pending-entry targets, glyph first',async()=>{
    for(const plan of [{active:true,pending:false},{active:false,pending:true}]) {
      same(await both(OriginalChip,PlanChip,chipProps(stores(plan),both2(()=>()=>Promise.resolve(null))),[
        ['label',({query})=>{
          const chip=query(CHIP);
          expect(chip.textContent).toBe('计划');
          const glyphs=chip.querySelectorAll('svg');
          expect(glyphs).toHaveLength(2);
          expect(glyphs[0].parentElement).toBe(chip.firstElementChild);
          expect(glyphs[0].parentElement.getAttribute('aria-hidden')).toBe('true');
          expect(glyphs[1].parentElement).toBe(glyphs[0].parentElement);
          expect(chip.lastChild.textContent).toBe('计划');
        }],
      ]));
    }
  });

  it('executes /plan off once and follows the projection down',async()=>{
    const plans=stores({active:true,pending:false});
    const gates=both2(()=>Promise.withResolvers());
    let framework;
    same(await both(OriginalChip,PlanChip,(fw,log,React)=>{framework=fw;return chipProps(plans,both2(fw=>()=>gates[fw].promise))(fw,log,React);},[
      ['click',click(CHIP)],['click again',click(CHIP)],
      ['once',({log})=>{expect(log.filter(entry=>entry==='exit')).toHaveLength(1);}],
      ['resolve',async()=>{gates[framework].resolve(null);await Promise.resolve();}],
      ['projection',({dispatch})=>{dispatch(()=>plans[framework].set({value:{active:true,pending:true}}));}],
      ['gone',({query})=>{expect(query(CHIP)).toBeNull();}],
    ]));
  });

  it('disables under the locked owner prop',async()=>{
    same(await both(OriginalChip,PlanChip,chipProps(stores({active:true,pending:false}),both2(()=>()=>Promise.resolve(null)),true),[
      ['disabled',({query})=>{expect(query(CHIP).disabled).toBe(true);}],
    ]));
  });

  it('surfaces admission and transport failures while staying visible',async()=>{
    const answers=()=>{const queue=[()=>Promise.resolve('host said no'),()=>Promise.reject(new Error('network down')),
      ()=>Promise.reject('socket closed')];return ()=>queue.shift()();};
    same(await both(OriginalChip,PlanChip,chipProps(stores({active:true,pending:false}),both2(answers)),[
      ['click',click(CHIP)],
      ['admission',({query})=>{expect(query('[role="status"]').textContent).toBe('退出计划模式失败');
        expect(query('[role="status"]').getAttribute('title')).toBe('host said no');expect(query(CHIP)).not.toBeNull();}],
      ['click 2',click(CHIP)],['network',({query})=>{expect(query('[title="network down"]')).not.toBeNull();}],
      ['click 3',click(CHIP)],['socket',({query})=>{expect(query('[title="socket closed"]')).not.toBeNull();}],
    ]));
  });

  it('ignores in-flight fulfillment and rejection after unmount',async()=>{
    const result=await pair(async framework=>{
      const resolvers=[];
      const exit={[framework]:()=>new Promise((resolve,reject)=>{resolvers.push({resolve,reject});})};
      const records=[];
      for(const settle of ['resolve','reject']) {
        records.push(await run(framework,framework==='react'?OriginalChip:PlanChip,
          chipProps({[framework]:createSnapshotStore({value:{active:true,pending:false}})},exit),[['click',click(CHIP)]]));
        // run() unmounts after its steps; the late outcome must not throw.
        const pending=resolvers.at(-1);
        expect(()=>{settle==='resolve'?pending.resolve(null):pending.reject(new Error('late'));}).not.toThrow();
        await Promise.resolve();
      }
      return records;
    });
    same(result);
  });
});

// ---- PlanCards / PlanReviewOpen / PlanPreview / PlanTitle -----------------------------------------------------------
const markdown='# Keep this plan\n\n## Goal\n\n- Review\n- Implement';
const call={type:'tool/call',seq:12,data:{turn:1,name:'exit_plan_mode',callId:'call:1',arguments:JSON.stringify({plan:markdown})}};
const plan=submittedPlan(call);
const target={session:{kind:'session',sessionId:'session / 中文'},callId:plan.callId};
const tEn=makeTranslate(locales.en,commonEn);

describe('PlanCards parity (plan-preview.client.spec.tsx)',()=>{
  it('projects native and PTC submissions into their resolved turns without duplicate cards',async()=>{
    const assembler=new ConversationNodeAssembler({entries:()=>[planDefinition],fallbackEntry:()=>undefined},{entries:()=>[chatViewDefinition]});
    const events=[
      {type:'turn/start',data:{turn:1}},{type:'step/start',data:{turn:1,step:1}},call,
      {type:'tool/call',data:{turn:1,step:1,callId:'root',name:'run_code',arguments:'{}'}},
      {type:'tool/ptc-dispatch-start',data:{rootCallId:'root',parentCallId:'root',subCallId:'ptc',name:'exit_plan_mode',arguments:{plan:markdown}}},
      {type:'tool/ptc-dispatch',data:{rootCallId:'root',parentCallId:'root',subCallId:'ptc',name:'exit_plan_mode',arguments:{plan:markdown},isError:false,content:[]}},
      {type:'turn/end',data:{turn:1}},{type:'turn/start',data:{turn:2}},
      {...call,data:{...call.data,turn:2,callId:'next-turn'}},{type:'turn/end',data:{turn:2}},
    ];
    assembler.replaceWindow(events.map((event,index)=>({type:'event',event:{...event,seq:index+1,time:index}})),false);
    assembler.activateTarget('chat');
    const snapshot=assembler.snapshot('chat');
    expect(snapshot.nodes.values()).toHaveLength(3);
    same(await both(OriginalCards,PlanCards,(framework,log)=>({turn:{turn:1},t:tEn,openPlan:id=>log.push('open '+id),
      usePlans:keyedHook(turn=>snapshot.nodes.turnDataSource(Number(turn),'submitted-plan'),framework)}),[
      ['two',({queryAll})=>{expect(queryAll('[data-plan-card]')).toHaveLength(2);}],
      ['turn 2',({update})=>update({turn:{turn:2}})],
      ['next',({query})=>{expect(query('[data-plan-card]').getAttribute('data-plan-card')).toBe('next-turn');}],
    ]));
  });

  it('updates plan cards only for their Turn’s plan data and preserves invocation order across paging',async()=>{
    const result=await pair(async framework=>{
      const builder=new ChatSnapshotBuilder();
      const timeline=builder.empty.timeline,store=builder.empty.nodes;
      const turn=id=>({turn:id,start:undefined,end:undefined,status:'unknown',steps:[],data:{get:()=>undefined,source:()=>createSnapshotStore(undefined)}});
      const node=(id,seq,owner=1)=>({key:id,id,kind:'submitted-plan',target:'chat',anchorSeq:seq,location:{kind:'turn',turn:turn(owner)},
        visibility:'hidden',data:{...plan,callId:id,title:id}});
      const first=node('First plan',10),second=node('Second plan',20);
      builder.replace({nodes:[second,first,node('Other Turn',30,2)],timeline});builder.publish();
      const publish=change=>({dispatch})=>{dispatch(()=>{change();builder.publish();});};
      return run(framework,framework==='react'?OriginalCards:PlanCards,(fw,log)=>({turn:turn(1),t:tEn,openPlan:id=>log.push('open '+id),
        usePlans:keyedHook(key=>store.turnDataSource(Number(key),'submitted-plan'),fw)}),[
        ['unrelated',publish(()=>builder.apply({upserts:[node('Another Turn’s plan',40,2),{...first,location:{kind:'turn',turn:turn(1)}},
          {...node('unrelated',50),kind:'unrelated-test-kind'}],timeline}))],
        ['two',({queryAll})=>{expect(queryAll('button')).toHaveLength(2);}],
        ['earlier',publish(()=>builder.apply({upserts:[node('Earlier plan',5)],timeline}))],
        ['order',({queryAll})=>{expect(queryAll('button').map(b=>b.getAttribute('data-plan-card'))).toEqual(['Earlier plan','First plan','Second plan']);}],
        ['open',({queryAll,dispatch})=>{dispatch(()=>queryAll('button')[0].click());}],
        ['moved',publish(()=>builder.apply({upserts:[{...first,location:{kind:'turn',turn:turn(2)}}],timeline}))],
        ['emptied',publish(()=>builder.replace({nodes:[],timeline}))],
        ['empty',({target})=>{expect(target.children).toHaveLength(0);}],
      ]);
    });
    same(result);
    expect(result[1].at(-4).log).toEqual(['open Earlier plan']);
  });

  it('opens the exact persistent card in either locale',async()=>{
    for(const dictionary of [locales.en,locales.zh]) {
      same(await both(OriginalCards,PlanCards,(framework,log)=>({turn:{turn:1},seq:30,t:makeTranslate(dictionary,commonEn),
        openPlan:id=>log.push('open '+id),usePlans:keyedHook(()=>createSnapshotStore([plan]),framework)}),[
        ['copy',({target})=>{expect(target.textContent).toContain(dictionary['preview.action']);expect(target.textContent).not.toContain('Implement');}],
        ['open',click('button')],
        ['opened',({log,target})=>{expect(log).toEqual(['open call:1']);expect(target.textContent).toContain(plan.title);}],
      ]));
    }
  });

  it('renders the supplied invocation order and removes cards when the collection empties',async()=>{
    const revised={...plan,callId:'call:2',title:'Second plan'};
    const plans=[plan,revised,{...revised,callId:'call:3'}];
    const sources=both2(()=>createSnapshotStore(plans));
    let framework;
    same(await both(OriginalCards,PlanCards,(fw,log)=>{framework=fw;return {turn:{turn:1},t:tEn,openPlan:id=>log.push('open '+id),
      usePlans:keyedHook(()=>sources[fw],fw)};},[
      ['order',({queryAll})=>{expect(queryAll('button').map(b=>b.textContent)).toEqual([expect.stringContaining(plan.title),
        expect.stringContaining(revised.title),expect.stringContaining(revised.title)]);}],
      ['open second',({queryAll,dispatch})=>{dispatch(()=>queryAll('button')[1].click());}],
      ['emptied',({update})=>update({usePlans:keyedHook(()=>createSnapshotStore([]),framework)})],
      ['empty',({target,log})=>{expect(target.children).toHaveLength(0);expect(log).toEqual(['open call:2']);}],
    ]));
  });
});

describe('PlanReviewOpen parity (plan-preview.client.spec.tsx)',()=>{
  const OPEN='button[aria-label="Open plan in sidebar"]';
  const reviewProps=(review,store,mounted,requestKey='question:1')=>(framework,log,React)=>({review,requestKey,t:tEn,
    openReview:(value,key)=>log.push('openReview '+JSON.stringify([value,key])),actions:store.actions,
    useStore:observe(store,framework,React),useSidebarMounted:observe(mounted,framework,React)});

  for(const logged of [true,false]) it(`opens once, preserves manual closure, and reopens a review (logged: ${logged})`,async()=>{
    const review={plan:markdown,...(logged?{callId:plan.callId}:{})};
    const revised={plan:'# Revised',...(logged?{callId:'call:2'}:{})};
    const result=await pair(async framework=>{
      const store=createPlanReviewStore().create();
      const mounted=createSnapshotStore(target.session.sessionId);
      const Component=framework==='react'?OriginalReviewOpen:PlanReviewOpen;
      const first=await run(framework,Component,reviewProps(review,store,mounted),[['rerender',({update})=>update({})]]);
      const second=await run(framework,Component,reviewProps(review,store,mounted),[
        ['manual',click(OPEN)],['revised',({update})=>update({review:revised,requestKey:'question:2'})]]);
      const other=createPlanReviewStore().create();
      const third=await run(framework,Component,reviewProps(review,other,mounted),[]);
      return [first,second,third];
    });
    same(result);
    const [first,second,third]=result[1];
    expect(first[0].log).toHaveLength(1);
    expect(second.at(-1).log).toHaveLength(2);
    expect(second.at(-1).log.length+first.at(-1).log.length).toBe(3);
    expect(third[0].log).toHaveLength(1);
  });

  it('waits for a Session on screen before opening automatically, then opens once',async()=>{
    const result=await pair(async framework=>{
      const store=createPlanReviewStore().create();
      const mounted=createSnapshotStore(undefined);
      const records=await run(framework,framework==='react'?OriginalReviewOpen:PlanReviewOpen,
        reviewProps({plan:markdown,callId:plan.callId},store,mounted),[
          ['nothing',({log})=>{expect(log).toEqual([]);expect(store.getSnapshot().opened).toEqual({});}],
          ['manual',click(OPEN)],
          ['mount',({dispatch})=>{dispatch(()=>mounted.set(target.session.sessionId));}],
          ['opened',({log})=>{expect(log).toHaveLength(2);expect(store.getSnapshot().opened).toEqual({[`call:${plan.callId}`]:true});}],
          ['unmount session',({dispatch})=>{dispatch(()=>mounted.set(undefined));}],
          ['mount again',({dispatch})=>{dispatch(()=>mounted.set(target.session.sessionId));}],
          ['once',({log})=>{expect(log).toHaveLength(2);}],
        ]);
      return records;
    });
    same(result);
  });
});

describe('PlanPreview and PlanTitle parity (plan-preview.client.spec.tsx)',()=>{
  const previewProps=(navigation,resource,t=tEn)=>()=>({t,useResource:()=>resource,useTabInfo:()=>({tab:{title:'Plan',navigation}})});
  it('renders temporary Markdown and reports expired navigation after reload',async()=>{
    const address=reviewPreviewAddress(target.session.sessionId,'window:question:1');
    const withDoc={address,params:{planReview:{title:plan.title,markdown}}};
    same(await both(OriginalPreview,PlanPreview,previewProps(withDoc,{status:'none'}),[
      ['heading',({query})=>{expect(query('h1').textContent).toBe(plan.title);expect(document.body.textContent).toContain('Implement');}],
    ]));
    same(await both(OriginalTitle,PlanTitle,previewProps(withDoc,{status:'none'}),[]));
    for(const navigation of [{address},{address,params:{line:2}}]) {
      same(await both(OriginalPreview,PlanPreview,previewProps(navigation,{status:'none'}),[
        ['expired',({query})=>{expect(query('[role="status"]').textContent).toBe(locales.en['preview.expired']);}],
      ]));
    }
    same(await both(OriginalTitle,PlanTitle,previewProps({address},{status:'none'}),[
      ['label',({target})=>{expect(target.textContent).toBe('Plan');}],
    ]));
  });

  it('shows restored Markdown and its heading as the tab title',async()=>{
    const navigation={address:planAddress(target)};
    same(await both(OriginalPreview,PlanPreview,previewProps(navigation,{status:'live',value:plan}),[
      ['document',({query,queryAll})=>{expect(query('h1').textContent).toBe(plan.title);expect(queryAll('li')).toHaveLength(2);}],
    ]));
    same(await both(OriginalTitle,PlanTitle,previewProps(navigation,{status:'live',value:plan}),[
      ['title',({target})=>{expect(target.textContent).toBe(plan.title);}],
    ]));
  });

  it('keeps a tab label while history loads',async()=>{
    same(await both(OriginalTitle,PlanTitle,previewProps({address:planAddress(target)},{status:'loading'}),[
      ['label',({target})=>{expect(target.textContent).toBe('Plan');}],
    ]));
  });

  for(const [name,dictionary] of [['en',locales.en],['zh',locales.zh]]) it(`localizes plan failures and unavailable providers (${name})`,async()=>{
    const t=makeTranslate(dictionary,commonEn);
    const navigation={address:planAddress(target)};
    const status=text=>['status',({query})=>{expect(query('[role="status"]').textContent).toBe(text);}];
    same(await both(OriginalPreview,PlanPreview,previewProps(navigation,{status:'loading'},t),[status(dictionary['preview.loading'])]));
    same(await both(OriginalPreview,PlanPreview,previewProps(navigation,{status:'none'},t),[status(dictionary['preview.unavailable'])]));
    for(const [code,message] of [['plan/invalid-address',dictionary['preview.invalidAddress']],['plan/not-found',dictionary['preview.notFound']],
      ['plan/read-failed','connection lost'],['session/not-found','connection lost']]) {
      same(await both(OriginalPreview,PlanPreview,previewProps(navigation,{status:'failed',failure:{code,message:'connection lost'}},t),
        [status(dictionary['preview.failed']+message)]));
    }
  });
});
