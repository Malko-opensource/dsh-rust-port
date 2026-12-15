// ui-agent-team parity: the ORIGINAL React components (packages/client/ui-agent-team/src/client/*.tsx @ 841f76d) and the
// Svelte port (app/src/agent-team) get the same props and the same scripted steps; normalized DOM (body portals
// included) and the callback log are compared after each step. The steps replay the interactions of the original
// .tsx specs (team-board, team-command, team-mode, team-disable-confirmation, team-disable-confirmation-callbacks):
// each `it` names the spec case it covers. The Session panel Factories render the markup the team-board spec gives them
// (agent-team/panel-factories.js).
import {afterEach,describe,expect,it,vi} from 'vitest';
import {both,click,keydown,observe,store,translator} from './experimental-ui-kit.js';
import {context,renderFactorySlot} from './agent-team/panel-factories.js';
import * as original from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-agent-team/src/client/TeamBoard.tsx';
import {TeamCommandRow as OriginalCommand} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-agent-team/src/client/TeamCommandRow.tsx';
import {TeamDisableConfirmation as OriginalDisable} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-agent-team/src/client/TeamDisableConfirmation.tsx';
import {TeamModePane as OriginalPane,TeamModeToggle as OriginalToggle} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-agent-team/src/client/TeamModeToggle.tsx';
import {createTeamBoardStore} from '../../../app/src/ported/packages/client/ui-agent-team/src/client/team-board-store.ts';
import TeamBoard from '../../../app/src/agent-team/TeamBoard.svelte';
import TeamProgress from '../../../app/src/agent-team/TeamProgress.svelte';
import TeamCommandRow from '../../../app/src/agent-team/TeamCommandRow.svelte';
import TeamDisableConfirmation from '../../../app/src/agent-team/TeamDisableConfirmation.svelte';
import TeamModeToggle from '../../../app/src/agent-team/TeamModeToggle.svelte';
import TeamModePane from '../../../app/src/agent-team/TeamModePane.svelte';
import * as dictionaries from '../../../app/src/ported/packages/client/ui-agent-team/src/client/locales.ts';

const {zh,en}=dictionaries;
const LOCALES={zh,en,ja:dictionaries.ja,es:dictionaries.es,fr:dictionaries.fr,de:dictionaries.de,ru:dictionaries.ru,pt:dictionaries.pt};
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();vi.unstubAllGlobals();vi.restoreAllMocks();});
const same=([expected,actual])=>{expect(actual).toEqual(expected);return expected;};
// The HoverCard primitive (not this package) names its CSS anchor after a generated id (React useId, Svelte
// $props.id()) and React leaves an emptied `style=""` behind on its root after the card closes, which the Svelte
// primitive removes. Only those two are renamed/dropped, for the hover-card case.
function hoverNeutral(tree) {
  const seen=new Map();
  const walk=node=>{
    if(Array.isArray(node)) return node.map(walk);
    if(!node || typeof node!=='object') return node;
    if(node.tag) {
      const attributes={...node.attributes};
      if(attributes.style==='') delete attributes.style;
      if(attributes.style) attributes.style=attributes.style.replace(/--dsh-hover-card-[\w-]+/g,token=>{
        if(!seen.has(token)) seen.set(token,'--dsh-hover-card-<'+seen.size+'>');
        return seen.get(token);
      });
      return {...node,attributes,children:node.children.map(walk)};
    }
    return Object.fromEntries(Object.entries(node).map(([k,v])=>[k,walk(v)]));
  };
  return walk(tree);
}
const step=(label,fn)=>[label,async({dispatch})=>{dispatch(fn);}];
const clickText=(selector,text)=>async({queryAll,dispatch})=>{
  const node=queryAll(selector).find(element=>element.textContent===text);
  if(!node) throw new Error(`no ${selector} with ${text}`);
  dispatch(()=>node.click());
};
const keyOnDocument=key=>async({dispatch})=>{dispatch(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key,bubbles:true,cancelable:true})));};
const settleAsync=async({dispatch})=>{for(let i=0;i<5;i++) await dispatch(async()=>{await Promise.resolve();});};

