// Parity: original client-ui-voice-input components (React) vs the Svelte port in app/src/experimental/client-ui-voice-input.
// Replays the original package's voice-input, setup-prompt, preparation, microphone-picker and waveform client specs where
// they render without a live slot host. Media APIs jsdom lacks are stubbed identically for both renders.
import {afterEach,beforeEach,expect,it,vi} from 'vitest';
import {both,click,keydown,observe,store,translator} from './experimental-ui-kit.js';
import {act,choose,pointer,settle,stubBrowserApis,withValues} from './client-ui-voice-input-helpers.js';
import {VoiceInput as OriginalVoiceInput} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-voice-input/src/client/VoiceInput.tsx';
import {VoiceSetupDialog as OriginalDialog} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-voice-input/src/client/VoiceSetupDialog.tsx';
import {VoiceSetupPrompt as OriginalPrompt} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-voice-input/src/client/VoiceSetupPrompt.tsx';
import {Waveform as OriginalWaveform} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-voice-input/src/client/Waveform.tsx';
import {MicrophonePicker as OriginalPicker} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-voice-input/src/client/MicrophonePicker.tsx';
import {PreparationCard as OriginalCard,VoicePreparation as OriginalPreparation} from '../../../../dsh-rust-port-checks/original-841f76d/packages/experimental/client-ui-voice-input/src/client/PreparationCard.tsx';
import {zh as commonZh} from '../../../../dsh-rust-port-checks/original-841f76d/packages/client/locale/src/locales/zh.ts';
import {zh} from '../../../app/src/client-modules/packages/experimental/client-ui-voice-input/src/client/locales.js';
import VoiceInput from '../../../app/src/experimental/client-ui-voice-input/VoiceInput.svelte';
import VoiceSetupDialog from '../../../app/src/experimental/client-ui-voice-input/VoiceSetupDialog.svelte';
import VoiceSetupPrompt from '../../../app/src/experimental/client-ui-voice-input/VoiceSetupPrompt.svelte';
import Waveform from '../../../app/src/experimental/client-ui-voice-input/Waveform.svelte';
import MicrophonePicker from '../../../app/src/experimental/client-ui-voice-input/MicrophonePicker.svelte';
import PreparationCard from '../../../app/src/experimental/client-ui-voice-input/PreparationCard.svelte';
import VoicePreparation from '../../../app/src/experimental/client-ui-voice-input/VoicePreparation.svelte';

const t=translator({...commonZh,...zh});
beforeEach(()=>{stubBrowserApis(vi);});
afterEach(()=>{document.body.replaceChildren();vi.useRealTimers();vi.unstubAllGlobals();});
// Exact comparison: no whitespace, id or value normalization beyond the kit's own snapshot rules.
const same=([expected,actual])=>expect(actual).toEqual(expected);
// Snapshots taken mid-way through a promise chain (React's act drains more microtasks than Svelte's flush) are
// transient: compare every record except the named ones, which are followed by a settle step.
const settled=(transient,[expected,actual])=>same([expected,actual].map(records=>records.filter(r=>!transient.includes(r.step))));

const id='sensevoice-local';
const local={id,name:'SenseVoiceSmall',location:'host-local',languages:['auto','zh','en','ja'],preparation:{phase:'ready'}};
const cloudProvider={id:'cloud',name:'Cloud ASR',location:'cloud',languages:['auto','zh','en','ko'],preparation:{phase:'ready'}};
const catalog=(providers=[local],selection={mode:'explicit',providerId:providers[0].id,language:'auto'})=>
  ({providers,selection,maxAudioBytes:100,maxDurationSeconds:120});

/** A fake microphone Recording that logs its calls. */
function fakeCapture(log,options={}) {
  return {
    start:vi.fn(async()=>{log.push('start');if(options.startFailure) throw options.startFailure;}),
    stop:vi.fn(async()=>{log.push('stop');return options.audio??new Uint8Array(48);}),
    preview:vi.fn(async()=>{log.push('preview');if(options.previewFailure) throw options.previewFailure;}),
    deviceInfo:()=>options.deviceInfo,
    amplitude:()=>0,
    dispose:vi.fn(async()=>{log.push('dispose');}),
  };
}

