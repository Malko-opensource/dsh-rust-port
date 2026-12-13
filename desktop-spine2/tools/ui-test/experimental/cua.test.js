// Parity: original cua client views (React) vs the Svelte port in app/src/experimental/cua. Replays the original
// package's panel.client.spec.tsx and application-approval.client.spec.tsx interactions as DOM snapshots, and
// compares mount.ts with register.js over a recording plugin context.
import {afterEach,expect,it,vi} from 'vitest';
import {both,click,observe,run,store,translator} from './experimental-ui-kit.js';
import {childSlots} from './parity.js';
import {initial,observed,recordPlugin,value} from './cua-helpers.js';
import * as O from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/cua/src/client/PermissionPanel.tsx';
import {ApplicationApproval as OApplicationApproval,selectApplicationApproval} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/cua/src/client/ApplicationApproval.tsx';
import {mountCuaPermissions as oMount,inject as oInject} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/cua/src/client/mount.ts';
import {PendingQuestion,createWaterfallRequest} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-user-questions/src/client/contract/slots.ts';
import {en,zh} from '../../../app/src/ported/packages/experimental/cua/src/client/locales.ts';
import PermissionPanel from '../../../app/src/experimental/cua/PermissionPanel.svelte';
import PermissionSetup from '../../../app/src/experimental/cua/PermissionSetup.svelte';
import PermissionToast from '../../../app/src/experimental/cua/PermissionToast.svelte';
import ApplicationApproval from '../../../app/src/experimental/cua/ApplicationApproval.svelte';
import {mountCuaPermissions,inject} from '../../../app/src/experimental/cua/register.js';

afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();});

/** Fresh store per framework; `publish` steps patch it like the original fixture's publish(). */
function panel(dictionary=en,setup) {
  let state;
  const props=(framework,log,React)=>{
    state=store(initial());setup?.(state);
    // Event arguments (React SyntheticEvent vs DOM Event) are left out: callers only pass data arguments on purpose.
    const fn=name=>(...args)=>log.push([name,...args.filter(a=>!(a instanceof Event)&&a?.nativeEvent===undefined)]);
    return {useCuaPermissions:observe(state,framework,React),t:translator(dictionary),refresh:fn('refresh'),request:fn('request'),
      openSettings:fn('openSettings'),revoke:fn('revoke'),retryApproval:fn('retryApproval'),dismissToast:fn('dismissToast'),
      onDismiss:fn('onDismiss'),onOpenDetails:fn('onOpenDetails')};
  };
  const publish=(label,patch)=>[label,async({dispatch})=>dispatch(()=>state.set(s=>({...s,...(typeof patch==='function'?patch(s):patch)})))];
  const pre=patch=>s=>s.set(v=>({...v,...patch}));
  return {props,publish,pre};
}
const byText=(text,selector='button')=>async({queryAll,dispatch})=>{
  const node=queryAll(selector).find(n=>n.textContent===text);if(!node)throw Error('no '+selector+' '+text);dispatch(()=>node.click());};
const focus=['focus window',async({dispatch})=>dispatch(()=>window.dispatchEvent(new Event('focus')))];
const app={id:'a'.repeat(64),name:'Fixture',executablePath:'/fixture/app'};
const launch={name:'Visual Studio Code.app',path:'/Applications/Visual Studio Code.app',icon:'data:image/png;base64,aWNvbg=='};
const windows=(sessionLocked,captureAvailable=true,elevated=false)=>({platform:'windows',sessionLocked,captureAvailable,elevated,helper:{path:'C:\\helper.exe'}});

it('PermissionPanel: requests a missing privilege, opens settings, refreshes on focus',async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[
    f.publish('observed',observed(value)),['request',byText(en.request)],['settings',byText(en.granted)],focus]);
  expect(a).toEqual(e);
  expect(e.at(-1).log).toEqual([['refresh'],['request','accessibility'],['openSettings','screenRecording'],['refresh']]);
});

for(const dictionary of [en,zh]) it(`PermissionPanel: waits for platform identification (${dictionary===en?'en':'zh'})`,async()=>{
  const f=panel(dictionary);
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[
    f.publish('native failure',s=>({system:{...s.system,busy:false,error:'connection lost'},busy:false})),
    f.publish('provider answered',{windowsProvider:{value:false,error:null,busy:false}}),
    f.publish('observed',observed({...value,system:{...value.system,accessibility:true,screenRecording:false}})),
    ['request',byText(dictionary.request)]]);
  expect(a).toEqual(e);
});

