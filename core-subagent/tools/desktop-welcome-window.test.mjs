import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {convertElectronPreloads} from './electron-preload.mjs';
import {referenceBytes} from './reference-values.mjs';
import {welcomeWindowSources,welcomeWindowTarget,welcomeWindowContract,welcomePreloadTarget,welcomePreload} from './desktop-welcome-window.mjs';

const read = path => readFileSync(new URL('../'+path,import.meta.url),'utf8');
function pinned(){
  const {files}=JSON.parse(read('inventory/all-files.json'));
  const pins=new Map(files.map(r=>[r.path,r.blob]));
  return new Map(welcomeWindowSources.map(path=>[path,referenceBytes({path,source:'upstream/adapters/'+path,gitBlob:pins.get(path)}).toString()]));
}
function js(tsCode){
  return ts.transpileModule(tsCode,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,moduleDetection:ts.ModuleDetectionKind.Legacy}}).outputText;
}
test('fixed native options, ownership and preload regenerate from the original three files',()=>{
  const inputs=pinned(),native=read(welcomeWindowTarget),preload=read(welcomePreloadTarget);
  assert.equal(welcomeWindowContract(inputs),native);
  const adapters=new Map(JSON.parse(read('tools/adapter-map.json')).map(a=>[a.path,a]));
  const generated=new Map([[welcomePreloadTarget,welcomePreload(inputs)]]);
  const conversion=convertElectronPreloads(inputs,{adapters,generated,readPort:read});
  assert.equal(conversion.outputs.get(welcomePreloadTarget),preload);
  assert.equal(conversion.wrappers.filter(w=>w.status==='lowered').length,3);
  assert.equal(conversion.listeners.filter(w=>w.status==='lowered').length,1);
  const source=ts.createSourceFile('window.ts',inputs.get(welcomeWindowSources[0]),ts.ScriptTarget.Latest,true);
  const fn=source.statements.find(n=>ts.isFunctionDeclaration(n)&&n.name.text==='welcomeWindowOptions');
  const func=js(fn.getText().replace('export function','function').replace('import.meta.url','base'));
  const env={URL,base:'file:///original/welcome-window.js',fileURLToPath:u=>u.pathname};
  const original=runInNewContext(func+'\nwelcomeWindowOptions("win32",{id:"zh-CN",messages:{welcomeTitle:"测试"}})',env);
  const [width,height]=native.match(/SIZE[^=]+= \(([\d.]+), ([\d.]+)\)/).slice(1).map(Number);
  assert.deepEqual([width,height],[original.width,original.height]);
  assert.equal(original.useContentSize,true);
  const css=read('app/src/welcome-window.css');
  assert.ok(css.includes('height: '+original.titleBarOverlay.height+'px'));
  assert.ok(css.toUpperCase().includes(original.titleBarOverlay.symbolColor));
  for(const [i,from,to,make] of [
    [0,'event.senderFrame !== window.webContents.mainFrame','false',welcomeWindowContract],
    [0,'if (active && !window.isDestroyed())','if (active)',welcomeWindowContract],
    [0,'Object.keys(attributes).length === 1','Object.keys(attributes).length < 3',welcomeWindowContract],
    [1,'if (await api.analyticsEnabled())','if (true)',welcomePreload],
  ]){
    const path=welcomeWindowSources[i],text=inputs.get(path);
    assert.ok(text.includes(from));
    assert.throws(()=>make(new Map(inputs).set(path,text.replace(from,to))),/welcome/);
  }
});

