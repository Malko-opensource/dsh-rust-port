// Parity of the client-ui-connectors Svelte ports against the original React components.
// Run: npx vitest run --config tools/ui-test/experimental/vitest.config.mjs tools/ui-test/experimental/client-ui-connectors.test.js
import {afterEach,describe,expect,it,vi} from 'vitest';
import {both,childSlots,createSnapshotStore,observe,translator} from './parity.js';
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

// CustomServersSection and ServerDetail need the SegmentedControl primitive, which another agent is porting.
import {existsSync} from 'node:fs';
const segmented=existsSync(new URL('../../../app/src/primitives/SegmentedControl.svelte',import.meta.url).pathname);
describe.skipIf(!segmented)('CustomServersSection',()=>{
  const READY={status:'ready',revision:'r1',servers:[],saving:false,failure:undefined,probes:{}};
  const DOCS={serverName:'docs',transport:'streamable-http',url:'https://docs.example/mcp',headers:{},oauth:{credentialKey:'mcp-client/docs'},startupTimeoutMs:5000};
  const FILES={serverName:'files',transport:'stdio',command:'npx',args:['-y','pkg'],env:{A:'1'}};
  const server=(name,raw,status={state:'on'},inherited=false)=>({id:'mcp-server-'+name,name,raw,inherited,...status});
  const servers=[server('docs',DOCS),server('files',FILES,{state:'off'}),server('broken',undefined,{state:'failed',error:'refused'}),server('inherited',FILES,{state:'on'},true)];
  async function section(state,view,steps=[]) {
    const {createRawSnippet}=await import('svelte');
    let store,next;
    return compare('CustomServersSection','CustomServersSection.tsx',(framework,log,React)=>{
      store=createSnapshotStore({...READY,...state});
      const account=(name,input)=>framework==='react'
        ?React.createElement('div',{'data-account':input.account,'data-presentation':input.presentation})
        :createRawSnippet(()=>({render:()=>`<div data-account="${input.account}" data-presentation="${input.presentation}"></div>`}));
      return {t,view,useCustomServers:observe(store,framework,React),renderFactorySlot:account,
        setView:v=>{log.push(['setView',v]);next=v;},ensure:()=>log.push('ensure'),retry:()=>log.push('retry'),
        save:async(draft,id)=>{log.push(['save',draft,id]);return true;},remove:id=>log.push(['remove',id]),
        setEnabled:(...a)=>log.push(['setEnabled',...a]),probe:n=>log.push(['probe',n]),dismissFailure:()=>log.push('dismiss')};
    },[...steps.map(([l,s])=>[l,c=>s(c,store)]),['follow view',async({update})=>{if(next)update({view:next});}]]);
  }
  it('renders nothing while unavailable',async()=>{await section({status:'unavailable'},{kind:'list'});});
  it('reports errors and an empty list',async()=>{
    await section({status:'error'},{kind:'list'},[['retry',click('[role=alert] button')],
      ['ready',async({dispatch},store)=>dispatch(()=>store.set({...READY}))],
      ['conflict',async({dispatch},store)=>dispatch(()=>store.set({...READY,failure:{kind:'conflict'}}))],
      ['refused',async({dispatch},store)=>dispatch(()=>store.set({...READY,failure:{kind:'refused',message:'nope'}}))],
      ['dismiss',click('[role=alert] button')]]);
  });
  it('lists servers and confirms a local command before switching it on',async()=>{
    await section({servers},{kind:'list'},[
      ['switch docs off',click('[data-custom-server="docs"] [role=switch]')],
      ['switch files on',click('[data-custom-server="files"] [role=switch]')],
      ['acknowledge',async({queryAll,dispatch})=>{const box=queryAll('[role=dialog] [role=checkbox], [role=dialog] input[type=checkbox]')[0];if(box)dispatch(()=>box.click());}],
      ['confirm',clickText('[role=dialog] button',en['stdio.enableConfirm'])],
      ['settings',click('[data-custom-server="docs"] button[aria-label]')],
    ]);
  });
  for(const view of [{kind:'new'},{kind:'server',id:'mcp-server-docs'},{kind:'server',id:'mcp-server-files'},{kind:'server',id:'mcp-server-broken'},{kind:'server',id:'mcp-server-inherited'},{kind:'server',id:'gone'}])
    it('page '+JSON.stringify(view),async()=>{
      await section({servers,probes:{docs:{status:'passed',tools:3}}},view,[
        ['save',clickText('button',en['form.save'])],
        ['probe',async({queryAll,dispatch})=>{const b=queryAll('button').find(n=>n.textContent===en['custom.probe']);if(b)dispatch(()=>b.click());}],
        ['remove',async({queryAll,dispatch})=>{const b=queryAll('button').find(n=>n.textContent===en['custom.remove']);if(b)dispatch(()=>b.click());}],
        ['add arg',async({queryAll,dispatch})=>{const b=queryAll('button').find(n=>n.textContent===en['form.addArg']);if(b)dispatch(()=>b.click());}],
      ]);
    });
});

describe('register.js',()=>{
  it('registers the same slots, dictionaries, effects and Remote mount as the original mount.ts',async()=>{
    const {recordMount}=await import('./parity.js');
    const originalMount=await originals[O+'src/client/mount.ts']();
    // Until the SegmentedControl primitive lands, stand in for the server page so the registration itself is checked.
    if(!segmented) vi.doMock('../../../app/src/experimental/client-ui-connectors/ServerDetail.svelte',()=>({default:function ServerDetail(){}}));
    const portMount=await import('../../../app/src/experimental/client-ui-connectors/register.js');
    expect(portMount.inject).toEqual(originalMount.inject);
    const contribution={package:'@deepseek-ai/dsh-client-ui-connectors',descriptors:[]};
    const expected=await recordMount(ctx=>originalMount.mountConnectors(ctx,contribution));
    const actual=await recordMount(ctx=>portMount.mountConnectors(ctx,contribution,undefined));
    expect(actual).toEqual(expected);
    expect(actual.filter(e=>e[0]==='slots.register').map(e=>e.at(-1))).toEqual(['ConnectorsTab','CustomServersSection','AddServerAction']);
  });
});