it('PermissionPanel: query failure keeps apps, retry, busy and recovery',async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[
    f.publish('failed',{...observed({...value,allowedApps:[app]}),system:{value:value.system,busy:false,error:'offline'},busy:false}),
    ['revoke',byText(en.revoke)],['retry',byText(en.retry)],
    f.publish('busy',s=>({system:{...s.system,busy:true},busy:true})),
    f.publish('recovered',s=>({system:{...s.system,busy:false,error:null},busy:false})),
    f.publish('no apps',observed(value))]);
  expect(a).toEqual(e);
});

it('PermissionPanel: application groups, icons, blocked retry and launch application badges',async()=>{
  const f=panel();
  const blocked={id:'c'.repeat(64),name:'Blocked application'};
  const shell={id:'b'.repeat(64),name:'Notepad',iconPath:'shell:AppsFolder\\Package!App'};
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[
    f.publish('apps only',{applications:{value:{...value,allowedApps:[app,shell]},busy:false,error:null}}),
    f.publish('system',{system:{value:{...value.system,launchApplication:launch},busy:false,error:null}}),
    f.publish('icons',{icons:{value:{[app.executablePath]:'data:image/png;base64,aWNvbg==',[shell.iconPath]:'data:image/png;base64,b2xk'},busy:false,error:null}}),
    f.publish('blocked',s=>({applications:{value:{...value,allowedApps:[shell],blockedApps:[blocked],persistentAvailable:false},busy:false,error:null}})),
    ['retry approval',byText(en.retryApproval)],
    f.publish('icon-less launch app',{system:{value:{...value.system,launchApplication:{name:'iTerm.app',path:'/Applications/iTerm.app'}},busy:false,error:null}}),
    f.publish('system offline',s=>({system:{...s.system,error:'offline'}}))]);
  expect(a).toEqual(e);
});

for(const key of ['applications','icons']) it(`PermissionPanel: contains a failed ${key} query; changing disables retry`,async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[
    f.publish('failed',{...observed(value),[key]:{value:null,busy:false,error:'offline'}}),
    ['retry',byText(en.retry)],f.publish('changing',{changing:true})]);
  expect(a).toEqual(e);
});

for(const sessionLocked of [true,false,null]) it(`PermissionPanel: Windows guidance lock=${sessionLocked}`,async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[
    f.publish('windows',{...observed(value),system:{value:windows(sessionLocked),error:null,busy:false}}),
    f.publish('capture unavailable, elevated',{system:{value:{...windows(false,false,true),helper:{}},error:null,busy:false}}),
    f.publish('helper failed',s=>({system:{...s.system,error:'offline'}})),
    ['retry',byText(en.retry)]]);
  expect(a).toEqual(e);
});

it('PermissionPanel: Windows provider before platform, provider lookup failure, then macOS',async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[
    f.publish('windows provider',{system:{value:null,error:'Native helper not found',busy:false},windowsProvider:{value:true,error:null,busy:false}}),
    f.publish('lookup failed',{system:{value:null,error:'helper missing',busy:false},windowsProvider:{value:null,error:'offline',busy:false}}),
    ['retry',byText(en.retry)],
    f.publish('not windows',{windowsProvider:{value:false,error:null,busy:false}}),
    f.publish('observed',{system:{value:value.system,error:null,busy:false}}),
    f.publish('both granted',{system:{value:{...value.system,accessibility:true},error:null,busy:false}})]);
  expect(a).toEqual(e);
});

it('PermissionPanel: changing while a stale error is shown keeps content and disables actions',async()=>{
  const f=panel(en,s=>s.set(v=>({...v,...observed(value),system:{value:value.system,busy:false,error:'provider is reloading'},busy:false,changing:true})));
  const [e,a]=await both(O.PermissionPanel,PermissionPanel,f.props,[focus,
    f.publish('refreshing',s=>({system:{...s.system,busy:true,error:null},busy:true,changing:false})),
    f.publish('settled',s=>({system:{...s.system,busy:false},busy:false}))]);
  expect(a).toEqual(e);
});

it('PermissionPanel: unmount removes the focus listener',async()=>{
  const f=panel();
  const log=[];
  await run('svelte',PermissionPanel,(fw,l,R)=>({...f.props(fw,l,R),refresh:()=>log.push('refresh')}));
  window.dispatchEvent(new Event('focus'));
  expect(log).toEqual(['refresh']);
});

