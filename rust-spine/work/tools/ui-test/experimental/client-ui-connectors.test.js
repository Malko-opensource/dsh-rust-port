// Parity of the client-ui-connectors Svelte ports against the original React components.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-connectors.test.js
import {ORIGINAL_ROOT} from '../../sibling-repos.mjs';
import {afterEach,describe,expect,it,vi} from 'vitest';
import {both,childSlots,createSnapshotStore,mark,observe,translator} from './parity.js';
import {en} from '../../../app/src/ported/packages/experimental/client-ui-connectors/src/client/locales.ts';

const O='../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-connectors/';
const originals=import.meta.glob('../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-connectors/src/**/*.{ts,tsx}');
const original=async(path,name)=>{
  const value=(await originals[O+path]())[name];
  if(!value) throw Error('no export '+name+' in '+path);
  return value;
};
const port=name=>import(`../../../app/src/experimental/client-ui-connectors/${name}.svelte`).then(m=>m.default);
const t=translator(en);
afterEach(()=>{vi.useRealTimers();document.body.replaceChildren();});
// Asset URLs differ by location (original checkout vs product copy); compare their file names.
const assetNames=records=>JSON.parse(JSON.stringify(records).replace(/"src":"[^"]*\/([^/"]+\.svg)"/g,'"src":"$1"'));

async function compare(name,file,props,steps,options={}) {
  const [expected,actual]=await both(await original('src/client/'+file,name),await port(name),props,steps,options);
  expect(assetNames(actual)).toEqual(assetNames(expected));
  return expected;
}
const click=selector=>async({query,dispatch})=>{dispatch(()=>query(selector).click());};
const clickText=(selector,text)=>async({queryAll,dispatch})=>{dispatch(()=>queryAll(selector).find(node=>node.textContent===text).click());};

describe('ConnectorsTab',()=>{
  const states=[
    {status:'idle',connectors:{},busy:[],failed:null},
    {status:'loading',connectors:{},busy:[],failed:null},
    {status:'error',connectors:{},busy:[],failed:null},
    {status:'ready',connectors:{'@deepseek-ai/dsh-feishu':'enabled','@deepseek-ai/dsh-wecom':'installed','@deepseek-ai/dsh-dingtalk':'missing'},
      busy:['@deepseek-ai/dsh-wecom'],failed:'@deepseek-ai/dsh-notion'},
  ];
  for(const [index,state] of states.entries()) for(const version of [undefined,'1.2.3']) for(const page of [undefined,'new','server:x'])
    it(`state ${index}, version ${version}, page ${page}`,async()=>{
      const slots=childSlots('connectors',{'connectors.actions':{kind:'list',entries:['add-server']},'connectors.custom':{kind:'single',entries:['custom']}});
      let store;
      await compare('ConnectorsTab','ConnectorsTab.tsx',(framework,log,React)=>(store=createSnapshotStore(state),{
        t,page,version,useConnectors:observe(store,framework,React),renderSlot:slots.renderSlot(framework,React),
        ensure:()=>log.push('ensure'),retry:()=>log.push('retry'),setEnabled:(...a)=>log.push(['setEnabled',...a]),
        install:a=>log.push(['install',a]),openPackage:a=>log.push(['open',a]),openPage:a=>log.push(['openPage',a]),closePage:()=>log.push('closePage'),
      }),[
        ['interact',async c=>{
          for(const node of c.queryAll('[data-connectors] button')) c.dispatch(()=>node.click());
        }],
        ['loading',async({dispatch})=>dispatch(()=>store.set({...state,status:'loading'}))],
      ],{svelte:{context:slots.context}});
    });
  it('passes the view and the view change to its child slots',async()=>{
    for(const page of [undefined,'new','server:abc']) {
      const slots=childSlots('connectors',{'connectors.actions':{kind:'list'},'connectors.custom':{kind:'single'}});
      const store=createSnapshotStore(states[3]);
      const seen={};
      for(const framework of ['react','svelte']) {
        seen[framework]=[];
        const {run}=await import('./parity.js');
        await run(framework,framework==='react'?await original('src/client/ConnectorsTab.tsx','ConnectorsTab'):await port('ConnectorsTab'),
          (fw,log,React)=>{
            const render=slots.renderSlot(fw,React);
            return {t,page,version:'1',useConnectors:observe(store,fw,React),ensure(){},retry(){},setEnabled(){},install(){},openPackage(){},
              openPage:a=>seen[framework].push(['openPage',a]),closePage:()=>seen[framework].push('closePage'),
              renderSlot:(key,owner,opts)=>{
                seen[framework].push([key,JSON.stringify(owner.view)]);
                owner.setView({kind:'list'});owner.setView({kind:'new'});owner.setView({kind:'server',id:'q'});
                return render(key,owner,opts);
              }};
          },[],{context:slots.context});
      }
      // renderSlot only builds a request; the order the two child slot requests are built in is not observable
      // (Svelte builds the lazily derived custom request when the template reaches it). Compare per slot.
      const bySlot=log=>{const out={};let key;for(const item of log){if(Array.isArray(item)&&item[0].startsWith('connectors.'))key=item[0];(out[key]??=[]).push(item);}return out;};
      expect(bySlot(seen.svelte)).toEqual(bySlot(seen.react));
    }
  });
});

describe('AddServerAction',()=>{
  for(const status of ['idle','ready','unavailable']) it(status,async()=>{
    const store=createSnapshotStore({status});
    await compare('AddServerAction','AddServerAction.tsx',(framework,log,React)=>({
      t,useCustomServers:observe(store,framework,React),setView:view=>log.push(view)}),[
      ['press',async({queryAll,dispatch})=>{for(const b of queryAll('button')) dispatch(()=>b.click());}],
    ]);
  });
});

describe('CustomServersSection',()=>{
  const READY={status:'ready',revision:'r1',servers:[],saving:false,failure:undefined,probes:{}};
  const DOCS={serverName:'docs',transport:'streamable-http',url:'https://docs.example/mcp',headers:{},oauth:{credentialKey:'mcp-client/docs'},startupTimeoutMs:5000};
  const FILES={serverName:'files',transport:'stdio',command:'npx',args:['-y','pkg'],env:{A:'1'}};
  const server=(name,raw,status={state:'on'},inherited=false)=>({id:'mcp-server-'+name,name,raw,inherited,...status});
  const servers=[server('docs',DOCS),server('files',FILES,{state:'off'}),server('broken',undefined,{state:'failed',error:'refused'}),server('inherited',FILES,{state:'on'},true)];
  // The account section and status come from the real factory dispatcher (FactoryOutlet over a probe definition).
  const kit=childSlots('connectors',{},['connector.account']);
  async function section(state,view,steps=[]) {
    let store,next;
    return compare('CustomServersSection','CustomServersSection.tsx',(framework,log,React)=>{
      store=createSnapshotStore({...READY,...state});
      return {t,view,useCustomServers:observe(store,framework,React),renderFactorySlot:kit.renderFactorySlot(framework,React),
        setView:v=>{log.push(['setView',v]);next=v;},ensure:()=>log.push('ensure'),retry:()=>log.push('retry'),
        save:async(draft,id)=>{log.push(['save',draft,id]);return true;},remove:id=>log.push(['remove',id]),
        setEnabled:(...a)=>log.push(['setEnabled',...a]),probe:n=>log.push(['probe',n]),dismissFailure:()=>log.push('dismiss')};
    },[...steps.map(([l,s])=>[l,c=>s(c,store)]),['follow view',async({update})=>{if(next)update({view:next});}]],
    {svelte:{context:kit.context}});
  }
  it('renders nothing while unavailable',async()=>{await section({status:'unavailable'},{kind:'list'});});
  it('reports errors and an empty list',async()=>{
    await section({status:'error'},{kind:'list'},[['retry',click('[role=alert] button')],
      ['ready',async({dispatch},store)=>dispatch(()=>store.set({...READY}))],
      ['conflict',async({dispatch},store)=>dispatch(()=>store.set({...READY,failure:{kind:'conflict'}}))],
      ['refused',async({dispatch},store)=>dispatch(()=>store.set({...READY,failure:{kind:'refused',message:'nope'}}))],
      ['dismiss',click('[role=alert] button')]]);
  });
  it('lists servers with the account status factory and confirms a local command before switching it on',async()=>{
    const records=await section({servers},{kind:'list'},[
      ['switch docs off',click('[data-custom-server="docs"] [role=switch]')],
      ['switch files on',click('[data-custom-server="files"] [role=switch]')],
      ['acknowledge',async({queryAll,dispatch})=>{const box=queryAll('[role=dialog] [role=checkbox], [role=dialog] input[type=checkbox]')[0];if(box)dispatch(()=>box.click());}],
      ['confirm',clickText('[role=dialog] button',en['stdio.enableConfirm'])],
    ]);
    expect(JSON.stringify(records[0].root)).toContain('\\"presentation\\":\\"status\\"');
  });
  // An unreadable or vanished server's page shows only the 'gone' alert, as custom-servers.client.spec.tsx:243-258.
  for(const id of ['mcp-server-broken','gone']) it('page '+id+' shows only the gone alert',async()=>{
    const records=await section({servers},{kind:'server',id});
    expect(JSON.stringify(records[0].root)).toContain(en['custom.gone']);
    expect(JSON.stringify(records[0].root)).not.toContain(en['form.save']);
  });
  // custom-servers.client.spec.tsx:383-397: the rows below a removed header or argument row keep their inputs (same
  // node, same value); the transport and authentication controls walk with the arrow keys.
  it('keeps the inputs below a removed row and walks the segmented controls with the keyboard',async()=>{
    const REMOTE={serverName:'remote',transport:'streamable-http',url:'https://r.example/mcp',headers:{'X-A':'1','X-B':'2'}};
    const LOCAL={serverName:'local',transport:'stdio',command:'srv',args:['--root','/srv']};
    const key=(selector,name)=>async({query,dispatch})=>{dispatch(()=>query(selector).dispatchEvent(new KeyboardEvent('keydown',{key:name,bubbles:true,cancelable:true})));};
    const records=await section({servers:[server('remote',REMOTE,{state:'off'}),server('local',LOCAL,{state:'off'})]},{kind:'server',id:'mcp-server-remote'},[
      ['mark second key',async c=>{const second=c.queryAll('fieldset input[aria-label="'+en['form.rowKey']+'"]')[1];second.setAttribute('data-test-second','');await mark('[data-test-second]','below')(c);}],
      ['remove first',async({queryAll,dispatch})=>dispatch(()=>queryAll('fieldset button[aria-label="'+en['form.removeRow']+'"]')[0].click())],
      ['focus auth',async({query,dispatch})=>dispatch(()=>query('[id^="connectors-server-auth-"][aria-selected="true"]').focus())],
      ['arrow right',key('[id^="connectors-server-auth-"][aria-selected="true"]','ArrowRight')],
      ['end',key('[id^="connectors-server-auth-"][aria-selected="true"]','End')],
      ['transport home',async c=>{await c.dispatch(()=>c.query('[id^="connectors-server-transport-"][aria-selected="true"]').focus());await key('[id^="connectors-server-transport-"][aria-selected="true"]','Home')(c);}],
    ]);
    const removed=JSON.stringify(records.find(record=>record.step==='remove first').root);
    expect(removed).toContain('":mark":"below"');
    expect(removed).toContain('":value":"X-B"');
    expect(removed).not.toContain('":value":"X-A"');
    expect(JSON.stringify(records.at(-1).root)).toContain('"aria-selected":"true","class":"tab","id":"connectors-server-transport-stdio","role":"tab","tabindex":"0","type":"button",":focused":"true"');
  });
  for(const view of [{kind:'new'},{kind:'server',id:'mcp-server-docs'},{kind:'server',id:'mcp-server-files'},{kind:'server',id:'mcp-server-inherited'}])
    it('page '+JSON.stringify(view),async()=>{
      await section({servers,probes:{docs:{status:'passed',tools:3}}},view,[
        ['save',clickText('button',en['form.save'])],
        ['probe',async({queryAll,dispatch})=>{const b=queryAll('button').find(n=>n.textContent===en['custom.probe']);if(b)dispatch(()=>b.click());}],
        ['remove',async({queryAll,dispatch})=>{const b=queryAll('button').find(n=>n.textContent===en['custom.remove']);if(b)dispatch(()=>b.click());}],
        ['add arg',async({queryAll,dispatch})=>{const b=queryAll('button').find(n=>n.textContent===en['form.addArg']);if(b)dispatch(()=>b.click());}],
      ]);
    });
});

// register.js runs in the original's own plugin bench (cordis Context, SlotRegistry, LocaleRuntime, TestRemote) beside the
// original mount.ts, replaying browser-plugin.client.spec.ts: service gating, the registered faces and pinned version,
// and the order in which the section's stream and the Remote close on disposal.
const R=ORIGINAL_ROOT+'/';
const benchModules=import.meta.glob(['../../../../dsh-rust-port-checks/original-841f76d/vendor/cordis/src/index.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/client/index.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-renderer/src/client/index.ts',
  '../../../../dsh-rust-port-checks/original-841f76d/packages/test-support/client-runtime/src/index.ts']);
const benchModule=path=>benchModules['../../../../dsh-rust-port-checks/original-841f76d/'+path]();
async function bench(mount,inject,namespaces={pluginManager:{listBundles:vi.fn()}}) {
  const {Context}=await benchModule('vendor/cordis/src/index.ts');
  const {LocaleRuntime}=await benchModule('packages/client/locale/src/client/index.ts');
  const {SlotRegistry}=await benchModule('packages/client/ui-renderer/src/client/index.ts');
  const {TestRemote}=await benchModule('packages/test-support/client-runtime/src/index.ts');
  class MountingRemote extends TestRemote {
    mounted=vi.fn();
    unmounted=vi.fn(async()=>{});
    $mount(value) {this.mounted(value);return Promise.resolve(this.unmounted);}
  }
  const ctx=new Context();
  await ctx.plugin(SlotRegistry).await();
  const locale=new LocaleRuntime(ctx);
  ctx.provide('locale',locale);
  const remote=new MountingRemote(ctx,namespaces);
  const slots=ctx.get('slots');
  slots.register({name:'root',children:{'plugins.tab':{kind:'list',scope:'root'}}},()=>null);
  const fiber=ctx.plugin({inject:[...inject],apply:child=>mount(child)});
  await fiber.await();
  return {ctx,locale,remote,slots,fiber};
}
const contribution={package:'@deepseek-ai/dsh-client-ui-connectors',descriptors:[]};
const mounts=async()=>{
  const originalMount=await originals[O+'src/client/mount.ts']();
  const portMount=await import('../../../app/src/experimental/client-ui-connectors/register.js');
  return [['original',originalMount],['port',portMount]];
};
const shape=entry=>({id:entry?.options.id,locale:entry?.locale,component:entry?.component?.name?.replace(/^\$*|_?Svelte$|\[.*$/g,'')});

describe('register.js',()=>{
  it('declares the same injections and pins the release version',async()=>{
    const [[,o],[,p]]=await mounts();
    expect(p.inject).toEqual(o.inject);
    const {readFileSync}=await import('node:fs');
    expect(p.CLIENT_VERSION).toBe(JSON.parse(readFileSync(R+'package.json','utf8')).version);
  });
  it('contributes the tab, follows Host changes, and withdraws the tab with its fiber',async()=>{
    const results=[];
    for(const [label,m] of await mounts()) {
      const listBundles=vi.fn(()=>Promise.resolve({ok:true,value:[]}));
      const {ctx,locale,remote,slots,fiber}=await bench(c=>m.mountConnectors(c,contribution),m.inject,{pluginManager:{listBundles}});
      const [entry]=slots.entries('plugins.tab');
      const record={id:entry?.options.id,label:entry?.options.label?.(),children:entry?.options.children};
      remote.emit('plugin-manager/changed',[{reason:'install'}]);
      ctx.emit('connection/reset');
      record.before=listBundles.mock.calls.length;
      const face=entry.inject();
      record.version=face.version;
      face.ensure();
      await vi.waitFor(()=>{expect(face.hooks.connectors.getSnapshot().status).toBe('ready');});
      remote.emit('plugin-manager/changed',[{reason:'install'}]);
      ctx.emit('connection/reset');
      await vi.waitFor(()=>{expect(listBundles).toHaveBeenCalledTimes(3);});
      record.mounted=remote.mounted.mock.calls;
      await fiber.dispose();
      record.after=slots.entries('plugins.tab').length;
      record.dictionary=locale.bind('connectors')('title');
      record.unmounted=remote.unmounted.mock.calls.length;
      await ctx.fiber.dispose();
      results.push([label,record]);
    }
    expect(results[0][1].version).toBe(process.env.DSH_CLIENT_VERSION);
    // The original reads process.env at bundle time (undefined under this runner); the port's face carries the release.
    expect(results[1][1].version).toBe('0.2.3-alpha.3');
    delete results[0][1].version;delete results[1][1].version;
    expect(results[1][1]).toEqual(results[0][1]);
  });
  it('adds the section and its action once the services exist, and closes the stream before the Remote',async()=>{
    const results=[];
    for(const [label,m] of await mounts()) {
      const {remote,slots,fiber,ctx}=await bench(c=>m.mountConnectors(c,contribution),m.inject);
      const record={before:[slots.entries('connectors.custom').length,slots.entries('connectors.actions').length]};
      const steps=[];
      remote.unmounted.mockImplementation(async()=>{steps.push('remote unmounted');});
      async function* watchServers(signal) {
        steps.push('stream opened');
        const closed=Promise.withResolvers();
        signal.addEventListener('abort',()=>{steps.push('stream closed');closed.resolve();},{once:true});
        yield {available:true,revision:'r1',servers:[]};
        await closed.promise;
      }
      remote.provideNamespaces({connectors:{watchServers,saveServer:vi.fn(),removeServer:vi.fn(),setServerEnabled:vi.fn()},mcpManager:{probe:vi.fn()}});
      await vi.waitFor(()=>{expect(slots.entries('connectors.custom')).toHaveLength(1);});
      const [entry]=slots.entries('connectors.custom');
      const [action]=slots.entries('connectors.actions');
      record.section=shape(entry);record.action=shape(action);
      const face=entry.inject();
      record.shared=action.inject()===face;
      record.early=[...steps];
      face.ensure();
      await vi.waitFor(()=>{expect(face.hooks.customServers.getSnapshot()).toMatchObject({status:'ready',revision:'r1'});});
      record.opened=[...steps];
      await fiber.dispose();
      record.after=[slots.entries('connectors.custom').length,slots.entries('connectors.actions').length];
      record.steps=steps;
      await ctx.fiber.dispose();
      results.push([label,record]);
    }
    expect(results[0][1].steps).toEqual(['stream opened','stream closed','remote unmounted']);
    expect(results[1][1]).toEqual(results[0][1]);
  });
});
