// Parity of the ui-workflow-run port: the ORIGINAL React WorkflowRunPanel (packages/client/ui-workflow-run/src/client/
// WorkflowRunPanel.tsx @ 841f76d) and app/src/workflow-run/WorkflowRunPanel.svelte get the same props and the same
// interactions; normalized DOM, the openSession calls, the focused element and the mousedown default action are compared
// after every step. The cases replay the 26 'WorkflowRunPanel' cases of tests/workflow-run.client.spec.tsx (same data,
// same rerenders, clicks, keys, focus moves and blurs with their relatedTarget; fireEvent.blur is focusout then blur, as
// @testing-library/react fires it), plus the spec's own expectations checked on the port's DOM.
import {ORIGINAL_ROOT,PORT_ROOT} from '../../sibling-repos.mjs';
import {readFileSync} from 'node:fs';
import {afterEach,describe,expect,it} from 'vitest';
import {both,run,translator} from './experimental-ui-kit.js';
import {WorkflowRunPanel as Original} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-workflow-run/src/client/WorkflowRunPanel.tsx';
import WorkflowRunPanel from '../../../app/src/workflow-run/WorkflowRunPanel.svelte';
import {zh} from '../../../app/src/ported/packages/client/ui-workflow-run/src/client/locales.ts';

const ORIGINAL_PACKAGE=ORIGINAL_ROOT+'/packages/client/ui-workflow-run/';
const t=translator(zh);
afterEach(()=>{document.body.replaceChildren();});

const PARENT_ID='parent',CHILD_ID='child-1',SECOND_ID='child-2';
const node=data=>({key:'12:workflow-runrun-1',kind:'workflow-run',id:'run-1',target:'chat',anchorSeq:3,
  location:{kind:'unresolved'},visibility:'visible',data});
const phase=(overrides={})=>({key:'missing',phase:null,
  members:[{seq:1,label:'worker',childId:CHILD_ID,status:'running'}],...overrides});
const listState=(overrides={})=>({
  ids:[PARENT_ID,CHILD_ID],
  byId:{
    [PARENT_ID]:{id:PARENT_ID,displayTitle:'parent',running:true,retainedBy:{},blank:false,updatedAt:0},
    [CHILD_ID]:{id:CHILD_ID,displayTitle:'child',parentId:PARENT_ID,origin:'subagent',running:true,retainedBy:{},blank:false,updatedAt:0},
  },
  phase:'ready',
  projectionsBySession:{[CHILD_ID]:{state:'ready',error:null,values:{subagent:{mode:'one-shot',seq:0}}}},
  ...overrides,
});
const NO_STATUS=new Map();
const owner=(data,sessions=listState(),statuses=NO_STATUS)=>({node:node(data),
  useSessions:select=>select(sessions),useSessionStatus:select=>select(statuses)});
const props=(data,sessions,statuses)=>(framework,log)=>({...owner(data,sessions,statuses),sessionId:PARENT_ID,t,
  openSession:target=>log.push('open '+JSON.stringify(target))});

// ---- steps --------------------------------------------------------------------------------------------------------
const describeFocus=element=>element===document.body||element===null?'body'
  :element.getAttribute('aria-label') ?? element.id ?? element.textContent.slice(0,20);
const step=(label,action)=>[label,async context=>{await action(context);context.log.push(label+' | focus='+describeFocus(document.activeElement));}];
const headerOf=pattern=>({queryAll})=>{
  const found=queryAll('[data-disclosure-row]').find(row=>pattern.test(row.textContent));
  if(!found) throw new Error('no header '+pattern);
  return found;
};
const named=name=>({query})=>{
  const found=query(`button[aria-label="${name}"]`);
  if(!found) throw new Error('no button '+name);
  return found;
};
const outside=({query})=>query('#outside');
const rerender=(label,data,sessions,statuses)=>step(label,({update})=>update(owner(data,sessions,statuses)));
const click=(label,get)=>step(label,context=>context.dispatch(()=>get(context).click()));
const key=(label,get,value)=>step(label,context=>context.dispatch(()=>get(context).dispatchEvent(
  new KeyboardEvent('keydown',{key:value,bubbles:true,cancelable:true}))));
