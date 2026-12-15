import assert from 'node:assert/strict';
import {pinnedFieldConfig} from './reference-plugin-config.mjs';
import {spawn, spawnSync} from 'node:child_process';
import {randomBytes, timingSafeEqual} from 'node:crypto';
import {mkdtempSync, readFileSync, rmSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath} from 'node:url';
import {runInNewContext} from 'node:vm';
import test from 'node:test';
import ts from 'typescript';
import {applyPackagedBootTheme} from '../app/src/index-injections-theme.js';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {referenceBytes} from './reference-values.mjs';
import {indexInjectionSources as paths} from './index-injections.mjs';

const root = fileURLToPath(new URL('../',import.meta.url));
const plugin = (name,config) => ({name: '@deepseek-ai/dsh-'+name,config});
const graph = {rev:'0123456789', entries:[], batches:[
  {phase:'bootstrap',url:'plugins/??boot-a'}, {phase:'application',url:'plugins/??app-a'},
  {phase:'bootstrap',url:'plugins/??boot-b'}, {phase:'application',url:'plugins/??app-b'},
]};
function reference() {
  const inventory = JSON.parse(readFileSync(join(root,'inventory/all-files.json')));
  const hashes = new Map(inventory.files.map(r=>[r.path,r.blob]));
  const entries = paths.map(path=>({path,gitBlob:hashes.get(path),source:'upstream/adapters/'+path}));
  const env = {Buffer,Headers,timingSafeEqual,AbortController,TypertRemoteService:class {}};
  evaluateDeclarations(entries,{
    [paths[11]]:['FONT_SIZE_FIELD','FONT_SIZE_MIN','FONT_SIZE_MAX','DEFAULT_FONT_SIZE','FONT_ROLES','FONT_SIZE_SPECS',
      'DEFAULT_FONT_SIZES','DEFAULT_PREFERENCE','FONT_FAMILY_FIELDS','fontFamilyVariable','GENERIC_FAMILIES','normalizeFontFamily'],
    [paths[10]]:['LIGHT_BACKGROUND','DARK_BACKGROUND','bootThemeStyle','bootThemeBodyScript','bootThemeInjections'],
    [paths[13]]:['CONTACT_CONFIG_GLOBAL'],
    [paths[8]]:['REMOTE_ACCESS_SNAPSHOT_KEY'],
    [paths[4]]:['CLIENT_MODULES_ID','bootInjections'],
    [paths[7]]:['OWNER_BASELINE'],
    [paths[6]]:['SyncedConfigPublisher'],
  },env);
  // Retain each plugin's actual callback body, including the owner snapshot
  // and the effective volatile getters. No reference callback consults the Rust table.
  function apply(index) {
    evaluateDeclarations(entries,{[paths[index]]:['apply']},env);
    return env.apply;
  }
  const authentication = apply(3), theme = apply(9), contact = apply(12);
  function member(index, name, method) {
    const file=ts.createSourceFile(paths[index], referenceBytes(entries[index]).toString(),ts.ScriptTarget.Latest,true);
    const klass=file.statements.find(n=>ts.isClassDeclaration(n)&&n.name?.text===name);
    return klass.members.find(m=>method==='constructor'?ts.isConstructorDeclaration(m):m.name?.getText(file)===method);
  }
  function callable(source) {
    const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.None,
      moduleDetection:ts.ModuleDetectionKind.Legacy}}).outputText;
    return runInNewContext(js,env);
  }
  const collect=callable('(class { '+member(1,'WebServer','collectIndexInjections').getText()+' }).prototype.collectIndexInjections');
  const register=member(4,'ClientModuleRegistry','constructor').body.statements.find(s=>
    ts.isExpressionStatement(s)&&ts.isCallExpression(s.expression)&&s.expression.arguments[0]?.text==='webserver/index-inject');
  const modules=callable('(function(ctx){'+register.getText()+'})');
  const constructor=member(7,'RemoteAccessService','constructor').getText();
  const snapshot=member(7,'RemoteAccessService','snapshotFor').getText();
  const Remote=callable('(class extends TypertRemoteService { '+constructor+' '+snapshot+' })');
  const publisher=runInNewContext('SyncedConfigPublisher.prototype',env);
  const defaultTheme=runInNewContext('Object.fromEntries([["preference", DEFAULT_PREFERENCE], ...FONT_ROLES.flatMap(role => [[FONT_SIZE_SPECS[role].field,DEFAULT_FONT_SIZES[role]],[FONT_FAMILY_FIELDS[role],""]])])',env);
  const translated=JSON.parse(readFileSync(join(root,'upstream/translated.json')));
  const contactConfig=pinnedFieldConfig(translated.syncedConfigRows.find(row=>row.path===paths[12]),translated.adapted);
  let verify;
  const secret = 'a'.repeat(43);
  authentication({connection:{createPeer:p=>p,authentication:{register:v=>{verify=v.authenticate;}}}},{readSecret:()=>secret});
  assert.equal(verify({headers:{cookie:'dsh-desktop-session=invalid'}}),undefined);
  const owner=verify({headers:{cookie:'dsh-desktop-session='+secret}});
  assert.equal(owner.principal.kind,'owner');
  function rows(selected,graph) {
    const listeners=[],waiting=[];
    let web=false;
    const ctx={
      effect(){},
      on(event,callback,opts){assert.equal(event,'webserver/index-inject');if(opts?.prepend)listeners.unshift(callback);else listeners.push(callback);},
      inject(names,callback){if(names.includes('webServer')){if(web)callback(ctx);else waiting.push(callback);}},
      emit(_host,event,table,peer){assert.equal(event,'webserver/index-inject');for(const f of listeners)f(table,peer);},
    };
    for (const {name,config} of selected) {
      switch(name) {
        case plugin('host-webserver').name: web=true;for(const waiter of waiting.splice(0))waiter(ctx);break;
        case plugin('client-modules').name: modules.call({graphFor:p=>publisher.graphFor(graph,p)},ctx);break;
        case plugin('client-ui-settings-account').name: {
          let effective;
          try { effective=contactConfig(config); } catch { break; }
          contact(ctx,effective);break;
        }
        case plugin('api-remote-access').name: new Remote(ctx);break;
        case plugin('client-ui-theme').name: {
          const values=Object.entries({...defaultTheme,...config}).map(([key,v])=>[key,{get:()=>v}]);
          theme(ctx,Object.fromEntries(values));break;
        }
      }
    }
    return JSON.parse(JSON.stringify(collect.call({ctx},owner)));
  }
  return {rows, release:{version:JSON.parse(referenceBytes(entries[5])).version,commit:inventory.revision}};
}
function native(value) {
  const result=spawnSync('cargo',['run','--quiet','--locked','--manifest-path','runtime/Cargo.toml','--example','index_injections'],{
    cwd:root,input:JSON.stringify(value),encoding:'utf8',maxBuffer:32*1024*1024,
  });
  if(result.error)throw result.error;
  assert.equal(result.status,0,result.stderr);
  return JSON.parse(result.stdout);
}
function themePage(dark) {
  const state={},variables=new Map();
  const page={document:{documentElement:{dataset:state},body:{toggleAttribute(name,on){state[name]=on;},
    style:{setProperty(key,val){variables.set(key,val);}}}},matchMedia:()=>({matches:dark})};
  return {page,state,variables};
}

