// Parity: original liveshare client components (React) vs the Svelte port in app/src/experimental/liveshare.
// Replays the original package's viewer-seat, user-origin, viewer-brand and viewer-session-row client specs.
import {afterEach,expect,it,vi} from 'vitest';
import {both,click,fixed,observe,run,store} from './experimental-ui-kit.js';
import {en,pointer,settle,stubHoverApis,t} from './liveshare-helpers.js';
import {ViewerSeat as OViewerSeat} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-seat.tsx';
import {ViewerModelSeat as OViewerModelSeat} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-model.tsx';
import {ViewerPermissionSeat as OViewerPermissionSeat} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-permission.tsx';
import {SharedSessionOrigin as OSharedSessionOrigin} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/user-origin.tsx';
import {rememberOwnerDisplay as oRemember,forgetOwnerDisplay as oForget} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/owner-display.ts';
import {ViewerBrandMark as OViewerBrandMark,ViewerBrandName as OViewerBrandName} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-brand.tsx';
import {viewerContextFacts as oFacts} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-context.ts';
import * as oRow from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-session-row.tsx';
import ViewerSeat from '../../../app/src/experimental/liveshare/ViewerSeat.svelte';
import ViewerModelSeat from '../../../app/src/experimental/liveshare/ViewerModelSeat.svelte';
import ViewerPermissionSeat from '../../../app/src/experimental/liveshare/ViewerPermissionSeat.svelte';
import SharedSessionOrigin from '../../../app/src/experimental/liveshare/SharedSessionOrigin.svelte';
import ViewerBrandMark from '../../../app/src/experimental/liveshare/ViewerBrandMark.svelte';
import ViewerBrandName from '../../../app/src/experimental/liveshare/ViewerBrandName.svelte';
import ViewerForkMarker from '../../../app/src/experimental/liveshare/ViewerForkMarker.svelte';
import {rememberOwnerDisplay,forgetOwnerDisplay} from '../../../app/src/experimental/liveshare/owner-display.js';
import {viewerContextFacts} from '../../../app/src/experimental/liveshare/viewer-context.js';

afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();vi.unstubAllGlobals();oForget();forgetOwnerDisplay();
  oFacts.set({});viewerContextFacts.set({});});

for(const readOnly of [true,false]) it(`ViewerSeat readOnly=${readOnly}`,async()=>{
  const props=(_f,log)=>({kind:'permission',value:'Writable',title:'The session permission',note:'Viewers cannot change this',
    readOnly,select:()=>log.push('select')});
  const [expected,actual]=await both(OViewerSeat,ViewerSeat,props,[['click',click('[data-liveshare-viewer-seat]')]]);
  expect(actual).toEqual(expected);
  expect(expected[1].log).toEqual(readOnly?[]:['select']);
});

const catalog={default:{provider:'internal',model:'dsv41f'},groups:[{id:'internal',models:[{id:'dsv41f',name:'Internal DSV41F',
  reasoning:{efforts:[{id:'low',name:'Low'},{id:'high',name:'High'}],defaultEffort:'low'}}]}]};
const plain={default:{provider:'internal',model:'plain'},groups:[{id:'internal',models:[{id:'plain',name:'Plain model'}]}]};
for(const [label,next,read] of [
  ['model and effort',{provider:'internal',model:'dsv41f',reasoningEffort:'high'},()=>Promise.resolve(catalog)],
  ['provider default effort',{provider:'internal',model:'dsv41f'},()=>Promise.resolve(catalog)],
  ['raw effort id',{provider:'internal',model:'dsv41f',reasoningEffort:'future'},()=>Promise.resolve(catalog)],
  ['unknown route',{provider:'internal',model:'unknown-route'},()=>Promise.resolve(catalog)],
  ['no reasoning metadata',{provider:'internal',model:'plain'},()=>Promise.resolve(plain)],
  ['catalog fails',{provider:'internal',model:'dsv41f',reasoningEffort:'high'},()=>Promise.reject(new Error('x'))],
  ['no selection, no catalog',undefined,()=>Promise.resolve(undefined)],
  ['no selection, catalog default',undefined,()=>Promise.resolve(catalog)],
]) it(`ViewerModelSeat ${label}`,async()=>{
  let selection;
  const props=()=>(selection=next===undefined?undefined:store({lastUsed:null,next}),{t,locked:true,selection,catalog:read});
  const steps=[['catalog',settle()]];
  if(next!==undefined) steps.push(['reselect',async({dispatch})=>dispatch(()=>selection.set({lastUsed:null,next:{provider:'internal',model:'plain'}}))]);
  const [expected,actual]=await both(OViewerModelSeat,ViewerModelSeat,props,steps);
  expect(actual).toEqual(expected);
});

for(const page of [{mode:'write'},{mode:'view'},{mode:'view',unconfirmed:true}]) it(`ViewerPermissionSeat ${JSON.stringify(page)}`,async()=>{
  let capabilities;
  const props=()=>(capabilities=store(page),{t,locked:true,capabilities});
  const [expected,actual]=await both(OViewerPermissionSeat,ViewerPermissionSeat,props,[
    ['change',async({dispatch})=>dispatch(()=>capabilities.set({mode:page.mode==='write'?'view':'write'}))]]);
  expect(actual).toEqual(expected);
});

for(const [label,author,owner] of [['subject only',{subjectId:'feishu:ou_reader'}],['display name',{subjectId:'s',displayName:'Reader'}],
  ['owner display fallback',{subjectId:'own'},{subjectId:'own',displayName:'Owner Name'}],
  ['other owner',{subjectId:'x'},{subjectId:'own',displayName:'Owner Name'}]])
  it(`SharedSessionOrigin ${label}`,async()=>{
    oForget();forgetOwnerDisplay();
    const props=()=>({t,matched:author});
    const [expected,actual]=await both(OSharedSessionOrigin,SharedSessionOrigin,props,[
      ['owner',async({dispatch,framework})=>{if(owner) dispatch(()=>(framework==='react'?oRemember:rememberOwnerDisplay)(owner));}],
      ['forget',async({dispatch,framework})=>dispatch(()=>(framework==='react'?oForget:forgetOwnerDisplay)())]]);
    expect(actual).toEqual(expected);
  });

