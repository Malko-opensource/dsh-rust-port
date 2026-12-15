import './electron-cleanup.test.mjs';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {inspectElectronPreloads,convertElectronPreloads} from './electron-preload.mjs';
import {beginListenerRegistration,createListenerOwner} from './electron-listener-owner.mjs';
import {renderListenerBody} from './electron-preload-listeners.mjs';
import {renderForwardedInvoke} from './electron-forwarding-shape.mjs';
import {desktopBrowserBridge} from './desktop-browser.mjs';
import {welcomePreload,welcomePreloadTarget,welcomeWindowSources} from './desktop-welcome-window.mjs';

const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
function fixture(text,extra=[]) {return new Map([['arbitrary/entry.ts',text],...extra]);}

test('lexical Electron and constant bindings, forwarding order, repeats and Promise forms',()=>{
  const files=fixture(`
    import {ipcRenderer as port} from 'electron/renderer';
    import * as api from 'electron';
    import {C as K, Name} from './channels.ts';
    export const choices={
      change: (first:string,second:string)=>port.invoke(K.op,second,first,second),
      prior: async (s: string) => await api.ipcRenderer['invoke'](Name,s),
      direct(s:string){return port.invoke(\`fixed\`,s);},
      delayed: async () => port.invoke('literal')
    };
    function other(port:{invoke(ch:string):unknown}) {return port.invoke('shadow');}
    function otherKeys(K:{op:string}) {return port.invoke(K.op);}
    export const capture=(s:string)=>() => port.invoke('op',s);
  `,[['arbitrary/channels.ts', "export const C={op:'inverse-order'} as const; export const Name='stable';"]]);
  const {wrappers,diagnostics}=inspectElectronPreloads(files);
  assert.deepEqual(wrappers.map(w=>[w.name,w.channel,w.async,w.awaited,w.argumentIndices]),[
    ['change','inverse-order',false,false,[1,0,1]],['prior','stable',true,true,[0]],
    ['direct','fixed',false,false,[0]],['delayed','literal',true,false,[]],
  ]);
  assert.equal(renderForwardedInvoke(wrappers[0],'bound.invoke','policy.channel',['a','b']),
    'bound.invoke(policy.channel, b, a, b)');
  assert.equal(wrappers.find(w=>w.channel==='shadow'),undefined);
  assert.deepEqual(diagnostics.map(d=>d.reason),['unresolved-channel','non-forwarding-body-or-arguments']);
});

test('events, effects, transformed arguments, dynamic channels and optional calls stay out of native emission',()=>{
  const {wrappers,diagnostics}=inspectElectronPreloads(fixture(`
    import {ipcRenderer} from 'electron';
    import type {ipcRenderer as typeOnly} from 'electron';
    typeOnly.invoke('type');
    const args={get computed(){return 'unexpected';}};
    let channel='mutable';
    const a=(s:string)=>ipcRenderer.invoke('one', s.trim());
    const b=()=>{log();return ipcRenderer.invoke('two');};
    const c=()=>ipcRenderer.invoke(args.computed);
    const d=()=>ipcRenderer.invoke(channel);
    const table={op:'before'};
    table.op='after';
    const changed=()=>ipcRenderer.invoke(table.op);
    const passed={op:'unused'}; consume(passed);
    const escaped=()=>ipcRenderer.invoke(passed.op);
    const e=(x='default')=>ipcRenderer.invoke('one',x);
    const f=(...xs: any[])=>ipcRenderer.invoke('one',...xs);
    const g=()=>ipcRenderer.invoke?.('one');
    const h=()=>ipcRenderer.invoke('one').then(consume);
    const send=(x:string)=>ipcRenderer.send('one',x);
    const sync=()=>ipcRenderer.sendSync('one');
    const on=(cb:any)=>{ipcRenderer.on('event',cb);return ()=>ipcRenderer.removeListener('event',cb);};
  `));
  assert.deepEqual(wrappers,[]);
  const reasons=diagnostics.reduce((acc,d)=>(acc[d.reason]=(acc[d.reason]??0)+1,acc),{});
  assert.deepEqual(reasons,{
    'non-forwarding-body-or-arguments':5,'unresolved-channel':4,'optional-call':1,'non-invoke-operation':4,
  });
});