it('PermissionSetup: offers setup after inspection, actions, then dismisses once ready',async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionSetup,PermissionSetup,f.props,[
    f.publish('observed',observed(value)),['open setup',byText(en.openSetup)],['later',byText(en.later)],
    f.publish('pending',s=>({system:{...s.system,busy:true},busy:true})),
    f.publish('ready',observed({...value,system:{...value.system,accessibility:true}}))]);
  expect(a).toEqual(e);
  expect(e.at(-1).log).toEqual([['refresh'],['onOpenDetails'],['onDismiss'],['onDismiss']]);
});

it('PermissionSetup: stale error waits for a current observation; failure offers details',async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionSetup,PermissionSetup,f.props,[
    f.publish('reloading',s=>({system:{...s.system,busy:true,error:'provider is reloading'},busy:true})),
    f.publish('failed',s=>({system:{...s.system,busy:false,error:'offline'},busy:false})),
    f.publish('observed',observed(value))]);
  expect(a).toEqual(e);
});

for(const [sessionLocked,captureAvailable] of [[true,true],[false,true],[false,false],[null,true]])
  it(`PermissionSetup: Windows lock=${sessionLocked} capture=${captureAvailable}`,async()=>{
    const f=panel(en,s=>s.set(v=>({...v,system:{value:{...windows(sessionLocked,captureAvailable),helper:{}},error:null,busy:false}})));
    const [e,a]=await both(O.PermissionSetup,PermissionSetup,f.props);
    expect(a).toEqual(e);
  });

it('PermissionToast: absent, revoked, failed',async()=>{
  const f=panel();
  const [e,a]=await both(O.PermissionToast,PermissionToast,f.props,[
    f.publish('revoked',{toast:{id:1,kind:'revoked'}}),f.publish('failed',{toast:{id:2,kind:'failed',message:'write refused'}}),
    f.publish('cleared',{toast:null})]);
  expect(e[0].root).toEqual([]);
  expect(a).toEqual(e);
});

it('PermissionToast: dismisses after the hold',async()=>{
  vi.useFakeTimers();
  const dismissToast=vi.fn();
  const f=panel(en,s=>s.set(v=>({...v,toast:{id:1,kind:'revoked'}})));
  await run('svelte',PermissionToast,(fw,l,R)=>({...f.props(fw,l,R),dismissToast}),[['wait',async()=>{vi.advanceTimersByTime(4000);}]]);
  expect(dismissToast).toHaveBeenCalledTimes(1);
});

// application-approval.client.spec.tsx: the card input each side hands to the factory, and the answers it sends.
function approval(item,dictionary,resolve,{registered=true,channel=true,closed=false}={}) {
  const kit=childSlots('@deepseek-ai/dsh-cua',{},registered?['conversation.approval.card']:[]);
  const cards=[];
  const props=(framework,log,React)=>{
    const pending=new PendingQuestion('s1',[item]);
    const request=createWaterfallRequest(undefined,undefined,()=>{});
    if(channel) pending.attachWaterfall(request.channel);
    if(closed) pending.close();
    request.result.then(result=>log.push(['answer',result]),()=>{});
    const render=kit.renderFactorySlot(framework,React);
    return {matched:selectApplicationApproval(pending),t:translator(dictionary),resolveText:resolve,
      renderFactorySlot:(name,input)=>{cards.push([framework,name,input]);return render(name,input);}};
  };
  return {props,cards,svelte:{context:kit.context}};
}
const requestKeys=records=>JSON.parse(JSON.stringify(records).replace(/question:[0-9a-f]+:\d+/g,'question:KEY'));
const card=(cards,framework)=>cards.filter(([f])=>f===framework).at(-1);
const answer=(cards,choice)=>[choice,async({framework})=>{const [, ,input]=card(cards,framework);await input[choice]();}];

for(const choice of ['onAllow','onReject','onAlways']) it(`ApplicationApproval: ${choice} sends the provider's exact option`,async()=>{
  const intent={kind:'approval',approve:'task-value',reject:'deny-value',always:'saved-value',subject:{name:'Calculator'},
    display:{question:{en:'Allow?',zh:'允许吗？'},detail:{en:'Scope',zh:'本次任务'},approve:{en:'Task',zh:'本次任务允许'}}};
  const a0=approval({id:'cua-app-access',question:'English question',detail:'English detail',intent},zh,text=>text.zh ?? text.en);
  const [e,a]=(await both(OApplicationApproval,ApplicationApproval,a0.props,[answer(a0.cards,choice)],{svelte:a0.svelte})).map(requestKeys);
  expect(a).toEqual(e);
  const [, name,input]=card(a0.cards,'svelte');
  expect(name).toBe('conversation.approval.card');
  expect(Object.keys(input).sort()).toEqual(Object.keys(card(a0.cards,'react')[2]).sort());
  expect(input.warning).toEqual({label:zh.approvalRisks,title:zh.approvalRiskTitle,detail:zh.approvalRiskNotice});
  expect(e.at(-1).log.length).toBe(1);
});