it('ViewerBrandMark renders the Harness mark at the requested size',async()=>{
  const [expected,actual]=await both(OViewerBrandMark,ViewerBrandMark,()=>({size:24}));
  expect(actual).toEqual(expected);
});

for(const [label,facts,later] of [
  ['owner and version',{owner:'Ada',dshVersion:'1.2.3+build.7',relay:'r-9'}],
  ['nothing reported',{}],
  ['subject without name',{ownerSubjectId:'feishu:ou_abc'}],
  ['facts arriving later',{},{owner:'Ada',dshVersion:'2.0.0'}],
]) it(`ViewerBrandName ${label}`,async()=>{
  vi.stubGlobal('__DSH_LIVESHARE_VIEWER__',{shareId:'s',sessionId:'x',basePath:'/relay'});
  oFacts.set(facts);viewerContextFacts.set(facts);
  const [expected,actual]=await both(OViewerBrandName,ViewerBrandName,()=>({t}),[
    ['later',async({dispatch,framework})=>{if(later) dispatch(()=>(framework==='react'?oFacts:viewerContextFacts).set(later));}]]);
  expect(actual).toEqual(expected);
});

const forkView=async()=>{
  const registered=[];
  const ctx={effect:fn=>fn(),slots:{inject:(_n,fn)=>fn(),register:(options,component)=>registered.push([options,component])}};
  oRow.apply(ctx);
  expect(registered.map(([o])=>o)).toEqual([{name:'sidebar.session.row.leading',id:'liveshare.fork',locale:'liveshare'}]);
  return registered[0][1];
};
for(const [label,projectionValues,sourceTitle] of [
  ['no lineage',undefined],['empty',{}],['null',{forkLineage:null}],['array',{forkLineage:[]}],['root',{forkLineage:{origin:'root'}}],
  ['writable fork',{forkLineage:{origin:'fork',workspaceReadOnly:false}}],
  ['fork without source',{forkLineage:{origin:'fork',workspaceReadOnly:true}}],
  ['fork with missing source',{forkLineage:{origin:'fork',workspaceReadOnly:true,sourceSessionId:'missing-source'}}],
  ['fork with source title',{forkLineage:{origin:'fork',workspaceReadOnly:true,sourceSessionId:'fx-source'}},'Upstream'],
]) it(`ViewerForkMarker ${label}`,async()=>{
  stubHoverApis(vi);
  const OMarker=await forkView();
  let sessions;
  const props=(framework,_log,React)=>(sessions=store({byId:{shared:{id:'shared',projectionValues},'fx-source':{id:'fx-source',title:sourceTitle}}}),
    {sessionId:'shared',t,useSessions:observe(sessions,framework,React)});
  const steps=projectionValues?.forkLineage?.workspaceReadOnly?[['hover',pointer('[data-liveshare-fork-marker]','pointerenter')]]:[];
  const [expected,actual]=await both(OMarker,ViewerForkMarker,props,steps);
  expect(actual).toEqual(expected);
  if(steps.length) expect(JSON.stringify(expected.at(-1))).toContain(sourceTitle?'Upstream':en['viewer.row.fork']);
});

// ---- Share dialog fields -------------------------------------------------------------------------------
import {ShareCapabilitiesPicker as OShareCapabilitiesPicker} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/ShareCapabilitiesPicker.tsx';
import {SharePermissionFields as OSharePermissionFields} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/SharePermissionFields.tsx';
import ShareCapabilitiesPicker from '../../../app/src/experimental/liveshare/ShareCapabilitiesPicker.svelte';
import SharePermissionFields from '../../../app/src/experimental/liveshare/SharePermissionFields.svelte';
import {controlled,report} from './liveshare-helpers.js';

const offeredPlugins=[
  {plugin:'mekGit',endpoints:['mekGit/commit','mekGit/push'],descriptions:{'mekGit/commit':'Commit the workspace'},package:'@x/dsh-mek-git',titles:{en:'Mek Git',zh:'Mek 仓库'}},
  {plugin:'notes',endpoints:['notes/read']},
  {plugin:'empty',endpoints:[]},
];
const pickerCases=[
  ['partial plugin with description',{access:'custom',selection:[{plugin:'mekGit',mode:'selected',endpoints:['mekGit/commit']}]},[
    ['toggle push','input[type=checkbox]:not(:checked)'],['toggle commit','input[type=checkbox]']]],
  ['last exposed plugin closes',{access:'custom',selection:[{plugin:'mekGit',mode:'all'}]},[['plugin none','#capabilities-plugin-0-none']]],
  ['global switch',{access:'none',selection:[]},[['custom','#capabilities-global-custom'],['all','#capabilities-global-all'],['none','#capabilities-global-none']]],
  ['disabled',{access:'custom',selection:[{plugin:'notes',mode:'all'}],disabled:true},[]],
  ['nothing offered with methods',{access:'none',selection:[],offered:[{plugin:'empty',endpoints:[]}]},[]],
];
for(const [label,initial,clicks] of pickerCases) it(`ShareCapabilitiesPicker ${label}`,async()=>{
  const h=controlled();
  const props=(_f,log)=>(h.reset(log),{offered:offeredPlugins,disabled:false,controlId:'capabilities',t,...initial,
    onAccessChange:h.set('access','access'),onChange:h.set('change','selection')});
  const steps=clicks.flatMap(([name,selector])=>[[name,click(selector)],[name+' applied',h.flush]]);
  const [expected,actual]=await both(OShareCapabilitiesPicker,ShareCapabilitiesPicker,props,steps);
  report(actual,expected);
  expect(actual).toEqual(expected);
});

