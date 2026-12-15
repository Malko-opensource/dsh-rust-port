// Parity: original client-ui-sidechat views (React) vs the Svelte port in app/src/experimental/client-ui-sidechat.
// Replays the original package's views.client.spec.tsx cases that render without a live slot host.
import {afterEach,expect,it,vi} from 'vitest';
import {both,fixed,observe,store,translator} from './experimental-ui-kit.js';
import * as original from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-sidechat/src/client/views.tsx';
import {en} from '../../../app/src/client-modules/packages/experimental/client-ui-sidechat/src/client/locales.js';
import SidechatTab from '../../../app/src/experimental/client-ui-sidechat/SidechatTab.svelte';
import SidechatTitle from '../../../app/src/experimental/client-ui-sidechat/SidechatTitle.svelte';
import SidechatToast from '../../../app/src/experimental/client-ui-sidechat/SidechatToast.svelte';
import SessionProbe from './sidechat-session-probe.svelte';
import ChildProbe from './sidechat-child-probe.svelte';
import {boundRenderSlot} from '../../../app/src/slot-dispatch.js';
import {slotEnvironment} from '../../../app/src/slot-elements.js';
import {SidechatControl} from '../../../app/src/experimental/client-ui-sidechat/control.js';

const t=translator(en);
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();});

for(const status of ['loading','failed']) it(`SidechatTab ${status} feedback`,async()=>{
  const props=()=>({t,useTabInfo:()=>({tab:{contentId:'resource'}}),useResource:()=>({status,value:undefined}),
    SessionProvider:()=>null,renderSlot:()=>null});
  const [expected,actual]=await both(original.SidechatTab,SidechatTab,props);
  expect(actual).toEqual(expected);
  expect(expected[0].root[0].children[0].attributes.role).toBe(status==='failed'?'alert':'status');
});

// Positive path: a live resource binds the retained child session around the embedded conversation slot.
it('SidechatTab binds a live child session around the sidechat.conversation slot',async()=>{
  const reference={id:'child'};
  const sessions={React:[],Svelte:[]};
  const props=(framework,log,React)=>{
    const base={t,useTabInfo:()=>({tab:{contentId:'resource'}}),useResource:()=>({status:'live',value:reference})};
    if(framework==='react') return {...base,
      SessionProvider:({session,children})=>{sessions.React.push(session);return React.createElement('section',{'data-session':session.id},children);},
      renderSlot:(name,owner)=>{log.push(['renderSlot',name,owner]);// The original slot renderer's occupant anchor (ui-renderer scoped-slots.tsx), as the product outlet emits it.
        return React.createElement('div',{'data-plugin':'test-occupant','data-slot':name,style:{display:'contents'}},
          React.createElement('b',null,'Child conversation'));}};
    const fixture=slotFixture();
    const render=boundRenderSlot(fixture.host,fixture.entry);
    return {...base,
      SessionProvider:(anchor,p)=>SessionProbe(anchor,{...p,onSession:session=>sessions.Svelte.push(session)}),
      renderSlot:(name,owner,opts)=>{log.push(['renderSlot',name,owner]);return render(name,owner,opts);}};
  };
  let fixture;
  function slotFixture(){
    const specs=new Map([['sidechat.conversation',{kind:'single',scope:'session'}]]);
    const occupant={module:'test-occupant',options:{id:'occupant'},component:ChildProbe};
    const standard={props:{},hooks:{},keyedHooks:{}};
    const host={root:{getSnapshot:()=>standard,subscribe:()=>()=>{}},storeOf:()=>undefined,specOf:key=>specs.get(key),
      getVersion:()=>0,isLive:()=>true,entriesOf:()=>[occupant],entriesOfSlot:()=>[occupant],subscribe:()=>()=>{}};
    return fixture={host,binding:{...standard,key:'sidechat-session'},
      entry:{module:'@deepseek-ai/dsh-client-ui-sidechat',children:{'sidechat.conversation':{kind:'single',scope:'session'}}}};
  }
  const [expected,actual]=await both(original.SidechatTab,SidechatTab,props,[],
    {svelte:{context:()=>new Map([[slotEnvironment,{host:fixture.host,binding:fixture.binding}]])}});
  expect(actual).toEqual(expected);
  expect(JSON.stringify(expected[0].root)).toContain('Child conversation');
  expect(expected[0].log).toEqual([['renderSlot','sidechat.conversation',{}]]);
  expect(sessions.React.at(-1)).toBe(reference);
  expect(sessions.Svelte.at(-1)).toBe(reference);
});