// ---- VoiceInput ----------------------------------------------------------------------------------------------------
let readiness;
function voiceProps(options={}) {
  return (framework,log,React)=>{
    readiness=store({connected:options.connected??true,error:null,catalog:options.catalog===undefined?catalog():options.catalog});
    const results=[...(options.results??[])];
    return {
      sessionId:'one',locked:options.locked??false,t,
      onActiveChange:value=>log.push(['active',value]),
      inputActions:{captureInsertion:()=>({start:3,end:3,draftRev:1}),
        insertText:(text,span)=>{log.push(['insert',text,span]);return options.insert?options.insert(log):true;}},
      createRecording:()=>fakeCapture(log,options.capture),
      transcribe:async(request)=>{log.push(['transcribe',request.providerId,request.language]);
        return results.shift()??{ok:true,value:{text:'检查 TypeScript 类型',audioSeconds:2,inferenceSeconds:0.4}};},
      openSettings:()=>log.push('openSettings'),signIn:()=>log.push('signIn'),
      configure:async patch=>{log.push(['configure',patch]);},
      useSpeechReadiness:observe(readiness,framework,React),
      usePluginNavigation:observe(store(options.navigable??true),framework,React),
      useAccountSignIn:observe(store(options.signIn??false),framework,React),
    };
  };
}
const startButton=`button[aria-label="${zh.start}"]`;

it('VoiceInput records, shows measured audio, and stops to insert the transcript',async()=>{
  const result=await both(OriginalVoiceInput,VoiceInput,voiceProps(),[
    ['hover',pointer(query=>query(startButton).parentElement,'pointerenter')],
    ['start',click(startButton)],['started',settle()],
    ['stop',click(`button[aria-label="${zh.stop}"]`)],['inserted',settle()],
  ]);
  same(result);
  expect(result[0][1].portals[0].attributes.role).toBe('tooltip');
  expect(result[0].at(-1).log).toContainEqual(['insert','检查 TypeScript 类型',{start:3,end:3,draftRev:1}]);
  expect(result[0].at(-1).log.at(-1)).toEqual(['active',false]);
});

for(const how of ['cancel','escape','blur','hidden']) it(`VoiceInput releases a recording without transcription on ${how}`,async()=>{
  const step=how==='cancel'?click(`button[aria-label="${zh.cancel}"]`):how==='escape'?act(()=>document.dispatchEvent(new KeyboardEvent('keydown',{key:'Escape',bubbles:true,cancelable:true})))
    :how==='blur'?act(()=>window.dispatchEvent(new Event('blur')))
      :act(()=>{Object.defineProperty(document,'hidden',{configurable:true,value:true});
        try{document.dispatchEvent(new Event('visibilitychange'));}finally{delete document.hidden;}});
  same(await both(OriginalVoiceInput,VoiceInput,voiceProps(),[
    ['start',click(startButton)],['started',settle()],[how,step],['released',settle()],
  ]));
});

it('VoiceInput keeps conflicting text for explicit insertion and discards it',async()=>{
  let inserts=0;
  same(await both(OriginalVoiceInput,VoiceInput,voiceProps({insert:()=>(++inserts)%3===0}),[
    ['start',click(startButton)],['started',settle()],['stop',click(`button[aria-label="${zh.stop}"]`)],['conflict',settle()],
    ['insert again',async api=>{api.dispatch(()=>[...api.queryAll('button')].find(b=>b.textContent===zh.insert).click());}],
    ['insert third',async api=>{api.dispatch(()=>[...api.queryAll('button')].find(b=>b.textContent===zh.insert)?.click());}],
    ['settled',settle()],
  ]));
});

it('VoiceInput keeps empty speech, service and classified failures inside the toolbar with recovery actions',async()=>{
  const failure=code=>({ok:false,error:{code:'speech/transcription-failed',message:'x',details:{code}}});
  const props=voiceProps({catalog:catalog([cloudProvider,local],{mode:'explicit',providerId:'cloud',language:'auto'}),signIn:true,
    results:[{ok:true,value:{text:'',audioSeconds:1,inferenceSeconds:0.1}},{ok:false,error:{code:'gateway/internal',message:'offline',details:{}}},
      failure('sign-in-required'),failure('quota-exceeded')]});
  const retry=click(`button[aria-label="${zh.retryRecording}"]`),stop=click(`button[aria-label="${zh.stop}"]`);
  same(await both(OriginalVoiceInput,VoiceInput,props,[
    ['start',click(startButton)],['started',settle()],['stop',stop],['empty',settle()],
    ['retry',retry],['r1',settle()],['stop2',stop],['offline',settle()],
    ['retry2',retry],['r2',settle()],['stop3',stop],['signin',settle()],
    ['sign in',async api=>{api.dispatch(()=>[...api.queryAll('button')].find(b=>b.textContent===zh.signIn).click());}],
    ['start4',click(startButton)],['r4',settle()],['stop4',stop],['quota',settle()],
    ['use local',async api=>{api.dispatch(()=>[...api.queryAll('button')].find(b=>b.textContent===zh.useLocal).click());}],['switched',settle()],
  ]));
});

