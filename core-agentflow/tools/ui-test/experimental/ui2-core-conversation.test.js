// ui2-core step 1: parity of the `conversation.content` Factory body. The ORIGINAL React ConversationContent
// (packages/client/ui-conversation/src/client/skeleton/ConversationContent.tsx @ 841f76d) and the port
// (app/src/composer/ConversationContent.svelte) get the same Factory props: Session / input / status / sessions /
// workspaces / composer-block sources, the same locale seat, and child slots with probe occupants (ui2-core-kit.js:
// the product dispatcher on the Svelte side, its DOM on the React side). `views` is the Factory's own default
// (ConversationSessionView over `conversation.session`); `widthControls` is a probe showing what it receives. The
// seat's ResizeObserver is recorded and fired, so the published CSS lengths are compared too.
import {afterEach,beforeEach,expect,it} from 'vitest';
import {both,click,observe,store,translator} from './experimental-ui-kit.js';
import {slotFixture,recordResizeObservers} from './ui2-core-kit.js';
import WidthProbe from './ui2-core-width-probe.svelte';
import {ConversationContent as Original} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/ui-conversation/src/client/skeleton/ConversationContent.tsx';
import ConversationContent from '../../../app/src/composer/ConversationContent.svelte';
import {en} from '../../../app/src/ported/packages/client/ui-conversation/src/client/locales.ts';

const MODULE='@deepseek-ai/dsh-client-ui-conversation';
const CHILDREN={
  'conversation.session':{kind:'single',scope:'session'},
  'conversation.composer':{kind:'chain',scope:'session'},
  'conversation.composer.bar':{kind:'single',scope:'session-maybe'},
  'conversation.input.dock':{kind:'list',scope:'session'},
  'conversation.hero.frame':{kind:'hoc',scope:'root'},
  'conversation.hero.brand.mark':{kind:'single',scope:'root'},
  'conversation.hero.workspace':{kind:'single',scope:'root'},
  'conversation.hero.agentPreset':{kind:'single',scope:'session-maybe'},
  'conversation.hero.options':{kind:'list',scope:'session'},
};
const t=translator(en);
let resize;
beforeEach(()=>{resize=recordResizeObservers();});
afterEach(()=>{resize.restore();document.body.replaceChildren();});

function scenario({noSession=false,phase='active',hero=false,variant='main',headline,workspaces,cwd='/work/alpha',
  input={draft:'',queue:[]},block,brand=false}={}) {
  const sessionId=noSession?undefined:'s1';
  // Fresh sources for each framework's run; steps reach the current run's through `stores`.
  const stores={};
  const fresh=()=>Object.assign(stores,{
    session:store(sessionId===undefined?undefined:{sessionId,running:false}),
    input:store(input),
    status:store(new Map()),
    sessions:store({byId:sessionId===undefined?{}:{[sessionId]:{cwd}}}),
    workspaces:store(workspaces ?? {items:[],phase:'loading'}),
    block:store(block),
  });
  const fixture=slotFixture(MODULE,CHILDREN,{
    'conversation.session':[{label:'session'}],
    'conversation.composer':[{label:'takeover',keys:['sessionId','matched'],select:({pendingInteraction})=>pendingInteraction ?? null}],
    'conversation.composer.bar':[{label:'bar',keys:['variant','occurrence','disabled','placeholder','workspacePickerOpen','blocked']}],
    'conversation.input.dock':[{label:'queue',keys:['input']},{label:'mods'}],
    'conversation.hero.workspace':[{label:'workspace',keys:['open','selectedId']}],
    'conversation.hero.agentPreset':[{label:'preset'}],
    'conversation.hero.options':[{label:'options'}],
    ...(brand?{'conversation.hero.brand.mark':[{label:'brand',keys:['size']}]}:{}),
  });
  const props=(framework,log,React)=>{
    fresh();
    const kit=framework==='react'?fixture.react(React):fixture.svelte();
    let useFactorySlot;
    if(framework==='react') {
      const locals=new Map();
      useFactorySlot=(name,Fallback)=>{
        if(!locals.has(name)) locals.set(name,name==='views'
          ? props=>React.createElement(Fallback,{...props,renderSlot:kit.renderSlot})
          : ({container,phase})=>React.createElement('s',{'data-width-controls':'','data-phase':phase,'data-container':container?.tagName ?? ''}));
        return locals.get(name);
      };
    } else {
      useFactorySlot=(name,Fallback)=>name==='views'?(anchor,props)=>Fallback(anchor,{...props,renderSlot:kit.renderSlot}):WidthProbe;
    }
    return {sessionId,phase,hero,variant,headline,t,...kit,useFactorySlot,
      useSession:observe(stores.session,framework,React),useInput:observe(stores.input,framework,React),
      useSessionStatus:observe(stores.status,framework,React),useSessions:observe(stores.sessions,framework,React),
      useWorkspaces:observe(stores.workspaces,framework,React),useComposerBlock:observe(stores.block,framework,React),
      moveDraft:()=>{},onWorkspaceSelected:async id=>{log.push(['picked',id]);}};
  };
  return {stores,fixture,props,context:fixture.context()};
}
const run=async(options,steps=[])=>{
  const s=scenario(options);
  const result=await both(Original,ConversationContent,s.props,typeof steps==='function'?steps(s):steps,{svelte:{context:s.context}});
  return {s,result};
};
const same=({result:[expected,actual]})=>expect(actual).toEqual(expected);
const fire=async({dispatch})=>dispatch(()=>resize.fire());