const browserTarget='app/src/browser-bridge.js';
function boundaries() {
  const sourceMap=JSON.parse(read('tools/adapter-map.json'));
  const adapters=new Map(sourceMap.map(r=>[r.path,r]));
  const owners=sourceMap.filter(r=>r.targets.includes(browserTarget)).map(r=>r.path);
  assert.equal(owners.length,1);
  const ipcPath=owners[0].replace(/[^/]+$/,'ipc.ts');
  const inputs=new Map([...new Set([...welcomeWindowSources,...owners,ipcPath])].map(p=>[p,read('upstream/adapters/'+p)]));
  const generated=new Map([[welcomePreloadTarget,welcomePreload(inputs)],[browserTarget,desktopBrowserBridge(inputs)]]);
  return {adapters,inputs,generated};
}
test('only already-authorized, implemented native bridges are lowered on Windows or CRLF input',()=>{
  const {adapters,inputs,generated}=boundaries();
  const lowered=convertElectronPreloads(inputs,{adapters,generated,readPort:p=>read(p).replace(/\r?\n/g,'\r\n')});
  assert.deepEqual(lowered.wrappers.filter(r=>r.status==='lowered').map(r=>r.channel).sort(),[
    'dsh-desktop:browser-acquire','dsh-desktop:browser-release',
    'dsh-welcome:analytics-enabled','dsh-welcome:save-api-key','dsh-welcome:skip',
  ]);
  assert.equal(lowered.outputs.size,2);
  const before=generated.get(welcomePreloadTarget),after=lowered.outputs.get(welcomePreloadTarget);
  assert.ok(after.startsWith(before.split('const api =')[0]));
  assert.match(after,/onAccountState: \(listener\) => \{ return welcomeStateListeners\.subscribe/);
  assert.equal(lowered.listeners.filter(r=>r.status==='lowered').length,1);
  assert.equal(lowered.wrappers.find(r=>r.channel==='dsh-welcome:start').status,'partial');
  assert.ok(after.includes('call(WELCOME_IPC.saveApiKey, value)'));
  assert.ok(!after.includes('invoke("shell_onboarding_api_key"'));
});

test('a missing owner, native proof, capability, command registration or matching target prevents emission',()=>{
  const {adapters,inputs,generated}=boundaries();
  const config=JSON.parse(read('desktop/tauri.conf.json'));
  const foreign=structuredClone(config);
  for(const c of foreign.app.security.capabilities)c.remote={urls:['https://example.invalid/*']};
  const changedPort=[
    ['desktop/tauri.conf.json',JSON.stringify(foreign)],
    ['desktop/build.rs',read('desktop/build.rs').replaceAll('"welcome_action"','"missing"')],
    ['desktop/src/main.rs',read('desktop/src/main.rs').replaceAll('welcome_window::welcome_action','other::welcome_action')],
    ['desktop/src/welcome_window.rs',read('desktop/src/welcome_window.rs').replace('o.proof == proof','true')],
  ];
  for(const [path,change] of changedPort){
    assert.notEqual(change,read(path));
    const result=convertElectronPreloads(inputs,{adapters,generated,readPort:p=>p===path?change:read(p)});
    assert.equal(result.outputs.has(welcomePreloadTarget),false,path);
  }
  assert.equal(convertElectronPreloads(inputs,{adapters:new Map(),generated,readPort:read}).outputs.size,0);
  const other=new Map(generated).set(welcomePreloadTarget,generated.get(welcomePreloadTarget).replace('window.top !== window','false'));
  assert.equal(convertElectronPreloads(inputs,{adapters,generated:other,readPort:read}).outputs.has(welcomePreloadTarget),false);
});

test('binds the returned disposer to the same channel, Electron object and scoped function declaration',()=>{
  const registration=`
    import {ipcRenderer as bridge} from 'electron';
    const channel='scoped:event';
    const api={subscribe(listener){
      const delivery=(_event, first, second)=>{listener(second,first,second);};
      bridge.on(channel,delivery);
      return ()=>{ bridge.removeListener(channel,delivery); };
    }};
  `;
  const project=text=>inspectElectronPreloads(fixture(text)).listeners[0];
  const row=project(registration);
  assert.equal(row.paired,true);
  assert.deepEqual(row.payloadIndices,[1,0,1]);
  assert.deepEqual(row.status,'partial');
  assert.equal(renderListenerBody(row,'owner','payload0'),
    '{ return owner.subscribe((payload0_, payload1) => { payload0(payload1, payload0_, payload1); }); }');
  for(const [a,b] of [
    ['removeListener(channel','removeListener("other"'],['return ()=>{ bridge','return (bridge)=>{ bridge'],
    ['removeListener(channel,delivery)','removeListener(channel,(_event,one,two)=>listener(two,one,two))'],
  ])assert.equal(project(registration.replace(a,b)).paired,false);
  for(const [a,b] of [
    ['listener(second,first,second)','listener(_event)'],['listener(second,first,second)','listener(transform(second))'],
    ['return ()=>{ bridge','return async ()=>{ bridge'],['bridge.removeListener(channel,delivery);','return bridge.removeListener(channel,delivery);'],
    ['const delivery=', 'let delivery='], ['bridge.on(channel,delivery);','bridge.on(channel,delivery); log();'],
  ]){
    const partial=project(registration.replace(a,b));
    assert.equal(partial.paired,true);
    assert.equal(partial.payloadIndices,undefined);
  }
});

test('async event registration joins a late unlisten exactly once across owner retirement and replacement',async()=>{
  let publishOld,finish,startCount=0,releaseCount=0,finishRelease;
  const a=new AbortController();
  const old=createListenerOwner(deliver=>{
    startCount++;publishOld=deliver;
    return new Promise(resolve=>finish=resolve);
  },a.signal);
  const trace=[];
  const ready=old.ready();
  const result=assert.rejects(ready,/owner closed/);
  const remove=old.subscribe(value=>trace.push(['old',value]));
  remove();
  old.subscribe(value=>trace.push(['old',value]));
  assert.equal(startCount,1);
  a.abort();
  const teardown=old.close();
  assert.equal(old.close(),teardown);
  let publishNew;
  const replacement=createListenerOwner(deliver=>{publishNew=deliver;return ()=>{};});
  await replacement.ready();
  replacement.subscribe(value=>trace.push(['new',value]));
  publishOld('stale');
  publishNew('fresh');
  finish(()=>{releaseCount++;return new Promise(resolve=>finishRelease=resolve);});
  await result;
  assert.equal(releaseCount,1);
  let settled=false;
  teardown.then(()=>settled=true);
  await Promise.resolve();
  assert.equal(settled,false);
  finishRelease();
  await teardown;
  await replacement.close();
  assert.deepEqual(trace,[['new','fresh']]);
});

test('synchronous disposer, duplicate public listeners and removal inside an active delivery follow EventEmitter',async()=>{
  let fire,detached=0;
  const owner=createListenerOwner(deliver=>{fire=deliver;return ()=>{detached++;};});
  await owner.ready();
  const log=[];
  let removeSecond;
  owner.subscribe(value=>{log.push('first'+value);removeSecond();});
  const same=value=>log.push('same'+value);
  removeSecond=owner.subscribe(same);
  const removeThird=owner.subscribe(same);
  fire(1);fire(2);
  removeThird();removeThird();fire(3);
  assert.deepEqual(log,['first1','same1','same1','first2','same2','first3']);
  await owner.close();
  fire(4);
  assert.equal(detached,1);
  assert.equal(log.at(-1),'first3');
});

test('failed native registration can retry while active, and an already-revoked owner never registers',async()=>{
  let attempts=0;
  const preclosed=new AbortController();preclosed.abort();
  const none=createListenerOwner(()=>{attempts++;},preclosed.signal);
  await assert.rejects(none.ready(),/owner closed/);
  await none.close();
  assert.equal(attempts,0);
  let releases=0;
  const owner=createListenerOwner(()=>{if(++attempts===1)throw new Error('unavailable');return ()=>{releases++;};});
  await assert.rejects(owner.ready(),/unavailable/);
  await owner.ready();
  await owner.close();
  assert.deepEqual([attempts,releases],[2,1]);
});
test('a single source disposer returns synchronously and joins a native registration that is still in flight',async()=>{
  let publish,finish,unlistened=0;
  const seen=[];
  const link=beginListenerRegistration(deliver=>{
    publish=deliver;return new Promise(resolve=>finish=resolve);
  },value=>seen.push(value));
  const observed=assert.rejects(link.ready,/owner closed/);
  assert.equal(link.dispose(),undefined);
  publish('late');
  const joined=link.close();
  finish(()=>{unlistened++;});
  await Promise.all([observed,joined]);
  assert.deepEqual(seen,[]);
  assert.equal(unlistened,1);
});