it('VoiceInput shows too-large audio and start failures; locked disables the trigger',async()=>{
  same(await both(OriginalVoiceInput,VoiceInput,voiceProps({capture:{audio:new Uint8Array(500)}}),[
    ['start',click(startButton)],['started',settle()],['stop',click(`button[aria-label="${zh.stop}"]`)],['large',settle()],
  ]));
  settled(['start'],await both(OriginalVoiceInput,VoiceInput,voiceProps({capture:{startFailure:new Error('denied')}}),[
    ['start',click(startButton)],['failed',settle()],
  ]));
  same(await both(OriginalVoiceInput,VoiceInput,voiceProps({locked:true}),[['click',click(startButton)],['after',settle()]]));
});

for(const [label,options] of [
  ['unprepared local',{catalog:catalog([{...local,preparation:{phase:'unprepared'}}])}],
  ['cloud sign-in with local',{catalog:catalog([{...cloudProvider,preparation:{phase:'unavailable',reason:'sign-in-required'}},local],
    {mode:'explicit',providerId:'cloud',language:'auto'}),signIn:true}],
  ['disconnected',{connected:false}],
  ['no navigation',{catalog:catalog([{...local,preparation:{phase:'unprepared'}}]),navigable:false}],
]) it(`VoiceInput setup dialog: ${label}`,async()=>{
  const trigger=`button[aria-label="${zh['setupPrompt.trigger']}"]`;
  same(await both(OriginalVoiceInput,VoiceInput,voiceProps(options),[
    ['open',click(trigger)],['opened',settle(2)],
    ['primary',async api=>{api.dispatch(()=>{const footer=[...api.queryAll('[role="dialog"] button')];footer.at(-1)?.click();});}],
    ['after',settle()],
  ]));
});

it('VoiceInput discards a late transcription after switching Sessions',async()=>{
  let resolve;
  const props=(framework,log,React)=>({...voiceProps()(framework,log,React),
    transcribe:()=>new Promise(r=>{resolve=r;})});
  same(await both(OriginalVoiceInput,VoiceInput,props,[
    ['start',click(startButton)],['started',settle()],['stop',click(`button[aria-label="${zh.stop}"]`)],['pending',settle()],
    ['switch',async({update})=>{update({sessionId:'two'});}],
    ['late',async()=>{resolve({ok:true,value:{text:'late',audioSeconds:1,inferenceSeconds:0.1}});}],['settled',settle()],
  ]));
});

// ---- VoiceSetupDialog / VoiceSetupPrompt / Waveform ---------------------------------------------------------------
for(const kind of ['install','install-or-sign-in','sign-in','unavailable'])
  for(const callbacks of [{},{details:true},{details:true,signIn:true},{signIn:true,useLocal:true}])
    it(`VoiceSetupDialog ${kind} ${JSON.stringify(callbacks)}`,async()=>{
      const props=(_framework,log)=>({open:true,kind,t,onDismiss:()=>log.push('dismiss'),
        onOpenDetails:callbacks.details?()=>log.push('details'):undefined,
        onSignIn:callbacks.signIn?()=>log.push('signIn'):undefined,onUseLocal:callbacks.useLocal?()=>log.push('local'):undefined});
      const clickAll=async api=>{for(const button of api.queryAll('[role="dialog"] button')) api.dispatch(()=>button.click());};
      same(await both(OriginalDialog,VoiceSetupDialog,props,[['click every button',clickAll]]));
    });

