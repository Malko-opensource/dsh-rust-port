import test from 'node:test';
import assert from 'node:assert/strict';
import {EventEmitter} from 'node:events';
import {readFileSync} from 'node:fs';
import ts from 'typescript';
import {electronLifecycleShapes} from './electron-lifecycle-shapes.mjs';
import {electronCleanup,electronCleanupSources,renderDetachedInvocation} from './electron-cleanup.mjs';

const read=p=>readFileSync(new URL('../'+p,import.meta.url),'utf8');
const pinned=()=>new Map(electronCleanupSources.map(p=>[p,read('upstream/electron-cleanup/'+p)]));
test('detached invocation requires the bound Electron receiver, forwarded local variables and an empty rejection handler',()=>{
 const src=`import {ipcRenderer as bus,ipcMain as main,BrowserWindow} from 'electron';
 const client={close:(left,right)=>{void bus.invoke("dispose",right,left,right).catch((_error)=>{})}};
 const owner=new BrowserWindow();owner.once('closed',()=>{});owner.webContents.on('destroyed',()=>{});
 main.handle("dispose",(_e,a,b,c)=>{});main.removeHandler("dispose");`;
 const analyze=s=>electronLifecycleShapes(new Map([['file.ts',s]]));
 const x=analyze(src),r=x.releases[0];
 assert.deepEqual(r.indices,[1,0,1]);assert.equal(r.name,'close');assert.equal(x.handlers[0].channel,'dispose');assert.equal(x.removals[0].channel,'dispose');
 assert.deepEqual(x.census.lifecycle,{'BrowserWindow.once:closed':1,'WebContents.on:destroyed':1});
 assert.match(renderDetachedInvocation(r,{exportName:'finish',parameters:['a','b'],call:args=>'end('+args.join(',')+')'}),/end\(b,a,b\)/);
 for(const s of [src.replace('void bus.invoke','return bus.invoke'),src.replace('(_error)=>{}','(_error)=>{log(_error)}'),
   src.replace('(_error)=>{}','async (_error)=>{}'),src.replace('right,left,right','right,x,right'),src.replace('close:(left,right)','close:(bus,right)'),
   src.replace('void bus.invoke','void bus?.invoke'),src.replace('.catch(','.finally('),src.replace('=>{void bus','=>{log();void bus')]){
   assert.equal(analyze(s).releases.length,0,s);
 }
});
test('mounted native cleanup rows pin the local origin, existing commands, live publisher and owner teardown',()=>{
 const src=pinned(),out=electronCleanup(src,{readPort:read});
 assert.deepEqual(out.bindings.map(b=>[b.kind,b.channel]),[['detached-invoke','dsh-desktop:file-drag-cancel'],['detached-invoke','dsh-desktop:file-drag-release'],['paired-listener','dsh-desktop:shortcuts-changed']]);
 assert.equal(out.code,read(out.target));
 for(const [path,a,b]of [['apps/desktop/src/main.ts','assertDesktopSender(event, [\'app\'])','ignored(event)'],['apps/desktop/src/file-drag.ts','preparations.get(requestId)?.abort','preparations.get(requestId)?.close'],['apps/desktop/src/preload-app.ts',"location.hostname === 'app'","location.hostname !== 'app'"]]){
  const changed=new Map(src);changed.set(path,src.get(path).replace(a,b));assert.throws(()=>electronCleanup(changed,{readPort:read}),/original owner/);
 }
 for(const [p,from,to]of [['desktop/src/file_drag.rs','let session = authorize(&webview)?','let session = unrelated(&webview)?'],
   ['desktop/src/shortcut_host.rs','if !crate::shell_window::primary_document(view)','if false'],['desktop/tauri.conf.json','"core:event:allow-unlisten"','"unavailable"'],
   ['desktop/src/main.rs','file_drag::file_drag_cancel,',''],['desktop/build.rs','"file_drag_release",',''],['desktop/src/main.rs','file_drag::reset(window.app_handle());','']]){
   const alter=path=>path===p?read(path).replace(from,to):read(path);assert.throws(()=>electronCleanup(src,{readPort:alter}),/Electron cleanup/,p);
 }
});

