// Parity: original client-ui-read-aloud components (React) vs the Svelte port in app/src/experimental/client-ui-read-aloud.
// Replays the original package's components.client.spec.tsx interactions (message control phases and visibility, the
// Session notice toast and exit, the bundle details with voice choice, audition and failures).
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both,click,fixed,observe,run,store,translator} from './experimental-ui-kit.js';
import {choose,pointer,settle,stubBrowserApis,withValues} from './client-ui-voice-input-helpers.js';
import {ReadAloudAction as OriginalAction} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-read-aloud/src/client/ReadAloudAction.tsx';
import {ReadAloudNotice as OriginalNotice} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-read-aloud/src/client/ReadAloudNotice.tsx';
import {ReadAloudSettings as OriginalSettings} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-read-aloud/src/client/ReadAloudSettings.tsx';
import {ReadControl as OriginalControl} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-read-aloud/src/client/ReadControl.tsx';
import {zh} from '../../../app/src/client-modules/packages/experimental/client-ui-read-aloud/src/client/locales.js';
import ReadAloudAction from '../../../app/src/experimental/client-ui-read-aloud/ReadAloudAction.svelte';
import ReadAloudNotice from '../../../app/src/experimental/client-ui-read-aloud/ReadAloudNotice.svelte';
import ReadAloudSettings from '../../../app/src/experimental/client-ui-read-aloud/ReadAloudSettings.svelte';
import ReadControl from '../../../app/src/experimental/client-ui-read-aloud/ReadControl.svelte';

const t=translator(zh);
beforeEach(()=>{stubBrowserApis(vi);});
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();vi.unstubAllGlobals();});
// Exact comparison: no whitespace, id or value normalization beyond the kit's own snapshot rules.
const same=([expected,actual])=>expect(actual).toEqual(expected);

const sessionId='s1',messageId='m1',mine={sessionId,messageId};
const IDLE={reading:null,notice:null,sample:null,sampleNotice:null};
const SYNTHESIS={voices:['stella','tide','custom'],voice:'stella',sampleRate:24000};

for(const phase of [undefined,'loading','playing']) for(const disabled of [undefined,true])
  it(`ReadControl ${phase} disabled=${disabled}`,async()=>{
    const props=(_f,log)=>({phase,idleLabel:'Read',busyLabel:'Stop',disabled,onToggle:()=>log.push('toggle')});
    same(await both(OriginalControl,ReadControl,props,[
      ['hover',pointer('button','pointerenter')],['click',click('button')],['leave',pointer('button','pointerleave')],
    ]));
  });

it('ReadAloudAction follows reading phases, availability and access',async()=>{
  let reader,status;
  const props=(framework,log,React)=>(reader=store(IDLE),status=store({state:'ready',synthesis:SYNTHESIS}),{
    sessionId,messageId,t,toggle:id=>log.push(['toggle',id]),useAccess:()=>true,
    useReader:observe(reader,framework,React),useReadAloudStatus:observe(status,framework,React)});
  const read=state=>async({dispatch})=>dispatch(()=>reader.set(state));
  const report=state=>async({dispatch})=>dispatch(()=>status.set({state,synthesis:SYNTHESIS}));
  const result=await both(OriginalAction,ReadAloudAction,props,[
    ['click',click('button')],
    ['loading',read({...IDLE,reading:{...mine,phase:'loading'}})],
    ['playing',read({...IDLE,reading:{...mine,phase:'playing'}})],
    ['other message',read({...IDLE,reading:{sessionId,messageId:'m2',phase:'playing'}})],
    ['other session',read({...IDLE,reading:{sessionId:'s2',messageId,phase:'playing'}})],
    ['sign-in-required',report('sign-in-required')],['unavailable',report('unavailable')],
    ['reading while unavailable',read({...IDLE,reading:{...mine,phase:'playing'}})],
  ]);
  same(result);
  expect(result[0][1].log).toEqual([['toggle','m1']]);
  same(await both(OriginalAction,ReadAloudAction,(framework,_log,React)=>({sessionId,messageId,t,toggle:()=>{},useAccess:()=>false,
    useReader:fixed(IDLE),useReadAloudStatus:fixed({state:'ready',synthesis:SYNTHESIS})})));
});