for(const [label,initial,clicks] of [
  ['view mode, no plugins',{sessionMode:'view',offered:[]},[['write','#mode-write'],['fork','[role=switch]']]],
  ['write mode with plugins',{sessionMode:'write',offered:offeredPlugins},[['custom','#caps-global-custom'],['view','#mode-view']]],
  ['mode unsupported',{sessionMode:undefined,offered:[]},[]],
  ['mode stated, hint suppressed',{sessionMode:'view',modeUnsupported:true,offered:[]},[]],
  ['disabled',{sessionMode:'view',offered:offeredPlugins,disabled:true},[]],
]) it(`SharePermissionFields ${label}`,async()=>{
  const h=controlled();
  const props=(_f,log)=>(h.reset(log),{allowsFork:false,pluginAccess:'none',capabilities:[],disabled:false,
    sessionModeControlId:'mode',capabilityControlId:'caps',t,...initial,
    onSessionMode:h.set('mode','sessionMode'),onAllowsFork:h.set('fork','allowsFork'),
    onPluginAccess:h.set('access','pluginAccess'),onCapabilities:h.set('caps','capabilities')});
  const steps=clicks.flatMap(([name,selector])=>[[name,click(selector)],[name+' applied',h.flush]]);
  const [expected,actual]=await both(OSharePermissionFields,SharePermissionFields,props,steps);
  report(actual,expected);
  expect(actual).toEqual(expected);
});

// ---- Create form, edit panel, share dialog -------------------------------------------------------------
import {ShareCreateForm as OShareCreateForm} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/ShareCreateForm.tsx';
import {ShareEditPanel as OShareEditPanel} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/ShareEditPanel.tsx';
import {LiveshareShareDialog as OShareDialog} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/ShareDialog.tsx';
import {accepted,refused,ownerSharesDouble,OPEN_ACCESS,DOUBLE_RELAY} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/tests/owner-shares-double.client.ts';
import ShareCreateForm from '../../../app/src/experimental/liveshare/ShareCreateForm.svelte';
import ShareEditPanel from '../../../app/src/experimental/liveshare/ShareEditPanel.svelte';
import ShareDialog from '../../../app/src/experimental/liveshare/ShareDialog.svelte';
import {typeInto,keydown} from './experimental-ui-kit.js';
import {activeElement,inputValues,renderingUpdate} from './liveshare-helpers.js';

const formState=(log,over={})=>({busy:false,sessionMode:'view',allowsFork:false,pluginAccess:'none',capabilities:[],offered:[],
  modeOutcome:undefined,sessionModeControlId:'«r1»',capabilityControlId:'«r2»',
  setSessionMode:m=>log.push(['mode',m]),setAllowsFork:v=>log.push(['fork',v]),setPluginAccess:a=>log.push(['access',a]),
  setCapabilities:c=>log.push(['caps',c]),create:async()=>{},isCreating:()=>false,...over});
for(const [label,over,disabled] of [['idle',{}],['busy',{busy:true}],['disabled',{},true],
  ['write with plugins',{sessionMode:'write',allowsFork:true,offered:offeredPlugins,pluginAccess:'custom',capabilities:[{plugin:'notes',mode:'all'}]}]])
  it(`ShareCreateForm ${label}`,async()=>{
    const props=(_f,log)=>({form:formState(log,over),t,...(disabled?{disabled}:{})});
    const [expected,actual]=await both(OShareCreateForm,ShareCreateForm,props,[['write',click('[id$="-write"]')],['fork',click('[role=switch]')]]);
    report(actual,expected);
    expect(actual).toEqual(expected);
  });

const editState=(log,over={})=>({access:undefined,offered:[],pluginAccess:'none',capabilities:[],shareMode:'view',shareFork:false,
  editableShare:'share-1',expiresAt:undefined,dirty:false,discardWarned:false,saveBusy:false,saveNotice:'',saveError:'',
  capabilityControlId:'«r1»',shareModeControlId:'«r2»',pickPluginAccess:a=>log.push(['access',a]),pickCapabilities:c=>log.push(['caps',c]),
  pickMode:m=>log.push(['mode',m]),pickFork:f=>log.push(['fork',f]),clearExpiry:()=>log.push(['clearExpiry']),
  savePermissions:async()=>{},warnDiscard:()=>{},adoptCreated:async()=>{},...over});
for(const [label,over,visible=true] of [
  ['hidden',{},false],
  ['open access, no expiry',{access:{mode:'open',selectedCount:0,deploymentCount:0}}],
  ['selected access with deployment subjects and expiry',{access:{mode:'selected',selectedCount:3,deploymentCount:2},expiresAt:'2027-01-05T10:00:00Z'}],
  ['saved notice',{saveNotice:'Saved'}],['save error, busy',{saveError:'Failed',saveBusy:true,expiresAt:'2027-01-05T10:00:00Z'}],
  ['mode unknown',{shareMode:undefined}],
]) it(`ShareEditPanel ${label}`,async()=>{
  const props=(_f,log)=>({visible,edit:editState(log,over),t});
  const steps=visible?[['fork',click('[role=switch]')]]:[];
  if(over.expiresAt&&!over.saveBusy) steps.push(['clear expiry',async({queryAll,dispatch})=>dispatch(()=>queryAll('button').find(b=>b.textContent===en['dialog.expiry.clear']).click())]);
  const [expected,actual]=await both(OShareEditPanel,ShareEditPanel,props,steps);
  report(actual,expected);
  expect(actual).toEqual(expected);
});

/** One share-dialog bench: a fresh owner-shares double per framework, its calls in the step log. */
function dialogProps(overrides={},extra={}) {
  return (_f,log)=>{
    const host=ownerSharesDouble(typeof overrides==='function'?overrides():overrides);
    const shares=Object.fromEntries(Object.entries(host.shares).map(([name,call])=>[name,async(...args)=>{
      log.push(args.length?[name,args[0]]:[name]);return call(...args);}]));
    return {sessionId:'session',sessionTitle:'Session title',defaultRelay:DOUBLE_RELAY,shares,onClose:()=>log.push(['close']),
      onManage:()=>log.push(['manage']),t,...extra};
  };
}
const byText=(text)=>async({queryAll,dispatch})=>dispatch(()=>queryAll('button').find(b=>b.textContent===text).click());
const verified={state:'verified',relay:DOUBLE_RELAY,displayName:'Ada Owner',subjectId:'feishu:ou_ada'};
const listed=(over={})=>({link:`${DOUBLE_RELAY}/?shareId=s1`,shareId:'s1',sessionId:'session',sessionIds:['session'],sessionMode:'view',
  allowsFork:false,access:OPEN_ACCESS,viewerPluginAccess:'none',viewerPlugins:[],...over});