function sourceFunction(path,match,inject){
 const tree=ts.createSourceFile(path,read('upstream/electron-cleanup/'+path),ts.ScriptTarget.Latest,true);
 const matches=[];function visit(n){if(match(n))matches.push(n);ts.forEachChild(n,visit);}visit(tree);assert.equal(matches.length,1);
 const expression=ts.isCallExpression(matches[0])?matches[0].arguments[1]:matches[0];
 const fragment=ts.isMethodDeclaration(expression)?'({'+expression.getText()+'}).'+expression.name.getText():expression.getText().replace(/^export\s+/,'');
 const code=ts.transpileModule('const selected='+fragment+';',{compilerOptions:{target:ts.ScriptTarget.ES2022}}).outputText;
 return Function(...Object.keys(inject),'"use strict";'+code+';return selected')(...Object.values(inject));
}
function installedOriginal(trace){
 const source='apps/desktop/src/file-drag.ts',tag='dsh-desktop:file-drag-',events=new EventEmitter(),calls=new Map(),session={},ctx={};
 const bindings={fileDragCancel:tag+'cancel',fileDragRelease:tag+'release',shortcutsChanged:'dsh-desktop:shortcuts-changed'};
 const effects=k=>({delete:id=>{trace.push([k,id]);}});
 const release=sourceFunction('apps/desktop/src/file-drag-files.ts',n=>ts.isMethodDeclaration(n)&&n.name.getText()==='release',{});
 const files={release,files:new Map([['id',{used:false}],['reject',{used:false}],['delivered',{used:true}]]),
  async remove(id){trace.push(['file',id]);if(id==='reject')throw ctx;this.files.delete(id);}};
 const state={authorize:event=>{if(event!==session)throw Error('owner');},preparations:{get:id=>({abort:e=>trace.push(['abort',id,e.message])})},
  icons:effects('icon'),borrowed:effects('borrow'),files};
 for(const prop of ['fileDragCancel','fileDragRelease']){
  const fn=sourceFunction(source,n=>ts.isCallExpression(n)&&n.expression.getText()==='ipcMain.handle'&&n.arguments[0].getText()==='DESKTOP_IPC.'+prop,state);
  calls.set(bindings[prop],fn);
 }
 const api=sourceFunction('apps/desktop/src/preload-app.ts',n=>ts.isFunctionDeclaration(n)&&n.name?.text==='createProductApi',
 {DESKTOP_IPC:bindings,ipcRenderer:{on:events.on.bind(events),off:events.off.bind(events),invoke(name,value){if(value==='sync')throw ctx;return Promise.resolve(calls.get(name)(session,value));}},
 createDesktopBrowserBridge:()=>({}),createSharedTextureClientExport:()=>({})})();
 return {api:api.fileDrag,subscribe:api.shortcuts.subscribe,fire:value=>events.emit(bindings.shortcutsChanged,{},value),ctx};
}
function installedNative(code,trace){
 const events=new EventTarget(),ctx={},state={fire:undefined,stops:0,hold:undefined};
 function listen(name,receive,target){assert.equal(name,'dsh-desktop:shortcuts-changed');assert.deepEqual(target,{target:{kind:'Webview',label:'main'}});
  state.fire=value=>receive({payload:value});return state.hold??Promise.resolve(()=>{state.stops++;});}
 function invoke(name,p){
  if(name==='file_drag_cancel'){const id=String.fromCharCode(...p.requestId);if(id==='sync')throw ctx;trace.push(['abort',id,'File preparation cancelled']);return Promise.resolve();}
  assert.equal(name,'file_drag_release');const id=p.handle;if(id==='sync')throw ctx;trace.push(['icon',id],['borrow',id]);if(id==='id'||id==='reject')trace.push(['file',id]);return id==='reject'?Promise.reject(ctx):Promise.resolve();
 }
 const original=ts.transpileModule(code,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText,exports={};
 const imports={'@tauri-apps/api/core':{invoke},'@tauri-apps/api/event':{listen}};
 Function('require','exports','window',original)(name=>{assert.ok(imports[name]);return imports[name];},exports,events);
 const owner=exports.shortcutChangeListeners();return {api:exports,owner,ctx,state,events,subscribe:owner.subscribe,fire:v=>state.fire(v)};
}
async function run(api,trace){
 for(const v of ['token','\ud800x','',null])assert.equal(api.api.cancel(v),undefined);
 for(const v of ['id','reject','delivered','absent',1])assert.equal(api.api.release(v),undefined);
 assert.throws(()=>api.api.cancel('sync'),e=>e===api.ctx);
 let second;const log=[];const same=v=>log.push(['second',v]);
 const first=api.subscribe(v=>{log.push(['first',v]);second();});
 second=api.subscribe(same);const third=api.subscribe(same);
 api.fire(1);api.fire(2);assert.equal(second(),undefined);assert.equal(first(),undefined);third();
 const bad=api.subscribe(()=>{throw api.ctx;});const other=api.subscribe(()=>log.push('late'));
 assert.throws(()=>api.fire(3),e=>e===api.ctx);bad();other();
 await new Promise(done=>setImmediate(done));return [trace,log];
}
test('Windows compares actual pinned Electron callbacks and cleanup handlers with mounted Tauri renderer projections',{skip:process.platform!=='win32'},async()=>{
 const a=[],b=[],source=installedOriginal(a),native=installedNative(read('app/src/shell/electron-cleanup.js'),b);
 await native.owner.ready();assert.deepEqual(await run(native,b),await run(source,a));
 await native.owner.close();assert.equal(native.state.stops,1);
});
test('Windows closes a pending native registration on document destruction and preserves a persisted page',{skip:process.platform!=='win32'},async()=>{
 const x=installedNative(read('app/src/shell/electron-cleanup.js'),[]);let resolve;
 x.state.hold=new Promise(ok=>resolve=ok);const ready=x.owner.ready();
 const hits=[];x.subscribe(v=>hits.push(v));x.fire(1);
 const saved=new Event('pagehide');Object.defineProperty(saved,'persisted',{value:true});x.events.dispatchEvent(saved);x.fire(2);
 x.events.dispatchEvent(new Event('pagehide'));x.fire(3);const close=x.owner.close();
 resolve(()=>{x.state.stops++;});await assert.rejects(ready,/closed/);await close;assert.deepEqual(hits,[1,2]);assert.equal(x.state.stops,1);
});