it('renders the active body: views, seat, composer chain fallback, input dock over the zone, the bar and width controls',async()=>{
  const r=await run({},s=>[
    ['resize',fire],
    ['takeover',async({dispatch})=>dispatch(()=>s.stores.status.set(new Map([['s1',{pendingInteraction:'approval'}]])))],
    ['released',async({dispatch})=>dispatch(()=>s.stores.status.set(new Map()))],
    ['no input',async({dispatch})=>dispatch(()=>s.stores.input.set(undefined))],
  ]);
  same(r);
  const text=JSON.stringify(r.result[0]);
  expect(text).toContain('--dsh-composer-height');
  expect(text).toContain('data-chain-overlay-fallback');
  expect(JSON.stringify(r.result[0][2].root)).toContain('"data-entry":"takeover"');
});

it('renders the hero: brand fallback fish, headline, chip from the owning workspace, picker toggling and picking',async()=>{
  const workspaces={items:[{workspaceId:'w1',title:'Alpha',sessionIds:['s1']},{workspaceId:'w2',title:'default-workspace',sessionIds:[]}],phase:'ready'};
  same(await run({phase:'hero',hero:true,workspaces},[
    ['open picker',click('button[aria-haspopup="menu"]')],
    ['close picker',click('button[aria-haspopup="menu"]')],
  ]));
});

it('labels the chip from the Session directory while workspaces load and keeps the default workspace localized',async()=>{
  same(await run({phase:'hero',hero:true,cwd:'/work/beta'}));
  same(await run({phase:'hero',hero:true,workspaces:{items:[{workspaceId:'w2',title:'default-workspace',sessionIds:['s1']}],phase:'ready'}}));
});

it('makes the bar inert with the workspace trigger when the hero has no workspace, and when no Session exists',async()=>{
  same(await run({phase:'hero',hero:true,workspaces:{items:[],phase:'ready'}},[['request',click('button[aria-haspopup="menu"]')]]));
  same(await run({noSession:true,phase:'hero',hero:true}));
});

it('passes a raised composer block with its reason; an occupied brand mark and a custom headline replace the defaults',async()=>{
  same(await run({block:{reason:'Choose a model first'}}));
  same(await run({phase:'hero',hero:true,brand:true,headline:'Ask anything',workspaces:{items:[{workspaceId:'w1',title:'Alpha',sessionIds:['s1']}],phase:'ready'}}));
});

it('embedded occurrences keep the frame out of hero and mark the embedded body',async()=>{
  same(await run({variant:'embedded',phase:'settling',hero:true,workspaces:{items:[{workspaceId:'w1',title:'Alpha',sessionIds:['s1']}],phase:'ready'}},[['resize',fire]]));
});