const dialogCases=[
  ['verified owner creates a share',{identity:async()=>accepted(verified)},{},[['create',byText(en['dialog.create'])]]],
  ['create refused: owner state held',{identity:async()=>accepted(verified),create:async()=>refused('liveshareShares/owner-state-held',{})},{},
    [['create',byText(en['dialog.create'])]]],
  ['create grants less than asked',{identity:async()=>accepted(verified),
    create:async()=>accepted({link:`${DOUBLE_RELAY}/?shareId=c`,shareId:'c',sessionId:'session',sessionIds:['session'],sessionMode:'view',access:OPEN_ACCESS})},{},
    [['write',click('[id$="-write"]')],['create',byText(en['dialog.create'])]]],
  ['unverified owner',{identity:async()=>accepted({state:'unverified',relay:DOUBLE_RELAY})},{},[]],
  ['identity unreadable',{identity:async()=>refused('gateway/internal',{})},{},[['retry',byText(en['dialog.identity.retry'])]]],
  ['no address set',{relay:async()=>accepted({})},{defaultRelay:''},[
    ['type',typeInto('input[aria-label="'+en['dialog.relay']+'"]','not a url')],
    ['enter',keydown('input[aria-label="'+en['dialog.relay']+'"]','Enter')],
    ['retype',typeInto('input[aria-label="'+en['dialog.relay']+'"]','https://new.example.test')],
    ['enter again',keydown('input[aria-label="'+en['dialog.relay']+'"]','Enter')]]],
  ['relay unreachable',{identity:async()=>accepted(verified),testRelay:async()=>accepted({ok:false,httpReachable:false,blocking:true,error:'DNS failed'})},{},[]],
  ['permission blocked',{identity:async()=>accepted(verified),testPublish:async()=>accepted({ok:false,blocking:true,error:'Relay refuses this owner'})},{},[]],
  ['permission warns',{identity:async()=>accepted(verified),testPublish:async()=>accepted({ok:false,blocking:false})},{},[]],
  ['existing share: edit and save',{identity:async()=>accepted(verified),list:async()=>accepted({shares:[listed({expiresAt:'2027-02-01T00:00:00Z'})]})},{},[
    ['fork',click('[role=switch]')],['done (warns discard)',byText(en['dialog.done'])],['save',byText(en['dialog.permissions.save'])]]],
  ['existing share: save refused',{identity:async()=>accepted(verified),list:async()=>accepted({shares:[listed()]}),
    updatePermissions:async()=>refused('gateway/internal',{})},{},[['fork',click('[role=switch]')],['save',byText(en['dialog.permissions.save'])]]],
  ['existing share with offered plugins',{identity:async()=>accepted(verified),list:async()=>accepted({shares:[listed({viewerPluginAccess:'custom',viewerPlugins:[{plugin:'notes',mode:'all'}]})]}),
    capabilities:async()=>accepted({capabilities:[{plugin:'notes',endpoints:['notes/read']}]})},{},[['global all',click('[id$="-global-all"]')]]],
  ['manage and close',{identity:async()=>accepted(verified)},{},[['manage',byText(en['dialog.manage'])],['close',click('button[aria-label="'+en['dialog.cancel']+'"]')]]],
  ['no manage entry',{identity:async()=>accepted(verified)},{onManage:undefined},[]],
];
const reached={'verified owner creates a share':['create','testPublish'],'existing share: edit and save':['updatePermissions'],
  'no address set':['setRelay','testRelay'],'manage and close':['manage','close'],'existing share with offered plugins':['capabilities']};
for(const [label,overrides,extra,steps] of dialogCases) it(`ShareDialog ${label}`,async()=>{
  stubHoverApis(vi);
  const all=steps.flatMap(([name,step])=>[[name,step],[name+' settled',async(c)=>{await settle(8)(c);await inputValues(c);}]]);
  const [expected,actual]=await both(OShareDialog,ShareDialog,dialogProps(overrides,extra),
    [['loaded',async(c)=>{await settle(8)(c);await inputValues(c);}],...all]);
  // Records taken right after an action reflect each framework's own flush depth (React's async act drains the
  // Remote chain, Svelte's flushSync does not), so the comparison reads the states after both have settled.
  const clean=records=>((records.filter(r=>r.step==='loaded'||r.step.endsWith(' settled'))));
  report(clean(actual),clean(expected));
  expect(clean(actual)).toEqual(clean(expected));
  if(process.env.LIVESHARE_LOG) console.log(label,JSON.stringify(expected.at(-1).log));
  for(const call of reached[label]??[]) expect(expected.at(-1).log.map(entry=>entry[0])).toContain(call);
});

// ---- Share management and the header action -------------------------------------------------------------
import {LiveshareManageSharesDialog as OManageSharesDialog} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/ManageSharesDialog.tsx';
import {LiveshareShareAction as OShareAction} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/ShareAction.tsx';
import * as oNavigation from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/share-navigation.ts';
import * as navigation from '../../../app/src/ported/packages/experimental/liveshare/src/client/share-navigation.ts';
import ManageSharesDialog from '../../../app/src/experimental/liveshare/ManageSharesDialog.svelte';
import ShareAction from '../../../app/src/experimental/liveshare/ShareAction.svelte';

const ROWS=[
  {shareId:'one',sessionIds:['session-one'],sessionTitle:'First session',link:'https://relay.test/?shareId=one',createdAt:'2026-09-05T00:00:00Z',online:true},
  {shareId:'two',sessionIds:['session-two'],sessionTitle:'Second session',link:'https://relay.test/?shareId=two',createdAt:'2026-09-05T00:00:00Z',online:false},
];
/** Scripted answers, consumed in order; the last one repeats. */
const sequence=(...answers)=>{let i=0;return async()=>{const next=answers[Math.min(i++,answers.length-1)];return next();};};
const throws=message=>async()=>{throw new Error(message);};
/**
 * A stop answer held until the 'answer' step, so the busy render (which disables the focused checkbox) is
 * committed and recorded in both frameworks before the answer lands. An immediate answer leaves it to React's
 * time slicing whether the busy render commits at all, and the focus outcome then varies from run to run.
 */