// ---------------------------------------------------------------- TeamBoard / TeamProgress (team-board.client.spec.tsx)
const SESSION='root-session-id',WORKER='worker-id',NESTED='nested-id';
const task={id:'task-1',revision:1,subject:'Implement runtime',description:'Build the Team runtime',status:'in_progress',ownerId:SESSION,
  ownerName:'lead',blockedBy:[],writeScopes:['src'],ready:false,writeScopeWarnings:['write scopes overlap with task-2']};
const team={enabled:true,tasks:[task]};
const named=(id,status)=>({...task,id,subject:id,status,ready:true});
const ready=value=>({state:'ready',error:null,values:{agentTeam:value}});

function board({value=team,projections,sessionId=SESSION,dictionary=zh,shared}={}) {
  const stores={};
  const props=(framework,log,React)=>{
    stores.sessions=store({ids:[SESSION],byId:{[SESSION]:{id:SESSION,displayTitle:SESSION}},phase:'ready',
      projectionsBySession:projections??{[SESSION]:ready(value)}});
    stores.board=shared??createTeamBoardStore().create();
    const sessions=observe(stores.sessions,framework,React);
    return {sessionId,useProjection:(key,select=v=>v)=>sessions(state=>select(state.projectionsBySession[sessionId]?.values[key])),
      useSessions:sessions,useStore:observe(stores.board,framework,React),actions:stores.board.actions,
      renderFactorySlot:renderFactorySlot(framework,React),t:translator(dictionary)};
  };
  const set=(id,snapshot)=>step('projection',()=>stores.sessions.set(current=>({...current,projectionsBySession:{...current.projectionsBySession,[id]:snapshot}})));
  return {stores,props,set};
}
const runBoard=async(options,steps=[])=>{
  const b=board(options);
  return same(await both(original.TeamBoard,TeamBoard,b.props,typeof steps==='function'?steps(b):steps,{svelte:{context}}));
};
const runProgress=async options=>same(await both(original.TeamProgress,TeamProgress,board(options).props,[],{svelte:{context}}));
const row=subject=>`[data-team-task="${subject}"] button[aria-controls]`;

