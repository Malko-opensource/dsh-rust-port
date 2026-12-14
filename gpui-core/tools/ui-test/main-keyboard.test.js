import {afterEach, expect, it, vi} from 'vitest';
import {spawnSync} from 'node:child_process';
import {fileURLToPath} from 'node:url';
import {EventEmitter} from 'node:events';
import {readFileSync} from 'node:fs';
import vm from 'node:vm';
import ts from 'typescript';
import {createMainKeyRouter} from '../../app/src/main-key-router.js';
import {installProductServices} from '../../app/src/product-services.js';
import {SlotCore} from '../../app/src/client-modules/packages/client/ui-slots/src/client/index.js';
import {registerWorkspaceAdd} from '../../app/src/workspace-add-shortcut.js';
import {focusedNativeBrowser, forgetNativeFocus, observeNativeFocus, observeNativeInput, subscribeNativeBrowserKeys} from '../../app/src/native-browser-focus.js';
import * as binding from '../../app/src/ported/packages/client/shortcuts/src/binding.js';
import * as config from '../../app/src/ported/packages/client/shortcuts/src/configuration.js';
import {channels} from '../../app/src/shortcut-ipc.js';

afterEach(() => {vi.unstubAllGlobals();document.body.replaceChildren();delete document.documentElement.dataset.platform;});

function originalWindow(defs, lease) {
  const handlers = new Map(), frame = {url:'dsh-app://app/'};
  const contents=Object.assign(new EventEmitter(),{
    mainFrame:frame,focusedFrame:frame,isFocused:()=>true,isDestroyed:()=>false,
    setIgnoreMenuShortcuts:()=>{},send:vi.fn()
  });
  const owner=Object.assign(new EventEmitter(),{
    webContents:contents,isFocused:()=>true,isEnabled:()=>true,isDestroyed:()=>false
  });
  let snapshot={status:'ready',revision:'one',document:{schemaVersion:1,profiles:{}}};
  const imports={
    electron:{ipcMain:{handle:(k,v)=>handlers.set(k,v),removeHandler:k=>handlers.delete(k)}},
    '@deepseek-ai/dsh-client-shortcuts/protocol':{...binding,...config},
    './keybindings.ts':{desktopKeybindings:(_dir,_platform,publish)=>({
      setDefinitions:()=>{},readCurrent:async()=>{publish(snapshot);return snapshot;},dispose:()=>{}
    })},
    './ipc.ts':{DESKTOP_IPC:channels,assertDesktopSender:()=>{}}
  };
  const path=new URL('../../upstream/adapters/apps/desktop/src/keyboard.ts',import.meta.url);
  const js=ts.transpileModule(readFileSync(path,'utf8'),{
    compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}
  }).outputText;
  const exports={};
  vm.runInNewContext(js,{exports,require:k=>imports[k]},{filename:'original-keyboard.js',timeout:1500});
  const shell=exports.installDesktopShortcuts(()=>owner,'unused','windows',()=>{},()=>({revision:0,blocked:false}));
  shell.attach(owner);
  const target=lease===undefined ? contents : Object.assign(new EventEmitter(),{
    isDestroyed:()=>false,isFocused:()=>true,focusedFrame:{},setIgnoreMenuShortcuts:()=>{}
  });
  if (lease!==undefined) shell.attachGuest(owner,target,lease);
  const sender={sender:contents,senderFrame:frame};
  return {frame,dispose:()=>shell.dispose(),
    async configure(revision) {
      snapshot={...snapshot,revision};
      await handlers.get(channels.shortcutsGet)(sender,defs); contents.send.mockClear();
    },
    recording:value=>handlers.get(channels.shortcutsRecording)(sender,value),
    blur:()=>target.emit('blur'), moveFrame:()=>{target.focusedFrame={};},
    input(value) {
      let prevented=false;
      contents.send.mockClear();
      target.emit('before-input-event',{defaultPrevented:false,preventDefault(){prevented=true;}},value);
      return {prevented, packet:contents.send.mock.calls.find(([k])=>k===channels.shortcutsInput)?.[1]};
    }};
}