let releaseStop=()=>{};
const held=answer=>{let release;const gate=new Promise(resolve=>{release=resolve;});releaseStop=release;
  return async()=>{await gate;return answer();};};
const answerStop=['answer',async()=>{releaseStop();}];
const manageCases=[
  ['lists titles and opens a share',()=>({list:async()=>accepted({shares:ROWS})}),[['open first',byText(en['manage.open'])]]],
  ['reconnect refused then succeeds',()=>({list:sequence(async()=>accepted({shares:[ROWS[0],{...ROWS[1],reconnectStopped:true},{...ROWS[1],shareId:'expired',expiresAt:'2001-01-01T00:00:00Z'}]}),
      async()=>accepted({shares:[ROWS[0],ROWS[1]]}),async()=>accepted({shares:[ROWS[0],{...ROWS[1],online:true}]})),
    reconnect:sequence(async()=>refused('gateway/internal',{}),async()=>accepted(undefined))}),
    [['reconnect',byText(en['manage.reconnect'])],['reconnect again',byText(en['manage.reconnect'])]]],
  ['reconnect: owner state held',()=>({list:async()=>accepted({shares:ROWS}),reconnect:async()=>refused('liveshareShares/owner-state-held',{})}),[['reconnect',byText(en['manage.reconnect'])]]],
  ['reconnect: channel lost',()=>({list:async()=>accepted({shares:ROWS}),reconnect:throws('channel lost')}),[['reconnect',byText(en['manage.reconnect'])]]],
  ['reconnect: share not found, list unavailable',()=>({list:sequence(async()=>accepted({shares:ROWS}),async()=>refused('gateway/internal',{})),
    reconnect:async()=>refused('liveshareShares/share-not-found',{shareId:'two'})}),[['reconnect',byText(en['manage.reconnect'])]]],
  ['reconnect: share expired',()=>({list:async()=>accepted({shares:ROWS}),reconnect:async()=>refused('liveshareShares/share-expired',{shareId:'two'})}),[['reconnect',byText(en['manage.reconnect'])]]],
  ['refresh lost then row removed',()=>({list:sequence(async()=>accepted({shares:ROWS}),throws('lost'),async()=>accepted({shares:[]}))}),
    [['reconnect',byText(en['manage.reconnect'])],['reconnect again',byText(en['manage.reconnect'])]]],
  ['only sessionId reported',()=>({list:async()=>accepted({shares:[{...ROWS[0],sessionIds:undefined,sessionId:'legacy'}]})}),[['open',byText(en['manage.open'])]]],
  ['no session field',()=>({list:async()=>accepted({shares:[{...ROWS[0],sessionIds:[],sessionId:undefined}]})}),[]],
  ['stop after acknowledging',()=>({list:async()=>accepted({shares:ROWS})}),[
    ['cancel share',byText(en['manage.cancelShare'])],['acknowledge',click('[role=dialog] input[type=checkbox]')],['stop',byText(en['dialog.stop'])]]],
  ['stop refused',()=>({list:async()=>accepted({shares:ROWS}),stop:held(()=>refused('gateway/internal',{}))}),[
    ['cancel share',byText(en['manage.cancelShare'])],['acknowledge',click('[role=dialog] input[type=checkbox]')],['stop',byText(en['dialog.stop'])],answerStop]],
  ['stop held by another process',()=>({list:async()=>accepted({shares:ROWS}),stop:held(()=>refused('liveshareShares/owner-state-held',{}))}),[
    ['cancel share',byText(en['manage.cancelShare'])],['acknowledge',click('[role=dialog] input[type=checkbox]')],['stop',byText(en['dialog.stop'])],answerStop]],
  ['stop rejects',()=>({list:async()=>accepted({shares:ROWS}),stop:held(()=>{throw new Error('x');})}),[
    ['cancel share',byText(en['manage.cancelShare'])],['acknowledge',click('[role=dialog] input[type=checkbox]')],['stop',byText(en['dialog.stop'])],answerStop]],
  ['stop cancelled',()=>({list:async()=>accepted({shares:ROWS})}),[['cancel share',byText(en['manage.cancelShare'])],['cancel',byText(en['dialog.cancel'])]]],
  ['empty list',()=>({list:async()=>accepted({shares:[]})}),[]],
  ['refused list',()=>({list:async()=>refused('gateway/internal',{})}),[]],
  ['done closes',()=>({list:async()=>accepted({shares:[]})}),[['done',byText(en['manage.done'])]]],
];
/** The step at which the stop confirmation is stacked over the manager: focus must be on its checkbox. */
const STACKED_STEPS={'stop after acknowledging':'cancel share settled','stop refused':'cancel share settled',
  'stop held by another process':'cancel share settled','stop rejects':'cancel share settled','stop cancelled':'cancel share settled'};
for(const [label,overrides,steps] of manageCases) it(`ManageSharesDialog ${label}`,async()=>{
  const base=dialogProps(overrides);
  const props=(f,log)=>{const {shares,onClose}=base(f,log);
    return {shares,onClose,t,...(label==='no session field'||label==='empty list'?{}:{onOpenShare:(id,title)=>log.push(['open',id,title])})};};
  const all=steps.flatMap(([name,step])=>[[name,step],[name+' settled',async(c)=>{await settle(6)(c);await renderingUpdate(c);await settle(2)(c);await activeElement(c);}]]);
  const [expected,actual]=await both(OManageSharesDialog,ManageSharesDialog,props,[['loaded',settle(6)],...all]);
  // Compared exactly, with no normalization: every data-dsh-automatic-focus marker (the manager's close button
  // included) and the focus log (document.activeElement after every settled step, after one jsdom rendering
  // update). The earlier allowance for a marker left on the manager's close button under the stacked stop
  // confirmation is gone: that gap was jsdom's timer-driven focus fixup, which the rendering-update wait settles.
  const settledOnly=records=>records.filter(r=>r.step==='loaded'||r.step.endsWith(' settled'));
  report(settledOnly(actual),settledOnly(expected));
  expect(settledOnly(actual)).toEqual(settledOnly(expected));
  if(STACKED_STEPS[label]) for(const record of [expected,actual].map(records=>records.find(r=>r.step===STACKED_STEPS[label])))
    expect(record.log.filter(entry=>entry[0]==='active').at(-1)).toEqual(['active',['input','']]);
});

