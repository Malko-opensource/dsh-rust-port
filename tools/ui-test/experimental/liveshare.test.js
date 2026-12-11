// Parity: original liveshare client components (React) vs the Svelte port in app/src/experimental/liveshare.
// Replays the original package's viewer-seat, user-origin, viewer-brand and viewer-session-row client specs.
import {afterEach,expect,it,vi} from 'vitest';
import {both,click,fixed,observe,run,store} from './experimental-ui-kit.js';
import {en,noBlankText,pointer,settle,stubHoverApis,t} from './liveshare-helpers.js';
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
  expect(noBlankText(actual)).toEqual(noBlankText(expected));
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
import {inputValues,noValueAttribute} from './liveshare-helpers.js';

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
  const clean=records=>noValueAttribute(noBlankText(records.filter(r=>r.step==='loaded'||r.step.endsWith(' settled'))));
  report(clean(actual),clean(expected));
  expect(clean(actual)).toEqual(clean(expected));
  if(process.env.LIVESHARE_LOG) console.log(label,JSON.stringify(expected.at(-1).log));
  for(const call of reached[label]??[]) expect(expected.at(-1).log.map(entry=>entry[0])).toContain(call);
});