it('VoiceSetupPrompt waits for inspection, offers installation, and dismisses for ready resources',async()=>{
  let state;
  const props=(framework,log,React)=>(state=store({catalog:null,connected:false,error:null}),{t,packageName:'voice-bundle',
    onDismiss:()=>log.push('dismiss'),onOpenDetails:()=>log.push('details'),signIn:()=>log.push('signIn'),
    useSpeechReadiness:observe(state,framework,React),useAccountSignIn:observe(store(true),framework,React)});
  const publish=(preparation,location='host-local',mode='explicit')=>async({dispatch})=>dispatch(()=>state.set({connected:true,error:null,
    catalog:{selection:{mode,providerId:'local',language:'auto'},maxAudioBytes:1000,maxDurationSeconds:120,
      providers:[{id:'local',name:'SenseVoice',location,languages:['auto'],preparation},
        ...(mode==='auto'?[{id:'c',name:'C',location:'cloud',languages:['auto'],preparation:{phase:'unavailable',reason:'sign-in-required'}}]:[])]}}));
  same(await both(OriginalPrompt,VoiceSetupPrompt,props,[
    ['checking',publish({phase:'checking',step:'check',startedAt:0})],
    ['unprepared',publish({phase:'unprepared'})],
    ['open',click(`[role="dialog"] [data-modal-autofocus]`)],
    ['choice',publish({phase:'unprepared'},'host-local','auto')],
    ['sign in',async api=>{api.dispatch(()=>[...api.queryAll('[role="dialog"] button')].find(b=>b.textContent===zh.signIn).click());}],
    ['ready',publish({phase:'ready'})],
    ['cloud',publish({phase:'unprepared'},'cloud')],
  ]));
});

it('Waveform renders the dotted baseline with its label',async()=>{
  same(await both(OriginalWaveform,Waveform,()=>({recording:undefined,label:zh.recording})));
});

// ---- PreparationCard / VoicePreparation / MicrophonePicker ----------------------------------------------------------
const steps=[{kind:'check',status:'complete'},{kind:'model',status:'complete'},{kind:'vad',status:'complete'},
  {kind:'verify',status:'running',startedAt:0},{kind:'load',status:'pending'}];
const cardProps=(preparation,extra={})=>(_framework,log)=>({provider:{id:'local',name:'SenseVoiceSmall',location:'host-local',
  languages:['auto'],preparation,...extra.provider},connected:extra.connected??true,t,
  prepare:async(...args)=>{log.push(['prepare',...args]);if(extra.fail) throw new Error('offline');},
  cancelPreparation:async(...args)=>{log.push(['cancel',...args]);},signIn:extra.signIn?()=>log.push('signIn'):undefined});
const toggle=async api=>{api.dispatch(()=>api.query('[data-disclosure-row]').click());};
const buttons=async api=>{for(const button of api.queryAll('section button:not([data-disclosure-row] button)')) api.dispatch(()=>button.click());};

for(const [label,preparation,extra] of [
  ['checking with steps',{phase:'checking',step:'verify',startedAt:0,steps}],
  ['downloading with total',{phase:'downloading',step:'model',resource:'model.pt',completedBytes:638_000_000,totalBytes:936_000_000,
    steps:steps.map(step=>({...step,status:step.kind==='model'?'running':step.kind==='verify'?'complete':step.status}))}],
  ['downloading unknown, disconnected',{phase:'downloading',resource:'model.pt',completedBytes:638_000_000},{connected:false}],
  ['unprepared with estimate and sources',{phase:'unprepared',steps:steps.map(step=>({kind:step.kind,status:'pending'}))},
    {provider:{setupEstimate:{recommendedDiskBytes:2_000_000_000,expectedMemoryBytes:1_000_000_000,minimumMinutes:2,maximumMinutes:10},
      downloadSources:['https://huggingface.co','https://hf-mirror.com','https://example.test']}}],
  ['failed download',{phase:'failed',message:'network',download:{reason:'http',resource:'model.pt',status:503,source:'https://huggingface.co',code:'E1'},
    steps:[{kind:'model',status:'failed'}]},{fail:true,provider:{downloadSources:['https://hf-mirror.com']}}],
  ['failed plain',{phase:'failed',message:'cache unreadable'}],
  ['unavailable sign-in',{phase:'unavailable',reason:'sign-in-required'},{signIn:true,provider:{location:'cloud'}}],
  ['ready cloud',{phase:'ready'},{provider:{location:'cloud'}}],
  ['waking',{phase:'waking',startedAt:0}],
]) it(`PreparationCard ${label}`,async()=>{
  vi.useFakeTimers({toFake:['Date']});vi.setSystemTime(5000);
  same(await both(OriginalCard,PreparationCard,cardProps(preparation,extra),withValues([
    ['expand',toggle],['press buttons',buttons],['settled',settle(2)],
    ['source',async api=>{const select=api.query('section select');if(select&&!select.disabled) await choose('section select','https://example.test')(api);}],
    ['collapse',toggle],
  ])));
});