test('Windows owner collection matches the pinned event subscribers for configured and deployed profiles',{skip:process.platform!=='win32'},()=>{
  const ref=reference();
  const web=plugin('host-webserver'),mods=plugin('client-modules'),remote=plugin('api-remote-access');
  const custom=plugin('client-ui-theme',{preference:'light',fontSize:22,codeFontSize:16,terminalFontSize:10,
    textFontFamily:'  My Font, blinKmacsystemfont ',codeFontFamily:'a\\b, <b>\t“FONT”, MONOSPACE'});
  const account=plugin('client-ui-settings-account',{contactFormUrl:'https://example.test/contact',contactSource:'Desktop',secret:'hidden'});
  let before;
  for(const selected of [[web,mods],[remote,account,web,mods,custom],[custom,web,mods,account,remote],
    [web,remote,plugin('client-ui-theme'),plugin('client-ui-settings-account'),mods],
    [web,mods,plugin('client-ui-settings-account',{step:'unknown',contactSource:'must stay private'})],
    [web,mods,plugin('client-ui-settings-account',{contactFormUrl:'https://a\ufeffb/'})],
    [web,mods,plugin('client-ui-settings-account',{contactFormUrl:'https://a\u0085b/',developerTools:true,localOnly:'private'})]]) {
    const actual=native({entries:selected,graph});
    assert.deepEqual(actual,ref.rows(selected,graph));
    if(selected.includes(custom))before=actual[1];
  }
  const light=themePage(true);
  assert.equal(applyPackagedBootTheme(before,light.page),true);
  assert.equal(light.state.dsThemeSource,'light');
  assert.equal(light.state['data-ds-dark-theme'],false);
  assert.equal(light.variables.get('--dsh-font-family-text'),'"My Font", blinKmacsystemfont');
  const changed=themePage(false);
  assert.equal(applyPackagedBootTheme({...before,text:before.text+'\nwindow.extra=true'},changed.page),false);
  assert.deepEqual(changed.state,{});
  assert.equal(changed.variables.size,0);
  const home=mkdtempSync(join(tmpdir(),'ported-index-home-'));
  try {
    const actual=native({profileHome:home});
    assert.deepEqual(actual.graph.release,ref.release);
    assert.deepEqual(actual.gateway,[true,true]);
    const moduleRows=ref.rows([web,mods],actual.graph);
    const at=actual.rows.findIndex(r=>r.kind==='script'&&r.placement==='head');
    assert.ok(at>=0);
    assert.deepEqual(actual.rows.slice(at,at+moduleRows.length),moduleRows);
    const peers=ref.rows([web,remote,plugin('client-ui-settings-account'),plugin('client-ui-theme')],actual.graph);
    for(const row of peers)assert.ok(actual.rows.some(item=>JSON.stringify(item)===JSON.stringify(row)));
    assert.deepEqual(actual.rows.slice(0,2),peers.slice(0,2));
  } finally {rmSync(home,{recursive:true,force:true});}
});