it('matches physical press, chord, release and composition decisions in the pinned desktop window', async () => {
  const bindings=[{code:'KeyA',secondCode:'KeyB',modifiers:[]},{code:'KeyO',modifiers:['control']},{code:'F2',modifiers:[]}];
  const defs=bindings.map((b,i)=>({id:'workspace.'+['pair','open','rename'][i],defaults:{'desktop:windows':b}}));
  const keys=new Set(bindings.map(binding.bindingKey));
  const reference=originalWindow(defs), router=createMainKeyRouter();
  let revision='one',recording=false;
  await reference.configure(revision);
  function compare(code,type='keyDown',extra={}) {
    const input={code,key:code.startsWith('Key')?code.slice(3):code,type,isAutoRepeat:false,isComposing:false,
      modifiers:[],control:false,alt:false,shift:false,meta:false,...extra};
    const original=reference.input(input);
    let prevented=false;
    const packet=router.route({preventDefault:()=>{prevented=true;},defaultPrevented:false},input,reference.frame,revision,recording,keys,true);
    expect({prevented,packet}).toEqual(original);
  }
  try {
    for (const [a,b] of [['KeyA','KeyB'],['KeyB','KeyA']]) {
      compare(a);compare(b);compare(a,'keyDown',{isAutoRepeat:true});compare(b,'keyDown',{isAutoRepeat:true});
      compare(a,'keyUp');compare(b,'keyUp');
    }
    compare('KeyO','keyDown',{control:true});compare('KeyO','keyDown',{control:true,isAutoRepeat:true});
    compare('KeyO','keyUp',{control:true});compare('F2','keyDown',{isComposing:true});
    compare('Quote','keyDown',{key:'Dead'});compare('F2');compare('F2','keyUp');
    compare('KeyO','keyDown',{control:true,alt:true,modifiers:['altgr']});
    compare('KeyA');reference.blur();router.reset();compare('KeyB');
    revision='two';await reference.configure(revision);compare('KeyA');
    recording=true;reference.recording(true);compare('F2');
    recording=false;reference.recording(false);compare('F2');compare('F2','keyUp');
  } finally {reference.dispose();}
});

it('registers the workspace command with the real service and releases it with its owner', async () => {
  document.documentElement.dataset.platform='win32';
  let sequence=0,dispatch;
  vi.stubGlobal('dshDesktop',{shortcuts:{
    subscribe:()=>()=>{},get:async()=>({status:'ready',error:null,usingDefaults:true,sequence:++sequence,revision:String(sequence),
      document:{schemaVersion:1,profiles:{}}})
  },keyboard:{subscribe:fn=>{dispatch=fn;return ()=>{dispatch=undefined;};}}});
  const slots=new SlotCore();
  const slot='sidebar.workspaces.directoryFlow';
  const root=slots.register({name:'root',children:{[slot]:{kind:'single',scope:'root'}}},()=>{});
  const flow=slots.register({name:slot},()=>{});
  let commands;
  const services=installProductServices(slots,{connect:value=>{commands=value;return ()=>{};}});
  await services.ready();
  const add=vi.fn();
  try {
    const owner=services.ctx.inject(['locale','shortcuts','slots'],ctx=>registerWorkspaceAdd(ctx,{
      state:{getSnapshot:()=>({directoryBusy:false})},add
    }));
    await owner;
    await vi.waitFor(()=>expect(commands.catalog.getSnapshot().find(row=>row.id==='workspace.add')?.aria).toBe('Control+O'));
    dispatch({kind:'keyboard',revision:commands.config.getSnapshot().revision,frameName:'',code:'KeyO',
      control:true,alt:false,shift:false,meta:false,repeat:false});
    expect(add).toHaveBeenCalledOnce();
    await owner.dispose();
    expect(commands.catalog.getSnapshot().some(row=>row.id==='workspace.add')).toBe(false);
  } finally {await services.dispose();flow();root();}
});

it('orders WebView2 focus and blur across tabs and rejects retired leases', () => {
  const a=document.createElement('div'),b=document.createElement('div');document.body.append(a,b);
  observeNativeFocus(a,'a',{sequence:'1',focused:true});
  observeNativeFocus(b,'b',{sequence:'3',focused:true});
  observeNativeFocus(a,'a',{sequence:'2',focused:false});
  expect(focusedNativeBrowser(window,'a')).toBe(null);
  expect(focusedNativeBrowser(window,'b')).toBe(b);
  forgetNativeFocus(b);
  expect(focusedNativeBrowser(window,'b')).toBe(null);
  b.remove();observeNativeFocus(b,'b',{sequence:'4',focused:true});
  expect(focusedNativeBrowser(window,'b')).toBe(null);
});