it('ReadAloudNotice shows the Session notice as a toast anchored to the composer card and leaves on unmount',async()=>{
  let reader;
  const props=(framework,log,React)=>(reader=store(IDLE),{sessionId,t,useReader:observe(reader,framework,React),
    leave:()=>log.push('leave'),dismissNotice:seq=>log.push(['dismiss',seq])});
  const result=await both(OriginalNotice,ReadAloudNotice,props,[
    ['notice',async({dispatch})=>dispatch(()=>reader.set({...IDLE,notice:{sessionId,seq:1,kind:'sign-in-required'}}))],
    ['other session',async({dispatch})=>dispatch(()=>reader.set({...IDLE,notice:{sessionId:'s2',seq:2,kind:'service-unavailable'}}))],
    ['next notice',async({dispatch})=>dispatch(()=>reader.set({...IDLE,notice:{sessionId,seq:3,kind:'service-unavailable'}}))],
  ]);
  same(result);
  expect(result[0].at(-1).portals.length+result[0].at(-1).root.length).toBeGreaterThan(1);
  const leaves=[];
  for(const framework of ['react','svelte']) {
    const log=await run(framework,framework==='react'?OriginalNotice:ReadAloudNotice,(f,l,React)=>({sessionId,t,
      useReader:fixed(IDLE),leave:()=>leaves.push(framework),dismissNotice:()=>{}}));
    void log;
  }
  expect(leaves).toEqual(['react','svelte']);
});

it('ReadAloudNotice dismisses after its six-second hold',async()=>{
  vi.useFakeTimers();
  const dismissed={};
  for(const framework of ['react','svelte']) {
    dismissed[framework]=[];
    await run(framework,framework==='react'?OriginalNotice:ReadAloudNotice,()=>({sessionId,t,leave:()=>{},
      useReader:fixed({...IDLE,notice:{sessionId,seq:7,kind:'sign-in-required'}}),dismissNotice:seq=>dismissed[framework].push(seq)}),[
      ['5s',async({dispatch})=>dispatch(()=>vi.advanceTimersByTime(5000))],
      ['10s',async({dispatch})=>dispatch(()=>vi.advanceTimersByTime(5000))],
    ]);
  }
  expect(dismissed.svelte).toEqual(dismissed.react);
  expect(dismissed.react).toEqual([7]);
});

for(const [label,initialStatus,signIn] of [
  ['ready',{state:'ready',synthesis:SYNTHESIS},true],
  ['sign-in required with entry',{state:'sign-in-required',synthesis:SYNTHESIS},true],
  ['sign-in required without entry',{state:'sign-in-required'},false],
  ['unavailable',{state:'unavailable'},true],
]) it(`ReadAloudSettings ${label}: voice choice, audition and failures`,async()=>{
  let reader,status,refuse=false;
  const props=(framework,log,React)=>(reader=store(IDLE),status=store(initialStatus),refuse=false,{t,
    useReadAloudStatus:observe(status,framework,React),useReader:observe(reader,framework,React),
    useAccountSignIn:observe(store(signIn),framework,React),signIn:()=>log.push('signIn'),
    configure:async voice=>{log.push(['configure',voice]);if(refuse) throw new Error('refused');},
    toggleSample:sample=>log.push(['toggleSample',sample]),stopSample:()=>log.push('stopSample'),
    dismissSampleNotice:seq=>log.push(['dismissSample',seq])});
  const result=await both(OriginalSettings,ReadAloudSettings,props,withValues([
    ['buttons',async api=>{for(const button of api.queryAll('button')) api.dispatch(()=>button.click());}],
    ['choose',async api=>{if(api.query('select')) await choose('select','tide')(api);}],['saved',settle()],
    ['refuse',async api=>{refuse=true;if(api.query('select')) await choose('select','custom')(api);}],['refused',settle()],
    ['sample loading',async({dispatch})=>dispatch(()=>reader.set({...IDLE,sample:{phase:'loading'}}))],
    ['sample playing',async({dispatch})=>dispatch(()=>reader.set({...IDLE,sample:{phase:'playing'}}))],
    ['credential notice',async({dispatch})=>dispatch(()=>reader.set({...IDLE,sampleNotice:{seq:1,kind:'quota-exceeded'}}))],
    ['service notice',async({dispatch})=>dispatch(()=>reader.set({...IDLE,sampleNotice:{seq:2,kind:'service-unavailable'}}))],
    ['voice changed',async({dispatch})=>dispatch(()=>status.set({...initialStatus,synthesis:initialStatus.synthesis&&{...SYNTHESIS,voice:'tide'}}))],
  ]));
  same(result);
});

it('ReadAloudSettings stops the audition when it leaves',async()=>{
  const stops=[];
  for(const framework of ['react','svelte'])
    await run(framework,framework==='react'?OriginalSettings:ReadAloudSettings,(f,l,React)=>({t,useReadAloudStatus:fixed({state:'ready',synthesis:SYNTHESIS}),
      useReader:fixed(IDLE),useAccountSignIn:fixed(false),signIn(){},configure:async()=>{},toggleSample(){},stopSample:()=>stops.push(framework),dismissSampleNotice(){}}));
  expect(stops).toEqual(['react','svelte']);
});