it('ApplicationApproval: system input without persistence, detail or subject',async()=>{
  const display={question:{en:'Move pointer?',zh:'允许移动鼠标指针吗？'},detail:{en:'Until restart',zh:'重启后失效'},approve:{en:'Allow for this session',zh:'本会话允许'}};
  for(const item of [{id:'cua-system-input',question:display.question.en,detail:display.detail.en,intent:{kind:'approval',approve:display.approve.en,reject:'Deny',display}},
    {id:'cua-app-access',question:'Allow?',intent:{kind:'approval',approve:'Task',reject:'Deny'}}]) {
    const a0=approval(item,zh,text=>text.zh);
    const [e,a]=(await both(OApplicationApproval,ApplicationApproval,a0.props,[],{svelte:a0.svelte})).map(requestKeys);
    expect(a).toEqual(e);
    const keys=f=>Object.keys(card(a0.cards,f)[2]).sort();
    expect(keys('svelte')).toEqual(keys('react'));
    expect(card(a0.cards,'svelte')[2].canAnswer()).toBe(true);
  }
});

it('register.js mounts the same services, slots, keys, ids, priority and effect label as mount.ts',async()=>{
  expect(inject).toEqual(oInject);
  const contribution={package:'@deepseek-ai/dsh-cua',descriptors:[]};
  const expected=await recordPlugin(ctx=>oMount(ctx,contribution));
  const actual=await recordPlugin(ctx=>mountCuaPermissions(ctx,contribution));
  expect(actual).toEqual(expected);
  expect(expected.filter(e=>e[0]==='slots.register').map(e=>e.at(-1))).toEqual(['ApplicationApproval','PermissionPanel','PermissionSetup','PermissionToast']);
});

// cua does not register the card (see the comment in ApplicationApproval.svelte): the outlet renders whatever definition
// the host registers for 'conversation.approval.card' (here the kit's probe), and nothing without one. The ported card
// itself, rendered through this outlet and answered by real clicks, is covered in cua-approval-card.test.js.
it('ApplicationApproval: the outlet renders the registered card definition, and nothing when none is registered',async()=>{
  const item={id:'cua-app-access',question:'Allow?',detail:'Scope',intent:{kind:'approval',approve:'Task',reject:'Deny',always:'Always'}};
  const on=approval(item,en,text=>text.en);
  const [shown]=(await run('svelte',ApplicationApproval,on.props,[],on.svelte)).map(r=>requestKeys([r])[0]);
  const anchor=shown.root[0];
  expect(anchor.attributes['data-slot-factory']).toBe('conversation.approval.card');
  expect(anchor.children[0].attributes['data-factory']).toBe('conversation.approval.card');
  expect(JSON.parse(anchor.children[0].attributes['data-props'])).toMatchObject({title:'Allow?',description:'Scope',allowLabel:'Task',
    warning:{label:en.approvalRisks}});
  const off=approval(item,en,text=>text.en,{registered:false});
  const [empty]=await run('svelte',ApplicationApproval,off.props,[],off.svelte);
  expect(empty.root).toEqual([]);
  expect(card(off.cards,'svelte')[1]).toBe('conversation.approval.card');
});

for(const [label,state] of [['channel-less',{channel:false}],['closed',{closed:true}]])
  it(`ApplicationApproval: a ${label} question cannot be answered on either side`,async()=>{
    const a0=approval({id:'cua-app-access',question:'Allow?',intent:{kind:'approval',approve:'Task',reject:'Deny',always:'Always'}},en,text=>text.en,state);
    const [e,a]=(await both(OApplicationApproval,ApplicationApproval,a0.props,[],{svelte:a0.svelte})).map(requestKeys);
    expect(a).toEqual(e);
    expect(card(a0.cards,'svelte')[2].canAnswer()).toBe(false);
    expect(card(a0.cards,'react')[2].canAnswer()).toBe(false);
    // A late answer settles the same way on both sides (channel-less: rejected; closed: ignored by the question).
    const settle=async f=>{try{await card(a0.cards,f)[2].onAllow();return 'resolved';}catch(error){return 'rejected:'+error.message;}};
    expect(await settle('svelte')).toBe(await settle('react'));
  });