describe('TeamBoard',()=>{
  it('compact closed rows, expansion of one task at a time (spec cases 1-2)',async()=>{
    await runBoard();
    const longSubject='A complete subject that must remain readable when the task is expanded';
    const description='First line\n'.repeat(30)+'Final description line';
    await runBoard({value:{...team,tasks:[{...task,subject:longSubject,description},{...task,id:'task-2',subject:'Review implementation',ownerId:WORKER,ownerName:'worker'}]}},[
      ['open first',click('[data-team-task="task-1"] button[aria-controls]')],
      ['open second',click('[data-team-task="task-2"] button[aria-controls]')],
      ['close second',click('[data-team-task="task-2"] button[aria-controls]')],
    ]);
  });
  it('orders in progress, pending, completed and drops deleted tombstones; progress counts (spec case 3)',async()=>{
    const value={...team,tasks:[{...task,subject:'Pending first',status:'pending',ready:true},{...task,id:'task-2',subject:'Completed second',status:'completed'},
      {...task,id:'third',subject:'Active third'},{...task,id:'deleted',subject:'Deleted task',status:'deleted'}]};
    const records=await runBoard({value},[['open completed',click(row('task-2'))]]);
    expect(JSON.stringify(records.at(-1).root)).toContain('Build the Team runtime');
    await runProgress({value});
  });
  it('keeps source order in groups and shows six tasks without a fold (spec case 4)',async()=>{
    await runBoard({value:{...team,tasks:[named('done-1','completed'),named('wait-1','pending'),named('run-1','in_progress'),named('done-2','completed'),
      named('wait-2','pending'),named('run-2','in_progress')]}});
  });
  it('holds two of seven tasks behind the fold Factory, unfolds and folds again (spec cases 5-6)',async()=>{
    const value={...team,tasks:[named('done-1','completed'),named('done-2','completed'),named('run-1','in_progress'),named('wait-1','pending'),
      named('wait-2','pending'),named('wait-3','pending'),named('wait-4','pending')]};
    const records=await runBoard({value},[['unfold',click('[data-fold]')],['fold',click('[data-fold]')]]);
    expect(JSON.stringify(records[0].root)).toContain('显示其余 2 个（共享任务）');
    await runProgress({value});
    // The fold lives in the Session store: a remount with the same store shows every task.
    const shared=createTeamBoardStore().create();
    shared.actions.unfoldedSet(true);
    await runBoard({value:{...team,tasks:Array.from({length:8},(_,index)=>named(`wait-${index}`,'pending'))},shared});
  });
  it('announces blocked status, the unowned fallback, the pending glyph and the owner-only details (spec cases 8-11)',async()=>{
    const {ownerId:_a,ownerName:_b,...unowned}=task;
    await runBoard({value:{...team,tasks:[{...unowned,status:'pending',blockedBy:['task-2','missing']},{...task,id:'task-2',subject:'Prepare shared types',status:'completed'}]}},
      [['open',click(row('task-1'))]]);
    await runBoard({value:{...team,tasks:[{...task,status:'pending',ready:true,description:'',writeScopes:[],writeScopeWarnings:[]}]}},[['open',click(row('task-1'))]]);
    await runBoard({value:{...team,tasks:[{...task,ownerId:NESTED,ownerName:'worker/checker'}]}},[['open',click(row('task-1'))]]);
    const {ownerName:_c,...historical}=task;
    await runBoard({value:{...team,tasks:[{...historical,ownerId:WORKER}]}},[['open',click(row('task-1'))]]);
  });
  it('follows Team enablement, absent baselines, empty and deleted-only snapshots, and only the current Session (spec cases 12-14, 16)',async()=>{
    await runBoard({},b=>[b.set(SESSION,ready({...team,enabled:false})),b.set(SESSION,ready(team))]);
    await runProgress({value:{...team,enabled:false}});
    await runBoard({projections:{}},b=>[b.set(SESSION,{state:'idle',error:null,values:{agentTeam:team}}),b.set(SESSION,{state:'idle',error:null,values:{}}),
      b.set(SESSION,ready({enabled:true,tasks:[]})),b.set(SESSION,ready({enabled:true,tasks:[{...task,status:'deleted'}]}))]);
    await runBoard({sessionId:WORKER},b=>[b.set(WORKER,ready({...team,tasks:[{...task,subject:'Current task'}]})),
      b.set(SESSION,ready({...team,tasks:[{...task,subject:'Other task'}]}))]);
    await runBoard({},b=>[b.set(SESSION,{state:'ready',error:null,values:{agentTeam:{enabled:true,tasks:[]},subagentCatalog:[{id:WORKER,createdAt:0,mode:'continuable',label:'Worker'}]}})]);
  });
  it('keeps failures beside tasks, alone without visible tasks, and nothing while disabled (spec case 15)',async()=>{
    await runBoard({value:{...team,failure:'revision is not contiguous'}},b=>[
      b.set(SESSION,ready({enabled:true,tasks:[],failure:'invalid task'})),
      b.set(SESSION,ready({enabled:true,tasks:[{...task,status:'deleted'}],failure:'invalid task'})),
      b.set(SESSION,ready({enabled:false,tasks:[],failure:'invalid task'}))]);
    await runProgress({value:{enabled:true,tasks:[],failure:'invalid task'}});
  });
  it('ties live updates and expansion to task identity; English copy (spec cases 17-18)',async()=>{
    await runBoard({},b=>[['open',click(row('task-1'))],b.set(SESSION,ready({...team,tasks:[{...task,id:'task-2',subject:'New task',status:'pending',ready:true},
      {...task,status:'completed',description:'Updated details'}]})),b.set(SESSION,ready({...team,tasks:[{...task,status:'deleted'}]}))]);
    await runBoard({dictionary:en},[['open',click(row('task-1'))]]);
    await runProgress({dictionary:en});
  });
  it('shows the subject, owner, description and state in a hover card after 500ms and none while expanded (spec case 20)',async()=>{
    vi.useFakeTimers();
    vi.stubGlobal('matchMedia',vi.fn(query=>({matches:query==='(any-hover: hover)',addEventListener(){},removeEventListener(){}})));
    const anchor='[data-team-task="task-1"] button[aria-controls]';
    const enter=async({query,dispatch})=>{dispatch(()=>{const node=query(anchor).parentElement;
      node.dispatchEvent(new PointerEvent('pointerover',{bubbles:true,pointerType:'mouse'}));node.dispatchEvent(new PointerEvent('pointerenter',{pointerType:'mouse'}));});};
    const leave=async({query,dispatch})=>{dispatch(()=>{const node=query(anchor).parentElement;
      node.dispatchEvent(new PointerEvent('pointerout',{bubbles:true,pointerType:'mouse'}));node.dispatchEvent(new PointerEvent('pointerleave',{pointerType:'mouse'}));});};
    const wait=ms=>async({dispatch})=>{dispatch(()=>{vi.advanceTimersByTime(ms);});};
    const b=board();
    const [expected,actual]=await both(original.TeamBoard,TeamBoard,b.props,[['enter',enter],['499',wait(499)],['500',wait(1)],
      ['expand',click(anchor)],['200',wait(200)],['leave',leave],['enter again',enter],['500 again',wait(500)]],{svelte:{context}});
    const records=same([hoverNeutral(expected),hoverNeutral(actual)]);
    expect(JSON.stringify(records[3])).toContain('负责人：lead');
    expect(JSON.stringify(records.at(-1))).not.toContain('data-session-panel-details');
  });
});