const actionCases=[
  ['opens the share dialog and reads the relay',{},[['open',click('button[aria-label="'+en['header.action']+'"]')]]],
  ['manage, then open this same Session',{list:async()=>accepted({shares:[{...ROWS[0],sessionIds:['session']}]})},[
    ['open',click('button[aria-label="'+en['header.action']+'"]')],['manage',byText(en['dialog.manage'])],['open row',byText(en['manage.open'])]]],
  ['manage, then open another Session',{list:async()=>accepted({shares:ROWS})},[
    ['open',click('button[aria-label="'+en['header.action']+'"]')],['manage',byText(en['dialog.manage'])],['open row',byText(en['manage.open'])]]],
  ['no relay saved',{relay:async()=>accepted({})},[['open',click('button[aria-label="'+en['header.action']+'"]')]]],
  ['relay read fails',{relay:throws('x')},[['open',click('button[aria-label="'+en['header.action']+'"]')]]],
  ['relay read refused',{relay:async()=>refused('gateway/internal',{})},[['open',click('button[aria-label="'+en['header.action']+'"]')]]],
  ['closes without publishing',{},[['open',click('button[aria-label="'+en['header.action']+'"]')],['cancel',byText(en['dialog.cancel'])]]],
  ['manage closes back to the header',{},[['open',click('button[aria-label="'+en['header.action']+'"]')],['manage',byText(en['dialog.manage'])],['done',byText(en['manage.done'])]]],
];
for(const [label,overrides,steps] of actionCases) for(const titled of [true,false]) it(`ShareAction ${label}${titled?'':' (untitled Session)'}`,async()=>{
  stubHoverApis(vi);
  const base=dialogProps({identity:async()=>accepted(verified),...overrides});
  const props=(framework,log,React)=>{
    (framework==='react'?oNavigation:navigation).setManagedShareOpener(id=>log.push(['navigate',id]));
    const sessions=store({byId:{session:titled?{displayTitle:'Listed title'}:{}}});
    return {sessionId:'session',useSessions:observe(sessions,framework,React),shares:base(framework,log).shares,t};
  };
  const all=steps.flatMap(([name,step])=>[[name,step],[name+' settled',async(c)=>{await settle(8)(c);await inputValues(c);}]]);
  const [expected,actual]=await both(OShareAction,ShareAction,props,[['loaded',settle(4)],...all]);
  oNavigation.setManagedShareOpener(undefined);navigation.setManagedShareOpener(undefined);
  const clean=records=>((records.filter(r=>r.step==='loaded'||r.step.endsWith(' settled'))));
  report(clean(actual),clean(expected));
  expect(clean(actual)).toEqual(clean(expected));
});

it('ShareAction opens the share dialog when the manager left a request for this Session',async()=>{
  stubHoverApis(vi);
  const base=dialogProps({identity:async()=>accepted(verified)});
  const props=(framework,log,React)=>{
    (framework==='react'?oNavigation:navigation).rememberManagedShare('session');
    return {sessionId:'session',useSessions:observe(store({byId:{}}),framework,React),shares:base(framework,log).shares,t};
  };
  const [expected,actual]=await both(OShareAction,ShareAction,props,[['loaded settled',settle(8)]]);
  // React issues the header's relay read after the dialog's own reads (child effects first, after the re-render
  // the managed request causes); Svelte issues it in the same flush as the request, before the dialog mounts.
  // The DOM is compared exactly and the Remote calls as a set.
  const clean=records=>((records.filter(r=>r.step.endsWith(' settled'))))
    .map(r=>({...r,log:r.log.map(e=>JSON.stringify(e)).sort()}));
  expect(JSON.stringify(expected.at(-1))).toContain(en['dialog.title']);
  expect(clean(actual)).toEqual(clean(expected));
});

// ---- Plugin registration -----------------------------------------------------------------------------------
// The original face (index.ts) imports its generated Remote from the package's unbuilt `lib/`, which this
// config cannot resolve, so the face's own lines are stated from index.ts (and its client-apply spec), and every
// viewer plugin it mounts is the ORIGINAL module run through the same recording context.
import {recordingContext} from './liveshare-helpers.js';
import * as oViewerSession from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-session-plugin.ts';
import * as oViewerBrand from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-brand.tsx';
import * as oViewerModel from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-model.tsx';
import * as oViewerPermission from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-permission.tsx';
import * as portedFace from '../../../app/src/experimental/liveshare/register.js';

const faceServices=()=>({uiWorkspace:{openSession:()=>{}},liveshareShares:{identity:async()=>({ok:false})},
  connection:{state:{getSnapshot:()=>'connected',subscribe:()=>()=>{}}}});
/**
 * Original component -> port component, per seat. Each slots.register record keeps its component, translated
 * through this map on the original side, so registering a seat with the wrong component (or swapping two seats)
 * fails the comparison.
 */
const portOf=async()=>new Map([
  [OSharedSessionOrigin,SharedSessionOrigin],[OShareAction,ShareAction],[OViewerBrandMark,ViewerBrandMark],
  [OViewerBrandName,ViewerBrandName],[OViewerModelSeat,ViewerModelSeat],[OViewerPermissionSeat,ViewerPermissionSeat],
  [await forkView(),ViewerForkMarker],
]);
const registrations=(log,map=new Map())=>log.map(entry=>entry[1]==='slots.register'?[...entry.slice(0,3),map.get(entry[3])??entry[3]]:entry);
/** index.ts lines shared by both pages: dictionaries, then the chain seat with its share-viewer selector. */
const faceHead=[
  ['root','effect','liveshare: browser dictionaries'],['root','locale.register','liveshare',['de','en','es','fr','ja','pt','ru','zh']],
  ['root','slots.inject','conversation.chat.user.before'],
  ['root','slots.register',{name:'conversation.chat.user.before',locale:'liveshare',select:'fn(1)'},OSharedSessionOrigin],
  ['root','select',{subjectId:'sub'},null],
];