it.skipIf(process.platform!=='win32')('compares the native guest state machine against the installed original guest handler', async () => {
  const lease='browser-1';
  const bindings=[{code:'KeyA',secondCode:'KeyB',modifiers:['control']},
    {code:'KeyO',modifiers:['control']},{code:'F2',modifiers:[]}];
  const defs=bindings.map((b,i)=>({id:'test.'+['pair','open','rename'][i],defaults:{'desktop:windows':b}}));
  const reference=originalWindow(defs,lease);
  const events=[], expected=[];
  let revision='one',frame=1,recording=false;
  const maskOf=mods=>['control','alt','shift','meta'].reduce((n,key,i)=>n+(mods.includes(key)?1<<i:0),0);
  function key(code,down=true,mask=1,extra={}) {
    const input={code,type:down?'keyDown':'keyUp',key:extra.dead?'Dead':code,isAutoRepeat:!!extra.repeat,
      isComposing:!!extra.composing,modifiers:extra.altgr?['altgr']:[],control:!!(mask&1),alt:!!(mask&2),
      shift:!!(mask&4),meta:!!(mask&8)};
    const {prevented,packet}=reference.input(input);
    expected.push({prevented,packet:packet??null});
    events.push({frame,revision,recording,code,mask,down,repeat:input.isAutoRepeat,
      dead:!!extra.dead,composing:input.isComposing,altgr:!!extra.altgr,modifier:/^(Control|Shift|Meta|Alt)(Left|Right)$/.test(code)});
  }
  const reset=()=>{reference.blur();events.push(null);};
  try {
    await reference.configure(revision);
    for(const [one,two] of [['KeyA','KeyB'],['KeyB','KeyA']]) {
      reset(); key(one);key(two);key(one,true,1,{repeat:true});key(two,true,1,{repeat:true});key(two,false);key(one,false);
      reset(); key('KeyC');key(one);key(two);key('KeyC',false);key(two,false);key(one,false);
    }
    reset(); key('KeyO');key('KeyO',true,1,{repeat:true});key('KeyO',false);key('KeyO',false);
    reset(); key('F2',true,0,{composing:true});key('Quote',true,0,{dead:true});key('F2',true,0);key('F2',false,0);
    key('KeyO',true,3,{altgr:true});
    reset();key('KeyA');frame++;reference.moveFrame();key('KeyB');key('KeyB',false);
    reset();key('KeyA');revision='two';await reference.configure(revision);key('KeyB');
    recording=true;reference.recording(true);key('F2',true,0);recording=false;reference.recording(false);key('F2',true,0);key('F2',false,0);
    reset();key('KeyA');key('ControlLeft',false,0);key('ControlLeft');key('KeyB');key('KeyB',false);
    const result=spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','guest_keys'],{
      cwd:fileURLToPath(new URL('../../',import.meta.url)),encoding:'utf8',input:JSON.stringify({events,lease,
        bindings:bindings.map(b=>({code:b.code,second:b.secondCode,modifiers:maskOf(b.modifiers)}))})
    });
    if(result.error)throw result.error;
    if(result.status!==0)throw Error(result.stderr);
    expect(JSON.parse(result.stdout)).toEqual(expected);
  }finally{reference.dispose();}
},120000);

it('delivers a matched physical key only to the live focused guest and current subscriber', () => {
  const tab=document.createElement('div');document.body.append(tab);
  const listener=vi.fn(), stop=subscribeNativeBrowserKeys(window,listener);
  const packet={kind:'webview',frameName:'guest',revision:'v1',code:'F2'};
  observeNativeInput(tab,'guest',{sequence:'100',focused:true});
  observeNativeInput(tab,'guest',packet);
  observeNativeInput(tab,'guest',{...packet,frameName:'another'});
  tab.hidden=true;observeNativeInput(tab,'guest',packet);tab.hidden=false;
  observeNativeInput(tab,'guest',{sequence:'101',focused:false});observeNativeInput(tab,'guest',packet);
  stop();observeNativeInput(tab,'guest',{sequence:'102',focused:true});observeNativeInput(tab,'guest',packet);
  expect(listener.mock.calls).toEqual([[packet]]);
});

it('uses the enabled shortcut module and its Host-projected delay in the desktop context',async () => {
  const {installDesktopServices}=await import('../../app/src/desktop-services.js');
  const {packageIds}=await import('../../app/src/packaged-module-catalog.js');
  const {startDesktopModules}=await import('../../app/src/desktop-modules.js');
  const connect=vi.fn(()=>()=>{});
  for (const enabled of [false,true]) {
    const ids=[packageIds.moduleSystem,...(enabled ? [packageIds.shortcuts] : [])];
    const graph={rev:'1',entries:ids.map(id=>({id,url:id+'.js',rev:'1',...(id===packageIds.shortcuts ? {config:{stopSequenceMs:784}} : {})})),
      batches:ids.map(id=>({phase:id===packageIds.moduleSystem?'bootstrap':'application',url:'batch/'+id,rev:'1',entries:[id]}))};
    const loaded=await startDesktopModules({},async()=>graph);
    const services=installDesktopServices(new SlotCore(),{connect},undefined,loaded);
    try {
      await services.ready();
      expect(connect).toHaveBeenCalledTimes(enabled?1:0);
      if (enabled) expect(services.ctx.shortcuts.stopSequenceMs).toBe(784);
    } finally { try { await services.dispose(); } finally { await loaded.dispose(); } }
  }
});