// ---------------------------------------------------------------- TeamCommandRow (team-command.client.spec.tsx)
const command=(args,outcome)=>({kind:'command',seq:1,time:1,commandId:'team-command',name:'team',args,outcome});
const runCommand=async(node,dictionary=en,steps=[])=>same(await both(OriginalCommand,TeamCommandRow,()=>({node,t:translator(dictionary)}),steps));
describe('TeamCommandRow',()=>{
  it.each(Object.keys(LOCALES))('running, success, empty and failure outcomes in %s (spec describe.each)',async locale=>{
    const dictionary=LOCALES[locale];
    for(const args of ['status','ON','',null]) await runCommand(command(args,null),dictionary);
    await runCommand(command('status',{kind:'success',text:'Agent Teams enabled.'}),dictionary);
    for(const text of [undefined,'']) await runCommand(command(null,{kind:'success',...text===undefined?{}:{text}}),dictionary);
    const raw='  Save failed\r\nThe original diagnostic remains available.\n';
    await runCommand(command('on',{kind:'error',text:raw}),dictionary,[
      ['enter',keydown('[data-disclosure-row][role="button"]','Enter')],['space',keydown('[data-disclosure-row][role="button"]',' ')]]);
    for(const text of [undefined,'','\n   ']) await runCommand(command('on',{kind:'error',...text===undefined?{}:{text}}),dictionary);
  });
  it('expands a long single-line failure and relocalizes the title without rewriting output (spec cases 2-4)',async()=>{
    await runCommand(command('off',{kind:'error',text:'The original failure detail '.repeat(20)}),en,[['open',click('[data-disclosure-row][role="button"]')]]);
    for(const kind of ['success','error']) {
      const node=command('status',{kind,text:'Recorded output\nAdditional recorded detail.'});
      await runCommand(node,en,[['open',click('[data-disclosure-row][role="button"]')],['zh',async({update})=>update({t:translator(zh)})]]);
    }
  });
});