it('register.js registers like the original face on the owner page',async()=>{
  const {ctx,log}=recordingContext({services:faceServices()});
  const dispose=await portedFace.apply(ctx);
  await dispose();
  expect(portedFace.inject).toEqual(['slots','locale','remote']);
  expect(portedFace.name).toBe('@deepseek-ai/dsh-experimental-liveshare');
  const map=await portOf();
  expect(registrations(log)).toEqual(registrations([...faceHead,
    ['root','get','uiWorkspace'],
    ['root','plugin','anonymous',[]],
    ['root/anonymous','remote.$mount','@deepseek-ai/dsh-experimental-liveshare'],
    ['root/anonymous','inject',['remote.liveshareShares']],
    ['root','effect','liveshare.ownerDisplay'],
    ['root/anonymous','slots.inject','conversation.session.header.utilities'],
    ['root/anonymous','slots.register',{name:'conversation.session.header.utilities',id:'liveshare-share',order:-7,locale:'liveshare',inject:'fn(0)'},OShareAction],
    ['root','plugin.dispose','anonymous'],
  ],map));
});

it('register.js mounts the original viewer plugins on a viewer page',async()=>{
  const map=await portOf();
  const run=async(mount,translate)=>{
    vi.stubGlobal('__DSH_LIVESHARE_VIEWER__',{shareId:'share',sessionId:'',basePath:'/relay'});
    vi.stubGlobal('fetch',async()=>({ok:false,status:404,json:async()=>({})}));
    const {ctx,log}=recordingContext({services:faceServices()});
    await mount(ctx);
    document.body.replaceChildren();
    vi.unstubAllGlobals();
    return registrations(log,translate);
  };
  const expected=await run(async(ctx)=>{
    for(const entry of faceHead) if(entry[1]==='effect') ctx.effect(()=>ctx.locale.register('liveshare',{zh:0,en:0,ja:0,es:0,fr:0,de:0,ru:0,pt:0}),entry[2]);
    ctx.slots.inject('conversation.chat.user.before',()=>ctx.slots.register({name:'conversation.chat.user.before',locale:'liveshare',
      select:owner=>(owner.source?.principal?.actor?{subjectId:owner.source.principal.actor.subjectId}:null)},OSharedSessionOrigin));
    for(const plugin of [oViewerSession,oViewerBrand,oViewerModel,oViewerPermission,oRow]) ctx.plugin(plugin);
  },map);
  // Every seat on the viewer page carries a component, and each maps to its own port.
  expect(expected.filter(e=>e[1]==='slots.register').map(e=>e[3])).toEqual([SharedSessionOrigin,ViewerBrandMark,ViewerBrandName,
    ViewerModelSeat,ViewerPermissionSeat,ViewerForkMarker]);
  const actual=await run(async(ctx)=>{await (await portedFace.apply(ctx))();});
  report(actual,expected);
  expect(actual).toEqual(expected);
});

// ---- Viewer page plugin and the share read -----------------------------------------------------------------
import {viewerCapabilities as oCapabilities} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-capabilities.ts';
import {viewerStatusFacts as oStatusFacts} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-status.ts';
import {readViewerContext as oReadContext,resetViewerContext as oResetContext} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/viewer-context.ts';
import {ownerDisplay} from '../../../app/src/experimental/liveshare/owner-display.js';
import {useOwnerDisplay as oUseOwnerDisplay} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/liveshare/src/client/owner-display.ts';
import * as viewerSessionPlugin from '../../../app/src/experimental/liveshare/viewer-session-plugin.js';
import {viewerCapabilities} from '../../../app/src/ported/packages/experimental/liveshare/src/client/viewer-capabilities.ts';
import {viewerStatusFacts} from '../../../app/src/ported/packages/experimental/liveshare/src/client/viewer-status.ts';
import {readViewerContext,resetViewerContext} from '../../../app/src/experimental/liveshare/viewer-context.js';

/** Run one viewer-session plugin against scripted sessions and access; record opens and composer blocks. */
async function viewerPage(plugin,capabilityStore,{rows,prompt,grants}){
  vi.stubGlobal('__DSH_LIVESHARE_VIEWER__',{shareId:'share',sessionId:'shared',basePath:'/relay'});
  vi.stubGlobal('fetch',async(url)=>String(url).includes('/__liveshare/context')
    ?{ok:true,status:200,json:async()=>({capabilities:{sessionMode:grants.mode,online:true,...(grants.reason?{sessionModeReason:grants.reason}:{})},ownerDisplayName:'Ada'})}
    :{ok:true,status:200,json:async()=>({release_id:'r-1'})});
  const record=[];
  const list=store({byId:rows});
  const sources=new Map();
  const services={
    sessions:{list,scope:id=>({get:name=>name==='conversation'?{blocks:{set:(sid,block)=>record.push(['block',sid,block?.reason??null])}}:undefined})},
    connection:{state:{getSnapshot:()=>'connected',subscribe:()=>()=>{}}},
  };
  const {ctx,log}=recordingContext({services});
  ctx.uiWorkspace={openSession:id=>record.push(['open',id])};
  ctx.remoteAccess={source:(_k,id)=>{if(!sources.has(id)) sources.set(id,store(prompt(id)));return sources.get(id);}};
  ctx.locale.bind=()=>(key)=>key;
  const disposers=[];
  const effect=ctx.effect;
  ctx.effect=(fn,label)=>{log.push(['root','effect',label]);const d=fn();disposers.push(d);return async()=>{};};
  plugin.apply(ctx);
  await new Promise(r=>setTimeout(r,5));
  record.push(['capabilities',capabilityStore.getSnapshot()]);
  // A capability change re-publishes every addressed composer.
  capabilityStore.set({mode:'view',reason:'share-stopped'});
  list.set(current=>({byId:{...current.byId,late:{id:'late',projectionValues:{forkLineage:{origin:'fork',authoredByViewer:true}}}}}));
  for(const d of disposers.reverse()) if(typeof d==='function') await d();
  document.body.replaceChildren();
  vi.unstubAllGlobals();
  ctx.effect=effect;
  return {log:log.map(e=>e[2]),record};
}
for(const [label,rows,prompt,grants] of [
  ['read-only share, unlisted source',{},()=>false,{mode:'view'}],
  ['write share, listed source and own fork',{shared:{id:'shared'},fork:{id:'fork',projectionValues:{forkLineage:{origin:'fork',authoredByViewer:true}}},
    other:{id:'other',retainedBy:{mainView:1}}},id=>id==='fork',{mode:'write'}],
  ['fork switch withdrawn',{shared:{id:'shared'},fork:{id:'fork',projectionValues:{forkLineage:{origin:'fork',authoredByViewer:true}}}},()=>false,{mode:'view',reason:'fork-not-permitted'}],
]) it(`viewer-session-plugin.js keeps composers like the original (${label})`,async()=>{
  oCapabilities.set({mode:'view'});viewerCapabilities.set({mode:'view'});
  const expected=await viewerPage(oViewerSession,oCapabilities,{rows,prompt,grants});
  const actual=await viewerPage(viewerSessionPlugin,viewerCapabilities,{rows,prompt,grants});
  report(actual,expected);
  expect(actual).toEqual(expected);
  expect(expected.record.some(e=>e[0]==='block')).toBe(true);
});

