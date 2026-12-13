import assert from 'node:assert/strict';
import test from 'node:test';
import {readFileSync} from 'node:fs';
import {ipcWirePairs,electronIpcTarget,holdsShortcutRecordingCarrier} from './electron-ipc-contracts.mjs';
import {matchNativeIpc,rustProofText} from './electron-ipc-rust.mjs';

function synthetic() {
  return new Map([
    ['pkg/abi.ts',`export const channels={save:'verified:save'} as const;
      export interface Settings {enabled:boolean;displayName:string;}
      export interface Receipt {ok:boolean;}`],
    ['pkg/ui.ts',`import {ipcRenderer as client} from 'electron/renderer';
      import {channels, type Settings,type Receipt} from './abi.ts';
      export const save=(settings:Settings,quiet:boolean)=>client.invoke(channels.save,settings,quiet) as Promise<Receipt>;`],
    ['pkg/host.ts',`import * as electron from 'electron/main';
      import {channels,type Settings,type Receipt} from './abi.ts';
      electron.ipcMain.handle(channels.save,async (_event, settings:Settings, quiet:unknown):Promise<Receipt>=>{
        if(typeof quiet!=='boolean') throw new Error('invalid');
        return {ok:quiet};
      });`],
  ]);
}
const native=`
  #[derive(serde::Deserialize)] #[serde(rename_all="camelCase")]
  pub(crate) struct Settings { pub enabled: bool, pub display_name: String }
  #[derive(serde::Serialize)]
  pub(crate) struct Receipt { pub ok:bool }
  #[tauri::command]
  pub(crate) async fn save(webview: Webview,settings:Settings, quiet:bool) -> Result<Receipt,String> { todo!() }
`;
const route={command:'save',module:'host',args:[['settings','Settings'],['quiet','bool']],reply:'Receipt'};
function paired(sources=synthetic()) {
  const {pairs}=ipcWirePairs(sources);
  assert.equal(pairs.length,1);
  return pairs[0];
}
const link=(p,rs=native)=>matchNativeIpc(p.renderers[0],p.handlers[0],rs,route);
const replace=(src,file,old,next)=>{const text=src.get(file);assert.ok(text.includes(old));return new Map(src).set(file,text.replace(old,next));};

test('compares contextual Rust aliases and required serde fields including camelCase names',()=>{
  const p=paired();
  assert.deepEqual(link(p).entries,[
    {name:'Settings',rust:'crate::host::Settings'},{name:'Quiet',rust:'bool'},{name:'Reply',rust:'crate::host::Receipt'},
  ]);
  const rerun=native.replace('quiet:bool','quiet:crate::electron_ipc_contracts::save::Quiet')
    .replace('Result<Receipt,String>','Result<crate::electron_ipc_contracts::save::Reply,String>');
  assert.deepEqual(link(p,rerun),link(p));
  assert.equal(rustProofText('fn a( x:bool, ) {}'),rustProofText('/* comments */ fn a(x: bool){}'));
});

test('names, positional order, result, narrowing and closed data shapes must agree on both sides',()=>{
  const base=synthetic();
  for(const [path,a,b] of [
    ['pkg/ui.ts','settings,quiet)','quiet,settings)'],
    ['pkg/host.ts','quiet:unknown','other:unknown'],
    ['pkg/ui.ts','as Promise<Receipt>','as Promise<boolean>'],
    ['pkg/host.ts',"throw new Error('invalid')",'return {ok:false}'],
    ['pkg/host.ts',"if(typeof quiet", "quiet=true; if(typeof quiet"],
    ['pkg/abi.ts','displayName:string','displayName?:string'],
    ['pkg/abi.ts','displayName:string','displayName:string|null'],
    ['pkg/abi.ts','enabled:boolean','enabled: true'],
  ])assert.ok(link(paired(replace(base,path,a,b))).reason,path+' '+b);
  const p=paired();
  for(const [a,b] of [
    ['display_name: String','display_name: bool'],
    ['pub(crate) struct Settings','struct Settings'],
    ['pub enabled: bool','#[serde(default)] pub enabled: bool'],
    ['Deserialize','Serialize'],['serde::Deserialize','other::Deserialize'],['settings:Settings','settings:serde_json::Value'],
    ['quiet:bool','quiet:u8'],['Result<Receipt,String>','Result<(),String>'],
    ['#[tauri::command]','// #[tauri::command]'],
    ['webview: Webview,','webview: Webview,token:String,'],
  ])assert.ok(link(p,native.replace(a,b)).reason,b);
});

test('dynamic channels, shadowed IPC and ambiguous handlers stay distinguishable',()=>{
  const base=synthetic();
  const sources=new Map(base).set('pkg/other.ts',`import {ipcMain,ipcRenderer} from 'electron';
      const from=()=>'verified:save'; ipcMain.handle(from(),()=>true);
      function local(ipcRenderer:any){return ipcRenderer.invoke('verified:save');}
      ipcMain.handle('verified:save', ()=>false);
      ipcRenderer.invoke('private:missing');
  `);
  const {pairs,diagnostics}=ipcWirePairs(sources);
  assert.equal(pairs[0].renderers.length,1);
  assert.equal(pairs[0].handlers.length,2);
  assert.deepEqual(diagnostics.map(r=>r.reason).sort(),['no-fixed-handler','non-fixed-channel-or-optional']);
});

test('generated Rust is consumed by the existing main-window handler without declaring a command',()=>{
  const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
  const aliases=read(electronIpcTarget);
  assert.match(aliases,/mod shortcuts_recording\s*\{\s*pub\(crate\) type Active = bool;\s*pub\(crate\) type Reply = \(\);/);
  assert.doesNotMatch(aliases,/tauri::command|generate_handler|fn\s/);
  const command=read('desktop/src/shortcut_host.rs');
  assert.match(command,/active:\s*crate::electron_ipc_contracts::shortcuts_recording::Active/);
  assert.match(command,/Result<\s*crate::electron_ipc_contracts::shortcuts_recording::Reply,\s*String/);
});

test('the packaged shortcut carrier still has the main WebView permission and reviewed bridge',()=>{
  const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
  assert.equal(holdsShortcutRecordingCarrier(read),true);
  assert.equal(holdsShortcutRecordingCarrier(path=>path==='app/src/browser-host.js'
    ? read(path).replace('window !== window.top','false') : read(path)),false);
  assert.equal(holdsShortcutRecordingCarrier(path=>path==='desktop/tauri.conf.json'
    ? read(path).replace('"allow-shortcuts-recording"','"allow-unscoped-shortcut"') : read(path)),false);
});