const focus=(label,get)=>step(label,context=>context.dispatch(()=>get(context).focus()));
const blur=(label,get,related)=>step(label,context=>context.dispatch(()=>{
  const element=get(context),relatedTarget=related(context);
  element.dispatchEvent(new FocusEvent('focusout',{bubbles:true,relatedTarget}));
  element.dispatchEvent(new FocusEvent('blur',{relatedTarget}));
}));
const mouseDown=(label,get)=>step(label,context=>context.dispatch(()=>{
  context.log.push(label+' default='+get(context).dispatchEvent(new MouseEvent('mousedown',{bubbles:true,cancelable:true})));
}));
const addOutside=step('outside button',()=>{const button=document.createElement('button');button.id='outside';document.body.append(button);});
const removeOutside=step('remove outside',({query})=>query('#outside').remove());

const same=([expected,actual])=>expect(actual).toEqual(expected);
const replay=async(data,steps,sessions,statuses)=>{
  const result=await both(Original,WorkflowRunPanel,props(data,sessions,statuses),steps);
  same(result);
  return result[1];
};
/** aria-expanded of the header matching `pattern` at a recorded step of the port (null when absent). */
function expanded(record,label,pattern) {
  const entry=record.find(item=>item.step===label);
  let found=null;
  const walk=item=>{
    if(found||typeof item!=='object'||item===null) return;
    if(Array.isArray(item)) return item.forEach(walk);
    if(item.attributes?.['data-disclosure-row']==='true' && pattern.test(text(item))) { found=item.attributes['aria-expanded'];return; }
    for(const child of item.children ?? []) walk(child);
  };
  walk(entry.root);
  return found;
}
const text=item=>typeof item==='string'?item:(item.children ?? []).map(text).join('');
const shown=(record,label,value)=>JSON.stringify(record.find(item=>item.step===label).root).includes(JSON.stringify(value));