// ---------------------------------------------------------------- TeamModeToggle / TeamModePane (team-mode.client.spec.tsx)
function modeProps(enabled,{select,child,requested=false,locked=false,dictionary=zh}={}) {
  return (framework,log)=>({
    sessionId:'root',
    useSession:pick=>pick({subagent:child==='addressed'?{}:null}),
    useSessions:pick=>pick({byId:child==='listed'?{root:{origin:'subagent'}}:{}}),
    useProjection:key=>{
      if(child!==undefined) log.push(['useProjection',key]);
      return key==='modelSelection'
        ? requested==='loading'?undefined:{lastUsed:requested?{provider:'mock',model:'mock'}:null,next:{provider:'mock',model:'mock'}}
        : enabled===undefined?undefined:{enabled,tasks:[]};
    },
    locked,openPane:value=>log.push(['openPane',value]),dismiss:()=>log.push(['dismiss']),reportFailure:text=>log.push(['reportFailure',text]),
    selectTeamMode:async value=>{log.push(['selectTeamMode',value]);return select?select(value):null;},
    requestDisableConfirmation:()=>log.push(['requestDisableConfirmation']),
    t:translator(dictionary),
  });
}
const focusState=async({log})=>{log.push(['focused',document.activeElement?.getAttribute('role') ?? document.activeElement?.tagName]);};
describe('TeamModeToggle and TeamModePane',()=>{
  it.each(Object.keys(LOCALES))('opens the settings pane from the %s summary without changing mode (spec cases 1-3)',async locale=>{
    for(const enabled of [false,true]) {
      const records=same(await both(OriginalToggle,TeamModeToggle,modeProps(enabled,{dictionary:LOCALES[locale]}),[['open',click('[role="menuitem"]')]]));
      expect(records.at(-1).log).toEqual([['openPane',{key:'agent-team',title:LOCALES[locale]['command.title']}]]);
    }
  });
  it('blocks navigation while locked and while model history loads still opens (spec cases 2-3)',async()=>{
    same(await both(OriginalToggle,TeamModeToggle,modeProps(true,{locked:true}),[['click',click('[role="menuitem"]')]]));
    same(await both(OriginalToggle,TeamModeToggle,modeProps(false,{requested:'loading'}),[['click',click('[role="menuitem"]')]]));
  });
  it('blocks repeated writes while the persisted mode is pending, and follows the projection (spec case 4)',async()=>{
    for(const enabled of [false,true]) {
      let resolve;
      const records=same(await both(OriginalPane,TeamModePane,modeProps(enabled,{select:()=>new Promise(r=>{resolve=r;})}),[
        ['focus',focusState],['toggle',click('[role="switch"]')],['again',click('[role="switch"]')],['again',click('[role="switch"]')],
        ['settle',async({dispatch})=>{await dispatch(async()=>{resolve(null);await Promise.resolve();});}],
        ['projection',async({update})=>update({useProjection:key=>key==='modelSelection'?{lastUsed:null}:{enabled:!enabled,tasks:[]}})]]));
      expect(records.at(-1).log.filter(entry=>entry[0]==='selectTeamMode')).toEqual([['selectTeamMode',!enabled]]);
    }
  });
  it.each(['returned','error','string'])('reports a rejected write through the menu host (%s) (spec case 5)',async failure=>{
    const records=same(await both(OriginalPane,TeamModePane,modeProps(false,{select:()=>{
      if(failure==='error') throw new Error('offline');
      if(failure==='string') throw 'offline';
      return 'offline';
    }}),[['toggle',click('[role="switch"]')],['settle',settleAsync]]));
    expect(records.at(-1).log.at(-1)[0]).toBe('reportFailure');
  });
  it.each(Object.keys(LOCALES))('shows the full %s explanation, autofocusing the unlocked switch (spec case 6)',async locale=>{
    for(const locked of [false,true]) same(await both(OriginalPane,TeamModePane,modeProps(false,{locked,dictionary:LOCALES[locale]}),[['focus',focusState]]));
  });
  it('confirms a disable after a recorded request, enables directly, and waits for model history (spec cases 7-10)',async()=>{
    const confirm=same(await both(OriginalPane,TeamModePane,modeProps(true,{requested:true}),[['toggle',click('[role="switch"]')]]));
    expect(confirm.at(-1).log).toEqual([['dismiss'],['requestDisableConfirmation']]);
    for(const requested of [false,true]) same(await both(OriginalPane,TeamModePane,modeProps(false,{requested}),[['toggle',click('[role="switch"]')],['settle',settleAsync]]));
    same(await both(OriginalPane,TeamModePane,modeProps(true),[['toggle',click('[role="switch"]')],['settle',settleAsync]]));
    same(await both(OriginalPane,TeamModePane,modeProps(true,{requested:'loading'}),[['toggle',click('[role="switch"]')]]));
  });
  it('hides both until the projection exists and on addressed or listed child Sessions (spec cases 11-12)',async()=>{
    for(const [Original,Port] of [[OriginalToggle,TeamModeToggle],[OriginalPane,TeamModePane]]) {
      same(await both(Original,Port,modeProps(undefined)));
      for(const child of ['addressed','listed']) {
        const records=same(await both(Original,Port,modeProps(false,{child})));
        expect(records[0].log).toEqual([]);
      }
    }
  });
});