test('welcome preload matches the original API calls and synchronous event-disposer behavior in the owning document',async()=>{
  const source=pinned(),pre=source.get(welcomeWindowSources[1]);
  const tree=ts.createSourceFile('preload.ts',pre,ts.ScriptTarget.Latest,true);
  const original=js(tree.statements.filter(n=>!ts.isImportDeclaration(n)).map(n=>n.getText()).join('\n'));
  const apiTree=ts.createSourceFile('api.ts',source.get(welcomeWindowSources[2]),ts.ScriptTarget.Latest,true);
  const channels=apiTree.statements.find(s=>ts.isVariableStatement(s)&&s.declarationList.declarations[0].name.text==='WELCOME_IPC');
  const WELCOME_IPC=runInNewContext(js(channels.getText().replace('export ',''))+'\nWELCOME_IPC');
  const locale={id:'en',messages:{welcomeTitle:'Welcome'}},origin='http://tauri.localhost';
  function harness(adapted){
    const calls=[],listeners=new Set(),window={}, context={window,location:new URL(origin+'/welcome.html')};
    let enabled=true;
    const invoke=async(channel,...args)=>{
      calls.push(JSON.parse(JSON.stringify([channel,...args])));
      if(channel===WELCOME_IPC.analyticsEnabled)return enabled;
      if(channel===WELCOME_IPC.saveApiKey)return {ok:true};
      if(channel===WELCOME_IPC.start||channel===WELCOME_IPC.cancel)return {status:'signed-out',attempt:null};
      return adapted?null:undefined;
    };
    window.top=window;
    if(adapted){
      const proof='private';
      window.__TAURI_INTERNALS__={invoke(name,fields){assert.equal(name,'welcome_action');assert.equal(fields.token,proof);return invoke(fields.channel,...fields.args);}};
      runInNewContext(read(welcomePreloadTarget),context)(proof,origin,structuredClone(locale),false);
    }else{
      runInNewContext(original,{contextBridge:{exposeInMainWorld:(k,v)=>window[k]=v},process:{argv:['--dsh-welcome-locale=en']},
        resolveDesktopLocale:()=>structuredClone(locale),WELCOME_IPC,ipcRenderer:{invoke,on:(_,cb)=>listeners.add(cb),removeListener:(_,cb)=>listeners.delete(cb)}});
    }
    return {api:window.dshWelcome,calls,enabled:x=>{enabled=x;},emit:state=>{
      if(adapted)window[WELCOME_IPC.state](state);
      else for(const fn of listeners)fn({},state);
    }};
  }
  async function trace(h){
    const a=h.api,states=[];
    const stop=a.onAccountState(s=>states.push(s.status));
    h.emit({status:'signed-out'}); stop();h.emit({status:'ignored'});
    const notice=await a.takeNotice();
    await a.analytics('auth_page_click',{button_name:'sign_in'});h.enabled(false);
    await a.analytics('auth_page_click',{button_name:'api-key'});
    const state=await a.startSignIn();await a.cancelSignIn('attempt');
    const copied=await a.copySignInLink('attempt'),saved=await a.saveApiKey('printable'),skipped=await a.skip();
    return {keys:Object.keys(a).sort(),id:a.id,calls:h.calls,states,notice,copied,skipped,saved,state};
  }
  assert.deepEqual(await trace(harness(true)),await trace(harness(false)));
  for(const [sourceURL,subframe] of [[origin+'/welcome.html',true],[origin+'/index.html',false],['https://example.test/welcome.html',false]]){
    const window={};window.top=subframe?{}:window;
    runInNewContext(read(welcomePreloadTarget),{window,location:new URL(sourceURL)})('private',origin,{},true);
    assert.equal(window.dshWelcome,undefined);
  }
});

// PC3's disposable fresh-profile Tauri WebDriver session supplies the actual
// packaged executable, Windows compositor, and installed WebView2 runtime.
test('packaged Windows welcome has the original client dimensions, one restricted top frame, and 42px caption controls',{
  skip:process.platform!=='win32'||!process.env.DSH_WELCOME_WEBDRIVER_SESSION,
},async()=>{
  const session=new URL(process.env.DSH_WELCOME_WEBDRIVER_SESSION);
  assert.ok(['127.0.0.1','localhost','[::1]'].includes(session.hostname));
  async function request(path,body){
    const url=new URL(session);url.pathname=url.pathname.replace(/\/$/,'')+'/'+path;
    const response=await fetch(url,{method:body===undefined?'GET':'POST',headers:{'Content-Type':'application/json'},
      ...(body===undefined?{}:{body:JSON.stringify(body)})});
    const {value}=await response.json();assert.ok(response.ok,JSON.stringify(value));
    return value;
  }
  const script=(source,...args)=>request('execute/sync',{script:source,args});
  const handles=await request('window/handles');
  let welcome;
  for(const handle of handles){
    await request('window',{handle});
    if(await script('return location.pathname==="/welcome.html"')){welcome=handle;break;}
  }
  assert.ok(welcome,'the fresh installed profile must present its welcome window');
  const view=await script(`const w=window.dshWelcome, controls=document.querySelector(".native-welcome-caption");
    return {width:innerWidth,height:innerHeight,top:window===top,title:document.title,
      exposed:typeof w?.saveApiKey,desktop:typeof window.dshDesktopBoot,overlayHeight:controls?.getBoundingClientRect().height,
      close:!!controls?.querySelector(".caption-close"),maximizeDisabled:controls?.querySelector(".caption-maximize")?.disabled};`);
  assert.ok(Math.abs(view.width-600)<=1&&Math.abs(view.height-700)<=1,JSON.stringify(view));
  assert.equal(view.top,true);assert.equal(view.exposed,'function');assert.equal(view.desktop,'undefined');
  assert.equal(view.overlayHeight,42);assert.equal(view.close,true);assert.equal(view.maximizeDisabled,true);
  const uri=await request('url');
  await script('window.open("about:blank");location.assign("/index.html");');
  assert.deepEqual((await request('window/handles')).sort(),handles.sort());
  assert.equal(await request('url'),uri);
  const className=await script('return getComputedStyle(document.querySelector(".native-welcome-caption")).position');
  assert.equal(className,'fixed');
});