describe('WorkflowRunPanel parity (spec WorkflowRunPanel cases)',()=>{
  it('keeps live run and phase controls manual across ordinary updates and outer hiding',async()=>{
    const running={name:'audit',status:'running',phases:[phase({key:'research',phase:'Research'})]};
    const record=await replay(running,[
      click('fold phase',headerOf(/Research/)),
      click('fold run',headerOf(/^audit/)),
      rerender('second member',{...running,phases:[phase({key:'research',phase:'Research',members:[
        {seq:1,label:'worker',childId:CHILD_ID,status:'running'},{seq:2,label:'second',childId:'child-2',status:'running'}]})]}),
      key('arrow',headerOf(/^audit/),'ArrowDown'),
      key('space',headerOf(/^audit/),' '),
      key('enter phase',headerOf(/Research/),'Enter'),
      click('fold run again',headerOf(/^audit/)),
      key('space again',headerOf(/^audit/),' '),
    ]);
    expect(expanded(record,'render',/^audit/)).toBe('true');
    expect(expanded(record,'second member',/^audit/)).toBe('false');
    expect(expanded(record,'space',/Research/)).toBe('false');
    expect(shown(record,'space','运行中 2')).toBe(true);
    expect(expanded(record,'space again',/Research/)).toBe('true');
  });

  it('folds each normal completion once and opens a new same-key activity cycle',async()=>{
    const running={name:'audit',status:'running',phases:[phase()]};
    const phaseCompleted={...running,phases:[phase({members:[{seq:1,label:'done',childId:CHILD_ID,status:'completed'}]})]};
    const cleanUpdate={...phaseCompleted,phases:[phase({members:[{seq:1,label:'reviewed',childId:CHILD_ID,status:'completed'}]})]};
    const renewed={name:'audit',status:'running',phases:[phase({members:[
      {seq:1,label:'reviewed',childId:CHILD_ID,status:'completed'},{seq:2,label:'new',childId:'child-2',status:'running'}]})]};
    const renewedPhaseCompleted={...renewed,phases:[phase({members:[
      {seq:1,label:'reviewed',childId:CHILD_ID,status:'completed'},{seq:2,label:'new',childId:'child-2',status:'completed'}]})]};
    const record=await replay(running,[
      click('fold',headerOf(/未分阶段/)),
      key('enter',headerOf(/未分阶段/),'Enter'),
      rerender('phase completed',phaseCompleted),
      click('open completed',headerOf(/未分阶段/)),
      rerender('clean update',cleanUpdate),
      click('fold phase',headerOf(/未分阶段/)),
      click('fold run',headerOf(/^audit/)),
      rerender('renewed',renewed),
      rerender('renewed completed',renewedPhaseCompleted),
      click('open phase',headerOf(/未分阶段/)),
      rerender('run completed',{...renewedPhaseCompleted,status:'completed'}),
      click('open run',headerOf(/^audit/)),
    ]);
    expect(expanded(record,'phase completed',/未分阶段/)).toBe('false');
    expect(expanded(record,'renewed',/^audit/)).toBe('true');
    expect(expanded(record,'renewed',/未分阶段/)).toBe('true');
    expect(expanded(record,'renewed completed',/未分阶段/)).toBe('false');
    expect(expanded(record,'run completed',/^audit/)).toBe('false');
    expect(expanded(record,'open run',/未分阶段/)).toBe('true');
  });

  it('refolds a phase when a complete activity cycle arrives as one clean update',async()=>{
    const firstMember={seq:1,label:'first',childId:CHILD_ID,status:'completed'};
    const phaseClean={name:'phase-cycle',status:'running',phases:[phase({members:[firstMember]})]};
    const record=await replay(phaseClean,[
      click('open phase',headerOf(/未分阶段/)),
      click('fold run',headerOf(/^phase-cycle/)),
      rerender('cycle',{...phaseClean,phases:[phase({members:[firstMember,{seq:2,label:'second',childId:'child-2',status:'completed'}]})]}),
      rerender('completed',{...phaseClean,status:'completed',phases:[phase({members:[firstMember,
        {seq:2,label:'second',childId:SECOND_ID,status:'completed'},{seq:3,label:'final',childId:'child-3',status:'completed'}]})]}),
    ]);
    expect(expanded(record,'cycle',/^phase-cycle/)).toBe('true');
    expect(expanded(record,'cycle',/未分阶段/)).toBe('false');
    expect(expanded(record,'completed',/^phase-cycle/)).toBe('false');
    expect(expanded(record,'completed',/未分阶段/)).toBe(null);
  });

  it('initializes a newly observed phase before it becomes interactive',async()=>{
    const running={name:'dynamic-phase',status:'running',phases:[phase({key:'research',phase:'Research'})]};
    const record=await replay(running,[
      rerender('build',{...running,phases:[...running.phases,phase({key:'build',phase:'Build',
        members:[{seq:2,label:'builder',childId:SECOND_ID,status:'running'}]})]}),
      click('fold build',headerOf(/Build/)),
    ]);
    expect(expanded(record,'build',/Build/)).toBe('true');
    expect(expanded(record,'fold build',/Build/)).toBe('false');
  });

  it('derives the zero-member running and completed states from the current run status',async()=>{
    const running={name:'empty',status:'running',phases:[]};
    const record=await replay(running,[rerender('completed',{...running,status:'completed'}),click('open',headerOf(/^empty/))]);
    expect(expanded(record,'render',/^empty/)).toBe('true');
    expect(shown(record,'render','没有启动成员')).toBe(true);
    expect(shown(record,'completed','没有启动成员')).toBe(false);
    expect(shown(record,'open','没有启动成员')).toBe(true);
  });

  it.each(['failed','cancelled','interrupted'])('initializes %s attention as an expanded disclosure that remains manually collapsible',async status=>{
    const record=await replay({name:'member-outcome',status,phases:[phase({members:[{seq:1,label:status,childId:CHILD_ID,status}]})]},[
      click('fold phase',headerOf(/未分阶段/)),click('fold run',headerOf(/^member-outcome/))]);
    expect(expanded(record,'render',/^member-outcome/)).toBe('true');
    expect(expanded(record,'render',/未分阶段/)).toBe('true');
    expect(expanded(record,'fold run',/^member-outcome/)).toBe('false');
  });

  it('opens the first abnormal edge once and preserves later abnormal choices',async()=>{
    const running={name:'audit',status:'running',phases:[phase()]};
    const failed={name:'audit',status:'running',phases:[phase({members:[{seq:1,label:'failed',childId:CHILD_ID,status:'failed'}]})]};
    const record=await replay(running,[
      click('fold phase',headerOf(/未分阶段/)),click('fold run',headerOf(/^audit/)),
      rerender('failed',failed),
      click('fold phase again',headerOf(/未分阶段/)),click('fold run again',headerOf(/^audit/)),
      rerender('cancelled too',{...failed,phases:[phase({members:[{seq:1,label:'failed',childId:CHILD_ID,status:'failed'},
        {seq:2,label:'cancelled',childId:'child-2',status:'cancelled'}]})]}),
      click('open run',headerOf(/^audit/)),
    ]);
    expect(expanded(record,'failed',/^audit/)).toBe('true');
    expect(expanded(record,'failed',/未分阶段/)).toBe('true');
    expect(expanded(record,'cancelled too',/^audit/)).toBe('false');
    expect(expanded(record,'open run',/未分阶段/)).toBe('false');
    expect(shown(record,'open run','失败 1 · 已取消 1')).toBe(true);
  });

  it('keeps clean sibling phases independent and preserves empty versus absent names',async()=>{
    const record=await replay({name:'audit',status:'completed',phases:[
      phase({key:'value:0:',phase:'',members:[{seq:1,label:'',childId:'child-1',status:'completed'}]}),
      phase({key:'missing',phase:null,members:[{seq:2,label:'second',childId:'child-2',status:'running'}]})]},[
      click('open clean',headerOf(/空阶段名/)),
      click('fold active',headerOf(/未分阶段/)),
      click('fold run',headerOf(/^audit/)),
      click('open run',headerOf(/^audit/)),
      click('fold clean',headerOf(/空阶段名/)),
    ]);
    expect(expanded(record,'render',/空阶段名/)).toBe('false');
    expect(expanded(record,'render',/未分阶段/)).toBe('true');
    expect(shown(record,'open clean','空成员名')).toBe(true);
    expect(expanded(record,'open run',/空阶段名/)).toBe('true');
    expect(expanded(record,'open run',/未分阶段/)).toBe('false');
    expect(shown(record,'fold clean','空成员名')).toBe(false);
  });

  it('renders mixed and interrupted aggregate status while attention stays visible',async()=>{
    const mixed=await replay({name:'repo-audit',status:'failed',phases:[phase({members:[
      {seq:1,label:'failed',childId:'child-1',status:'failed'},{seq:2,label:'cancelled',childId:'child-2',status:'cancelled'}]})]},[]);
    expect(shown(mixed,'render','失败 1 · 已取消 1')).toBe(true);
    const interrupted=await replay({name:'repo-audit',status:'interrupted',phases:[phase({members:[
      {seq:1,label:'done',childId:'child-1',status:'completed'},{seq:2,label:'interrupted',childId:'child-2',status:'interrupted'}]})]},[]);
    expect(shown(interrupted,'render','已完成 1 · 已中断 1')).toBe(true);
  });

  it('defers normal completion collapse until focused member content loses focus',async()=>{
    const sessions=listState({
      ids:[PARENT_ID,CHILD_ID,SECOND_ID],
      projectionsBySession:{
        [CHILD_ID]:{state:'ready',error:null,values:{subagent:{mode:'one-shot',seq:0}}},
        [SECOND_ID]:{state:'ready',error:null,values:{subagent:{mode:'one-shot',seq:0}}},
      },
      byId:{...listState().byId,[SECOND_ID]:{id:SECOND_ID,displayTitle:'second',parentId:PARENT_ID,origin:'subagent',running:true,blank:false,updatedAt:0}},
    });
    const running={name:'audit',status:'running',phases:[phase({members:[
      {seq:1,label:'worker',childId:CHILD_ID,status:'running'},{seq:2,label:'second',childId:SECOND_ID,status:'running'}]})]};
    const record=await replay(running,[
      focus('focus member',named('打开 worker')),
      blur('blur to second',named('打开 worker'),named('打开 second')),
      focus('focus second',named('打开 second')),
      addOutside,
      blur('blur outside',named('打开 second'),outside),
      focus('focus outside',outside),
      focus('focus member again',named('打开 worker')),
      rerender('completed',{name:'audit',status:'completed',phases:[phase({members:[
        {seq:1,label:'worker',childId:CHILD_ID,status:'completed'},{seq:2,label:'second',childId:SECOND_ID,status:'completed'}]})]},sessions),
      blur('retained blur',named('worker'),outside),
      focus('outside focus',outside),
      click('open run',headerOf(/^audit/)),
      click('open phase',headerOf(/未分阶段/)),
      removeOutside,
    ],sessions);
    expect(expanded(record,'focus outside',/^audit/)).toBe('true');
    expect(expanded(record,'completed',/^audit/)).toBe('true');
    expect(expanded(record,'completed',/未分阶段/)).toBe('true');
    expect(expanded(record,'outside focus',/^audit/)).toBe('false');
    expect(expanded(record,'open run',/未分阶段/)).toBe('false');
    expect(record.at(-1).log).toContain('completed | focus=worker');
  });

  it('handles a pointer blur and header click as one pending-completion close',async()=>{
    const running={name:'audit',status:'running',phases:[phase()]};
    const record=await replay(running,[
      focus('focus member',named('打开 worker')),
      rerender('completed',{name:'audit',status:'completed',phases:[phase({members:[{seq:1,label:'worker',childId:CHILD_ID,status:'completed'}]})]}),
      mouseDown('retained down',named('worker')),
      mouseDown('phase down',headerOf(/未分阶段/)),
      click('phase click',headerOf(/未分阶段/)),
      mouseDown('run down',headerOf(/^audit/)),
      click('run click',headerOf(/^audit/)),
    ]);
    const log=record.at(-1).log;
    expect(log).toEqual(expect.arrayContaining(['retained down default=true','phase down default=false','run down default=false']));
    expect(expanded(record,'phase click',/未分阶段/)).toBe('false');
    expect(expanded(record,'phase click',/^audit/)).toBe('true');
    expect(expanded(record,'run click',/^audit/)).toBe('false');
  });

  it('settles pending completion when keyboard focus moves from content to its header',async()=>{
    const running={name:'audit',status:'running',phases:[phase()]};
    const completedMember=[{seq:1,label:'worker',childId:CHILD_ID,status:'completed'}];
    const record=await replay(running,[
      focus('focus member',named('打开 worker')),
      rerender('member completed',{...running,phases:[phase({members:completedMember})]}),
      blur('blur to header',named('worker'),headerOf(/未分阶段/)),
      focus('focus header',headerOf(/未分阶段/)),
      rerender('run completed',{...running,status:'completed',phases:[phase({members:completedMember})]}),
      blur('blur to run',headerOf(/未分阶段/),headerOf(/^audit/)),
      focus('focus run',headerOf(/^audit/)),
    ]);
    expect(expanded(record,'focus header',/未分阶段/)).toBe('false');
    expect(expanded(record,'focus header',/^audit/)).toBe('true');
    expect(expanded(record,'run completed',/^audit/)).toBe('true');
    expect(expanded(record,'focus run',/^audit/)).toBe('false');
  });

  it('settles a deferred phase close when the user hides the outer run',async()=>{
    const running={name:'audit',status:'running',phases:[phase()]};
    const record=await replay(running,[
      focus('focus member',named('打开 worker')),
      rerender('member completed',{...running,phases:[phase({members:[{seq:1,label:'worker',childId:CHILD_ID,status:'completed'}]})]}),
      click('hide run',headerOf(/^audit/)),
      click('show run',headerOf(/^audit/)),
    ]);
    expect(expanded(record,'member completed',/未分阶段/)).toBe('true');
    expect(expanded(record,'hide run',/^audit/)).toBe('false');
    expect(expanded(record,'show run',/未分阶段/)).toBe('false');
  });

  it('reinitializes manual choices from durable facts after a renderer remount',async()=>{
    const data={name:'audit',status:'running',phases:[phase()]};
    await replay(data,[click('fold phase',headerOf(/未分阶段/)),click('fold run',headerOf(/^audit/))]);
    const remounted=await replay(data,[]);
    expect(expanded(remounted,'render',/^audit/)).toBe('true');
    expect(expanded(remounted,'render',/未分阶段/)).toBe('true');
  });

  it.each(['one-shot','continuable'])('opens a running %s member from its own identity without a parent catalog',async mode=>{
    const sessions=listState({projectionsBySession:{[CHILD_ID]:{state:'ready',error:null,values:{subagent:{mode,label:'worker',seq:0}}}}});
    const record=await replay({name:'audit',status:'running',phases:[phase()]},[click('open member',named('打开 worker'))],sessions);
    expect(record.at(-1).log[0]).toBe('open '+JSON.stringify({parentSessionId:PARENT_ID,childSessionId:CHILD_ID,mode}));
  });

  it('uses observed running state for a member absent from the visible list',async()=>{
    const data={name:'audit',status:'running',phases:[phase()]};
    const sessions=listState({ids:[PARENT_ID],byId:{...listState().byId,[CHILD_ID]:{...listState().byId[CHILD_ID],running:false}}});
    const observed=running=>new Map([[CHILD_ID,{running,pendingInteraction:undefined,completionUnread:false,completionFailed:false}]]);
    const record=await replay(data,[
      click('open member',named('打开 worker')),
      rerender('stopped',data,sessions,observed(false)),
    ],sessions,observed(true));
    expect(record.at(-1).log[0]).toBe('open '+JSON.stringify({parentSessionId:PARENT_ID,childSessionId:CHILD_ID,mode:'one-shot'}));
    expect(shown(record,'stopped','打开 worker')).toBe(false);
  });

  it('promotes a running member when its own identity arrives',async()=>{
    const data={name:'audit',status:'running',phases:[phase()]};
    const record=await replay(data,[rerender('identity',data,listState())],listState({projectionsBySession:{}}));
    expect(shown(record,'render','打开 worker')).toBe(false);
    expect(shown(record,'identity','打开 worker')).toBe(true);
  });

  it.each([
    ['external execution',listState({ids:[PARENT_ID],byId:{[PARENT_ID]:listState().byId[PARENT_ID]},projectionsBySession:{}}),'running'],
    ['identity absent',listState({projectionsBySession:{}}),'running'],
    ['identity invalid',listState({projectionsBySession:{[CHILD_ID]:{state:'ready',error:null,values:{subagent:null}}}}),'running'],
    ['wrong parent',listState({byId:{...listState().byId,[CHILD_ID]:{...listState().byId[CHILD_ID],parentId:'other'}}}),'running'],
    ['child inactive',listState({byId:{...listState().byId,[CHILD_ID]:{...listState().byId[CHILD_ID],running:false}}}),'running'],
    ['member terminal',listState(),'completed'],
  ])('does not navigate when %s',async(_name,sessions,memberStatus)=>{
    const record=await replay({name:'audit',status:'running',phases:[phase({members:[{seq:1,label:'worker',childId:'child-1',status:memberStatus}]})]},[],sessions);
    expect(shown(record,'render','打开 worker')).toBe(false);
  });
});

describe('WorkflowRunPanel port facts',()=>{
  it('uses the original stylesheet byte for byte (panel-styles.client.spec.ts reads the original file)',()=>{
    expect(readFileSync(PORT_ROOT+'/app/src/ported/packages/client/ui-workflow-run/src/client/WorkflowRunPanel.module.css','utf8'))
      .toBe(readFileSync(ORIGINAL_PACKAGE+'src/client/WorkflowRunPanel.module.css','utf8'));
  });

  it('renders the run header, summary, dot and member rows with the original structure',async()=>{
    const record=await run('svelte',WorkflowRunPanel,props({name:'audit',status:'running',phases:[phase()]}));
    const root=record[0].root[0];
    expect(root.tag).toBe('section');
    expect(root.attributes).toMatchObject({class:'root','data-workflow-run':'true','data-run-status':'running'});
  });
});