for(const [label,answer,health] of [
  ['readable share with viewer identity',{ok:true,status:200,body:{capabilities:{sessionMode:'write',online:false,sessionModeReason:'x'},ownerDisplayName:'Ada',
    ownerSubjectId:'feishu:ou_a',dshVersion:'1.2.3',viewer:{subjectId:'v',displayName:'Viewer'}}},{ok:true,status:200,body:{git_sha:'abc'}}],
  ['refused 404',{ok:false,status:404},{ok:false,status:500}],
  ['refused 401',{ok:false,status:401},{ok:true,status:200,body:[]}],
  ['unreadable',null,null],
]) it(`viewer-context.js reads the share like the original (${label})`,async()=>{
  const fetcher=async(url)=>{const reply=String(url).includes('/health')?health:answer;
    if(reply===null) throw new Error('offline');return {ok:reply.ok,status:reply.status,json:async()=>reply.body};};
  vi.stubGlobal('fetch',fetcher);
  const side=async(read,reset,facts,caps,status,display)=>{reset();caps.set({mode:'view'});status.set({});await read('/relay','share 1');
    return {facts:facts.getSnapshot(),caps:caps.getSnapshot(),status:status.getSnapshot(),display:display()};};
  let oDisplay;
  const env=await (await import('./experimental-ui-kit.js')).loadReact();globalThis.__lsReact=env;const {createRoot}=env;
  const expected=await side(oReadContext,oResetContext,oFacts,oCapabilities,oStatusFacts,()=>{
    // owner-display.ts exposes only a hook; read it through a throwaway React root.
    const {React,act}=globalThis.__lsReact;const target=document.createElement('div');const root=createRoot(target);
    act(()=>root.render(React.createElement(()=>{oDisplay=oUseOwnerDisplay();return null;})));act(()=>root.unmount());return oDisplay;});
  const actual=await side(readViewerContext,resetViewerContext,viewerContextFacts,viewerCapabilities,viewerStatusFacts,()=>ownerDisplay.getSnapshot());
  vi.unstubAllGlobals();
  expect(actual).toEqual(expected);
});

// ---- Late probe answers (known original behaviour) --------------------------------------------------------
// The original hook (share-relay-address.ts) commits every probe answer, so an answer from an earlier probe that
// lands after a newer one overwrites the newer result. The port keeps that; both frameworks must show it.
const statusLine=record=>JSON.stringify(record).match(/"role":"status"\},"children":\[("[^"]*")\]/)?.[1];
// testRelay: an unverified owner (no re-sign-in prompt), the first probe is held while the address changes.
// testPublish: a verified owner re-saves the same address, which restarts the permission probe; the first is held.
const lateCases={
  testRelay:{identity:{state:'unverified',relay:DOUBLE_RELAY},address:'https://new.example.test',
    stale:{ok:false,httpReachable:false,blocking:true,error:'OLD PROBE ANSWER'},fresh:{ok:true,httpReachable:true,blocking:false}},
  testPublish:{identity:verified,address:DOUBLE_RELAY,
    stale:{ok:false,blocking:true,error:'OLD PROBE ANSWER'},fresh:{ok:true,blocking:false},freshLine:en['dialog.permissionOk']},
};
for(const [probe,c] of Object.entries(lateCases)) it(`ShareDialog commits a late ${probe} answer over a newer one, as the original`,async()=>{
  stubHoverApis(vi);
  let release=()=>{};
  // Fresh per framework: the first probe is held until the 'old answer lands' step.
  const overrides=()=>{let calls=0;const held=new Promise(resolve=>{release=resolve;});
    return {identity:async()=>accepted(c.identity),[probe]:async()=>(++calls===1?held:accepted(c.fresh))};};
  const field='input[aria-label="'+en['dialog.relay']+'"]';
  const [expected,actual]=await both(OShareDialog,ShareDialog,dialogProps(overrides),[
    ['loaded',settle(8)],
    ['retype',typeInto(field,c.address)],['save',keydown(field,'Enter')],['saved',settle(8)],
    ['old answer lands',async(ctx)=>{release(accepted(c.stale));await settle(8)(ctx);}],
  ]);
  const pick=records=>records.filter(r=>r.step==='loaded'||r.step==='saved'||r.step==='old answer lands');
  report(pick(actual),pick(expected));
  expect(pick(actual)).toEqual(pick(expected));
  for(const records of [expected,actual]){
    const [saved,landed]=pick(records).slice(-2);
    expect(records.at(-1).log.filter(entry=>entry[0]===probe)).toHaveLength(2);
    if(c.freshLine) expect(statusLine(saved)).toBe(JSON.stringify(c.freshLine));
    expect(statusLine(saved)).not.toContain('OLD PROBE ANSWER');
    expect(statusLine(landed)).toBe(JSON.stringify('OLD PROBE ANSWER'));
  }
});