const preparationProps=(cat,extra={})=>(framework,log,React)=>{
  readiness=store({connected:true,error:extra.error??null,catalog:cat});
  return {t,useSpeechReadiness:observe(readiness,framework,React),useAccountSignIn:observe(store(true),framework,React),
    signIn:()=>log.push('signIn'),configure:async patch=>{log.push(['configure',patch]);if(extra.fail) throw new Error('denied');},
    prepare:async()=>{},cancelPreparation:async()=>{},createRecording:()=>fakeCapture(log),
    useMicrophoneDevice:observe(store({id:'',label:''}),framework,React),selectMicrophone:device=>log.push(['select',device])};
};
for(const [label,cat,extra] of [
  ['loading',null,{error:'offline'}],
  ['explicit local with fallback language',catalog([local,cloudProvider],{mode:'explicit',providerId:id,language:'ko'})],
  ['automatic with cloud billing',catalog([local,cloudProvider],{mode:'auto',providerId:id,language:'auto'}),{fail:true}],
]) it(`VoicePreparation ${label}`,async()=>{
  vi.stubGlobal('navigator',{userAgent:'jsdom',mediaDevices:{enumerateDevices:async()=>[{kind:'audioinput',deviceId:'default',groupId:'g',label:'Default'},
    {kind:'audioinput',deviceId:'mic-1',groupId:'g',label:'USB Mic'}],addEventListener(){},removeEventListener(){}}});
  settled(['render'],await both(OriginalPreparation,VoicePreparation,preparationProps(cat,extra),withValues([
    ['devices',settle()],
    ['provider',async api=>{const select=api.queryAll('select')[1];if(select) await choose('label:nth-of-type(1) select','cloud')(api);}],
    ['language',async api=>{if(api.queryAll('select')[2]) await choose('label:nth-of-type(2) select','en')(api);}],
    ['saved',settle()],
  ])));
});

for(const [label,selected,devices] of [
  ['system with physical default',{id:'',label:''},[{kind:'audioinput',deviceId:'default',groupId:'g',label:'Default - USB'},
    {kind:'audioinput',deviceId:'usb',groupId:'g',label:'USB Mic'},{kind:'audioinput',deviceId:'communications',groupId:'h',label:'Comms'}]],
  ['selected device missing',{id:'gone',label:'Old Mic'},[{kind:'audioinput',deviceId:'usb',groupId:'g',label:'USB Mic'}]],
  ['labels hidden before permission',{id:'usb',label:'USB Mic'},[{kind:'audioinput',deviceId:'',groupId:'',label:''}]],
  ['no inputs',{id:'',label:''},[]],
  ['no media devices',{id:'',label:''},null],
]) it(`MicrophonePicker ${label}`,async()=>{
  vi.stubGlobal('navigator',devices===null?{userAgent:'jsdom'}:{userAgent:'jsdom',mediaDevices:{enumerateDevices:async()=>devices,addEventListener(){},removeEventListener(){}}});
  const props=(framework,log,React)=>({t,useMicrophoneDevice:observe(store(selected),framework,React),
    selectMicrophone:device=>log.push(['select',device]),createRecording:()=>fakeCapture(log)});
  settled(['render'],await both(OriginalPicker,MicrophonePicker,props,withValues([
    ['enumerated',settle()],
    ['choose',async api=>{const options=api.queryAll('option:not([disabled])');if(options.length>1) await choose('select',options.at(-1).value)(api);}],
  ])));
});

it('MicrophonePicker reports a preview failure',async()=>{
  vi.stubGlobal('navigator',{userAgent:'jsdom',mediaDevices:{enumerateDevices:async()=>[{kind:'audioinput',deviceId:'usb',groupId:'g',label:'USB'}],addEventListener(){},removeEventListener(){}}});
  const props=(framework,log,React)=>({t,useMicrophoneDevice:observe(store({id:'',label:''}),framework,React),
    selectMicrophone:()=>{},createRecording:()=>fakeCapture(log,{previewFailure:new Error('busy')})});
  settled(['render'],await both(OriginalPicker,MicrophonePicker,props,withValues([['failed',settle()]])));
});