for(const [address,byId] of [['dsh-resource://sidechat/session/child',{child:{displayTitle:'Live title'}}],
  ['dsh-resource://sidechat/session/child',{}],['https://example.test',{}]])
  it(`SidechatTitle ${address} ${JSON.stringify(byId)}`,async()=>{
    let sessions;
    const props=(framework,_log,React)=>(sessions=store({byId}),{t,useTabInfo:()=>({tab:{contentId:address,title:'Stored title'}}),
      useSessions:observe(sessions,framework,React)});
    const [expected,actual]=await both(original.SidechatTitle,SidechatTitle,props,[
      ['rename',async({dispatch})=>dispatch(()=>sessions.set({byId:{child:{displayTitle:'Renamed'}}}))],
    ]);
    expect(actual).toEqual(expected);
  });

it('SidechatToast is absent without a notice and shows the localized text; a new serial restarts it',async()=>{
  let notice;
  const props=(framework,log,React)=>(notice=store(null),{t,dismiss:()=>log.push('dismiss'),useNotice:observe(notice,framework,React)});
  const [expected,actual]=await both(original.SidechatToast,SidechatToast,props,[
    ['failed',async({dispatch})=>dispatch(()=>notice.set({serial:1,key:'createFailed'}))],
    ['noTurn',async({dispatch})=>dispatch(()=>notice.set({serial:2,key:'noTurn'}))],
    ['cleared',async({dispatch})=>dispatch(()=>notice.set(null))],
  ]);
  expect(expected[0].root).toEqual([]);
  expect(expected[1].portals.length+expected[1].root.length).toBeGreaterThan(0);
  expect(actual).toEqual(expected);
});

it('SidechatToast dismisses after the hold and fade',async()=>{
  vi.useFakeTimers();
  const dismiss=vi.fn();
  const props=()=>({t,dismiss,useNotice:fixed({serial:1,key:'createFailed'})});
  const {run}=await import('./experimental-ui-kit.js');
  await run('svelte',SidechatToast,props,[['wait',async()=>{vi.advanceTimersByTime(4000);}]]);
  expect(dismiss).toHaveBeenCalledTimes(1);
});

it('SidechatControl replays the original control cases: subagent source, refusal, failure and created child',async()=>{
  const opened=[],errors=[];
  const make=(fork,origin)=>new SidechatControl({
    sidebarRight:{mounted:{getSnapshot:()=>'main'},openResourceIn:(main,address)=>opened.push([main,address])},
    sessions:{list:{getSnapshot:()=>({byId:{s:{origin}}})},fork},
    logger:{warn:()=>{},error:(...args)=>errors.push(args[0])},
  });
  const sub=make(async()=>{},'subagent');sub.fork('s');
  expect(sub.notice.getSnapshot()).toEqual({serial:1,key:'subagentSource'});
  const refusal=Object.assign(new Error('x'),{name:'SessionForkError',rpcError:{code:'session/fork-unavailable'}});
  const refused=make(async()=>{throw refusal;});refused.fork('s');await new Promise(r=>setTimeout(r));
  expect(refused.notice.getSnapshot()).toEqual({serial:1,key:'noTurn'});
  const failed=make(async()=>{throw new Error('boom');});failed.fork('s');await new Promise(r=>setTimeout(r));
  expect(failed.notice.getSnapshot()).toEqual({serial:1,key:'createFailed'});
  const created=make(async({onCreated})=>{onCreated('child');throw new Error('rename');});created.fork('s');await new Promise(r=>setTimeout(r));
  expect(created.notice.getSnapshot()).toBe(null);
  expect(opened).toEqual([['main','dsh-resource://sidechat/session/child']]);
  expect(errors).toEqual(['Side conversation creation failed','Side conversation setup failed after creation']);
});