// ---------------------------------------------------------------- TeamDisableConfirmation (team-disable-confirmation*.spec.tsx)
const ORIGINAL_SESSION='original-session',REPLACEMENT='replacement-session';
/** `makeDisable()` is called once per framework run, so each run gets its own outcome sequence. */
function disableProps(request,makeDisable) {
  const stores={};
  const props=(framework,log,React)=>{
    // Each run starts with focus on <body>: the modal layer records the focused element as its return target.
    if(document.activeElement instanceof HTMLElement) document.activeElement.blur();
    stores.request=store(request);
    const disable=makeDisable();
    return {useDisableRequest:observe(stores.request,framework,React),t:translator(zh),
      cancelDisable:sessionId=>log.push(['cancelDisable',sessionId]),
      disableTeam:sessionId=>{log.push(['disableTeam',sessionId]);return disable(sessionId);}};
  };
  return {stores,props};
}
const button=key=>clickText('button',zh[key]);
// The modal layer's automatic focus marks its focused control with data-dsh-automatic-focus until that control blurs
// (ui-primitives focus.ts focusWithoutRing, the primitive, not this package). Under load the React run's control
// sometimes loses that marker between a disable and re-enable of the focused Cancel button while the Svelte run's keeps
// it (and the reverse), so only that one attribute is dropped from the dialog comparisons; which control holds focus is
// compared through the log (focusState).
function withoutFocusMarker(tree) {
  if(Array.isArray(tree)) return tree.map(withoutFocusMarker);
  if(!tree || typeof tree!=='object') return tree;
  if(tree.tag) {
    const {'data-dsh-automatic-focus':_,...attributes}=tree.attributes;
    return {...tree,attributes,children:tree.children.map(withoutFocusMarker)};
  }
  return Object.fromEntries(Object.entries(tree).map(([k,v])=>[k,withoutFocusMarker(v)]));
}
const sameDialog=([expected,actual])=>same([withoutFocusMarker(expected),withoutFocusMarker(actual)]);
const closeButton=click(`button[aria-label="${zh['disable.close']}"]`);
describe('TeamDisableConfirmation',()=>{
  it('renders nothing without a request, and the localized dialog with a focused cancel (spec cases 1-2)',async()=>{
    sameDialog(await both(OriginalDisable,TeamDisableConfirmation,disableProps(null,()=>async()=>null).props));
    sameDialog(await both(OriginalDisable,TeamDisableConfirmation,disableProps({sessionId:ORIGINAL_SESSION},()=>async()=>null).props,[['focus',focusState]]));
  });
  it.each(['cancel','close','Escape'])('dismisses through %s without disabling Team (spec case 3)',async action=>{
    const d=disableProps({sessionId:ORIGINAL_SESSION},()=>async()=>null);
    const records=sameDialog(await both(OriginalDisable,TeamDisableConfirmation,d.props,[
      [action,action==='Escape'?keyOnDocument('Escape'):action==='close'?closeButton:button('disable.cancel')],
      step('request cleared',()=>d.stores.request.set(null)),['Escape',keyOnDocument('Escape')]]));
    expect(records.at(-1).log).toEqual([['cancelDisable',ORIGINAL_SESSION]]);
  });
  it('disables once and blocks cancellation until success (spec case 4, callbacks spec)',async()=>{
    let resolve;
    const d=disableProps({sessionId:ORIGINAL_SESSION},()=>()=>new Promise(r=>{resolve=r;}));
    const records=sameDialog(await both(OriginalDisable,TeamDisableConfirmation,d.props,[
      ['focus',focusState],['confirm',button('disable.confirm')],['focus',focusState],['confirm again',button('disable.confirm')],['cancel',button('disable.cancel')],['close',closeButton],
      ['Escape',keyOnDocument('Escape')],['resolve',async({dispatch})=>{await dispatch(async()=>{resolve(null);await Promise.resolve();});}],
      step('request cleared',()=>d.stores.request.set(null))]));
    expect(records.at(-1).log.filter(entry=>entry[0]!=='focused')).toEqual([['disableTeam',ORIGINAL_SESSION],['cancelDisable',ORIGINAL_SESSION]]);
  });
  it('keeps one disable operation pending despite repeated callbacks (team-disable-confirmation-callbacks spec)',async()=>{
    // The callbacks spec keeps the buttons natively enabled to reach the form's own guard. Here the step strips the
    // native `disabled` from the rendered buttons: React still drops the clicks (its button props stay disabled), the
    // port reaches its handlers, so only the form's `saving` guard keeps the log equal.
    let resolve;
    const d=disableProps({sessionId:ORIGINAL_SESSION},()=>()=>new Promise(r=>{resolve=r;}));
    const enable=async({queryAll})=>{for(const node of queryAll('button')) node.disabled=false;};
    const records=sameDialog(await both(OriginalDisable,TeamDisableConfirmation,d.props,[['confirm',button('disable.confirm')],['enable',enable],
      ['confirm again',button('disable.confirm')],['cancel',button('disable.cancel')],
      ['resolve',async({dispatch})=>{await dispatch(async()=>{resolve(null);await Promise.resolve();});}]]));
    expect(records.at(-1).log).toEqual([['disableTeam',ORIGINAL_SESSION],['cancelDisable',ORIGINAL_SESSION]]);
  });
  it.each(['returned','error','string'])('keeps a %s failure visible and allows retry (spec case 5)',async failure=>{
    let resolve;
    const d=disableProps({sessionId:ORIGINAL_SESSION},()=>{let calls=0;return async()=>{
      if(calls++>0) return new Promise(r=>{resolve=r;});
      if(failure==='error') throw new Error('offline');
      if(failure==='string') throw 'offline';
      return 'offline';
    };});
    sameDialog(await both(OriginalDisable,TeamDisableConfirmation,d.props,[['confirm',button('disable.confirm')],['settle',settleAsync],
      step('same request',()=>d.stores.request.set({sessionId:ORIGINAL_SESSION})),['retry',button('disable.confirm')],
      ['resolve',async({dispatch})=>{await dispatch(async()=>{resolve(null);await Promise.resolve();});}]]));
  });
  it('clears the failure for a different Session and isolates a replacement from the old pending outcome (spec cases 6-7)',async()=>{
    const d=disableProps({sessionId:ORIGINAL_SESSION},()=>{let calls=0;return async()=>calls++===0?'old failure':null;});
    sameDialog(await both(OriginalDisable,TeamDisableConfirmation,d.props,[['confirm',button('disable.confirm')],['settle',settleAsync],
      step('replacement',()=>d.stores.request.set({sessionId:REPLACEMENT})),['confirm',button('disable.confirm')],['settle',settleAsync]]));
    for(const outcome of ['success','returned','error']) {
      const pending=[];
      const r=disableProps({sessionId:ORIGINAL_SESSION},()=>()=>new Promise((resolve,reject)=>{pending.push({resolve,reject});}));
      const records=sameDialog(await both(OriginalDisable,TeamDisableConfirmation,r.props,[['confirm',button('disable.confirm')],
        step('replacement',()=>r.stores.request.set({sessionId:REPLACEMENT})),['confirm',button('disable.confirm')],
        ['old outcome',async({dispatch})=>{await dispatch(async()=>{const old=pending.shift();
          if(outcome==='error') old.reject(new Error('old failure')); else old.resolve(outcome==='success'?null:'old failure');await Promise.resolve();});}],
        ['confirm again',button('disable.confirm')],['Escape',keyOnDocument('Escape')],
        ['new outcome',async({dispatch})=>{await dispatch(async()=>{pending.shift().resolve(null);await Promise.resolve();});}]]));
      expect(records.at(-1).log.filter(entry=>entry[0]==='cancelDisable')).toEqual(outcome==='success'
        ? [['cancelDisable',ORIGINAL_SESSION],['cancelDisable',REPLACEMENT]] : [['cancelDisable',REPLACEMENT]]);
    }
  });
});