// Exercise the complete upstream loader and its actual child IPC, including
// asynchronous service readiness. Point these variables at the pinned Windows
// distribution's immutable runtime and Electron executable on the comparison PC.
async function originalReady(home, runtimeDir, executable) {
  const profile=join(home,'profiles','desktop');
  const hostEntry=join(runtimeDir,'node_modules','@deepseek-ai','dsh-desktop-host','lib','index.js');
  const child=spawn(executable,['--expose-internals',hostEntry,runtimeDir,profile,''],{
    cwd:profile,env:{...process.env,DSH_HOME:home,ELECTRON_RUN_AS_NODE:'1'},stdio:['ignore','ignore','pipe','ipc'],
  });
  let output='';
  child.stderr.setEncoding('utf8');
  child.stderr.on('data',text=>{output=(output+text).slice(-8192);});
  const closed=new Promise(resolve=>child.once('close',resolve));
  let deadline;
  try {
    return await new Promise((resolve,reject)=>{
      const fail=e=>reject(e instanceof Error?e:Error(String(e)));
      child.once('error',fail);
      child.once('exit',code=>fail('reference Host exited '+code+' '+output));
      deadline=setTimeout(()=>fail('reference Host did not become ready. '+output),120000);
      child.on('message',m=>{
        if(m?.type==='starting') child.send({type:'desktop-auth',secret:randomBytes(32).toString('base64url')},err=>{if(err)fail(err);});
        if(m?.type==='fatal')fail(m.message);
        if(m?.type==='ready')resolve(m.injections);
      });
    });
  } finally {
    clearTimeout(deadline);
    const kill=setTimeout(()=>child.kill(),4000);
    if(child.connected)child.send({type:'shutdown'},()=>{});
    try {await closed;} finally {clearTimeout(kill);}
  }
}

test('pinned Windows desktop distribution emits the same ordered built-in rows as the native default profile',{
  skip: process.platform!=='win32'||!process.env.DSH_INDEX_REFERENCE_RUNTIME||!process.env.DSH_INDEX_REFERENCE_EXECUTABLE,
},async()=>{
  const ref=reference(),home=mkdtempSync(join(tmpdir(),'ported-index-original-'));
  try {
    const nativeProfile=native({profileHome:home});
    const original=await originalReady(home,process.env.DSH_INDEX_REFERENCE_RUNTIME,process.env.DSH_INDEX_REFERENCE_EXECUTABLE);
    function producerRows(table) {
      const graph=table.find(r=>r.kind==='global'&&r.name==='__DSH_BOOT__')?.value;
      assert.deepEqual(graph?.release,ref.release,'the installed distribution must match the source revision');
      const expected=ref.rows([plugin('host-webserver'),plugin('client-modules')],graph);
      const at=table.findIndex(r=>r.kind==='script'&&r.placement==='head'&&r.text===expected[0].text);
      assert.ok(at>=0);
      assert.deepEqual(table.slice(at,at+expected.length),expected);
      // The application assets are compiled independently. Both producers must
      // group the actual graph's URLs exactly as its original bootInjections does.
      return [...table.slice(0,at),'client-modules',...table.slice(at+expected.length)];
    }
    assert.deepEqual(producerRows(nativeProfile.rows),producerRows(original));
  } finally {rmSync(home,{recursive:true,force:true});}
});
