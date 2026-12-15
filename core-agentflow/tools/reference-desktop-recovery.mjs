import assert from 'node:assert/strict';
import * as fs from 'node:fs';
import {tmpdir} from 'node:os';
import {basename,dirname,join,resolve,sep} from 'node:path';
import {runInNewContext} from 'node:vm';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {pinnedCommonJs} from './reference-ts.mjs';
import {recoveryPaths} from './desktop-recovery.mjs';
import {localePath} from './desktop-locale.mjs';

const timestamp=1_746_000_000_000;
const patch='cordis.patch.yml';
const profile='packages/boot/app-boot/src/profile.ts';
const plugins='packages/boot/app-boot/src/profile-plugins.ts';

// Compare on separate temporary trees. Every case is checked again after
// repair because rejection can follow a successful patch rename.
export async function compareDesktopRecovery(manifest,run){
  class Clock extends Date {static now(){return timestamp;}}
  const ctx={...fs,join,resolve,dirname,sep,Error,Date:Clock,PROFILE_PATCH_FILENAME:patch};
  evaluateDeclarations(manifest.adapted,{
    [profile]:['readProfileManifest','writeProfileManifest','LINK_PROJECTION_DIR','pointsInto','symlinksUnder','removeLinkProjections'],
    [plugins]:['writeProfileBundles'],
    [recoveryPaths.sanitize]:['sanitizeProfile'],
    [recoveryPaths.project]:['WORKSPACE_SETTINGS','CORE_BUILD_PACKAGE','workspaceFile','migrateProfileSettings'],
  },ctx);
  const oracle=pinnedCommonJs(manifest,new Map());
  const locale=oracle(localePath);
  const dialogContext={Error,AggregateError,formatDesktopMessage:locale.formatDesktopMessage,
    clearTimeout,setTimeout:fn=>setTimeout(fn,0),console:{error(){}}};
  evaluateDeclarations(manifest.adapted,{
    [recoveryPaths.recovery]:['CRASH_REPORT_WAIT_MS','DETAIL_BUDGET','DETAIL_TAIL_LINES','reportLine','dialogDetail','DesktopFatalRecovery'],
  },dialogContext);
  dialogContext.desktopErrorState=oracle('apps/desktop/src/startup-error.ts').desktopErrorState;
  const Original=runInNewContext('DesktopFatalRecovery',dialogContext);
  const root=fs.mkdtempSync(join(tmpdir(),'desktop-recovery-'));
  const cases=[], expected=[], checks=[];
  function pair(kind){return ['original','native'].map(side=>join(root,side,kind));}
  const bundles=['first','second'];
  const saved=patch+'.bak-'+timestamp;
  const layouts=['missing','patch only','unknown fields','two collisions','invalid manifest','empty list','read only','second recovery'];
  try {
    for(const layout of layouts){
      const [source,target]=pair(layout);
      for(const dir of [source,target]){
        if(layout==='missing') continue;
        fs.mkdirSync(dir,{recursive:true});
        if(layout!=='second recovery') fs.writeFileSync(join(dir,patch),Buffer.from([0xff,0x3a,0x0a,0x00]));
        if(layout!=='patch only'){
          const data={dependencies:{third:'1.2.3'},custom:{'10':true,'2':false,lone:'\ud800'},dsh:{meta:true,profile:{test:null,bundles:['plugin']}}};
          fs.writeFileSync(join(dir,'package.json'),layout==='invalid manifest'?'{broken':JSON.stringify(data));
        }
        if(layout==='two collisions')for(const file of [saved,saved+'-1']) fs.writeFileSync(join(dir,file),'retained');
        if(layout==='read only')fs.chmodSync(join(dir,'package.json'),0o444);
      }
      const next=layout==='empty list'?[]:bundles;
      try {const result=ctx.sanitizeProfile('test',source,next);expected.push({ok:true,backup:result?basename(result):null});}
      catch {expected.push({ok:false});}
      cases.push({kind:'repair',dir:target,bundles:next,timestamp});
      checks.push(()=>{
        function snapshot(dir){return fs.existsSync(dir)?fs.readdirSync(dir).sort().map(file=>[file,fs.readFileSync(join(dir,file)).toString('hex')]):[];}
        assert.deepEqual(snapshot(target),snapshot(source),layout);
      });
    }
    // Exercise migration through the normal Rust desktop profile open.
    const defaults=runInNewContext('workspaceFile()',ctx);
    const legacy=defaults+'strictDepBuilds: true\nallowBuilds:\n  node-pty: true\n  koffi: true\n  fs-ext: true\n  "@deepseek-ai/dsh-subprocess-local": true\n  \'@google/genai\': false\n  protobufjs: false\n  node-addon-require-builtin: false\n';
    for(const [index,text] of [legacy,legacy.replaceAll('\n','\r\n'),legacy+'# mine\n',defaults].entries()){
      const [source,target]=pair('migration'+index);
      const dir=join(target,'profiles','desktop');
      for(const base of [source,dir]){fs.mkdirSync(base,{recursive:true});fs.writeFileSync(join(base,'pnpm-workspace.yaml'),text);}
      for(const base of [source,dir]){
        const old=join(base,'.dsh-module-fallback','node_modules','legacy');
        const installed=join(base,'installed'), scoped=join(base,'node_modules','@scope');
        for(const folder of [old,installed,scoped]) fs.mkdirSync(folder,{recursive:true});
        fs.symlinkSync(old,join(scoped,'obsolete'),'junction');
        fs.symlinkSync(installed,join(scoped,'current'),'junction');
        fs.writeFileSync(join(installed,'marker'),'keep');
      }
      ctx.migrateProfileSettings(source);ctx.removeLinkProjections(source);
      expected.push(true);cases.push({kind:'boot',home:target});
      checks.push(()=>{
        for(const relative of [join('.dsh-module-fallback'),join('node_modules','@scope','obsolete'),join('node_modules','@scope','current','marker')]){
          assert.equal(fs.lstatSync(join(dir,relative),{throwIfNoEntry:false})!==undefined,fs.lstatSync(join(source,relative),{throwIfNoEntry:false})!==undefined);
        }
      });
      checks.push(()=>assert.equal(fs.readFileSync(join(dir,'pnpm-workspace.yaml'),'utf8'),fs.readFileSync(join(source,'pnpm-workspace.yaml'),'utf8')));
    }
    for(const language of ['en','ko','zh'])for(const status of ['pending','ready','failed']){
      for(const error of ['startup failed','listen EADDRINUSE','listen EADDRINUSE_found','a\r\nb\rc\u2028d\u2029e\nf\ng\nh\ni\nj','🎧'.repeat(730)]){
        const path='C:\\Reports\\$1 안녕.log',messages=locale.resolveDesktopLocale(language).messages;
        let options;
        const original=new Original({
          messages:()=>messages,writeReport:()=>status==='pending'?new Promise(()=>{}):Promise.resolve(status==='ready'?path:undefined),
          show:async value=>{options=value;return {response:0};},stop:async()=>{},exit(){},
        });
        await original.report(new Error(error),'main');
        const {title,message,detail,buttons,defaultId,cancelId}=options;
        expected.push({title,message,detail,buttons:[...buttons],defaultId,cancelId});
        cases.push({kind:'dialog',language,status,path,error});
      }
    }
    assert.deepEqual(run(cases),expected);
    for(const check of checks)check();
    return {profileRepairs:layouts.length,launchMigrations:4,dialogs:cases.length-layouts.length-4};
  }finally{
    for(const side of ['original','native']){
      const file=join(root,side,'read only','package.json');
      if(fs.existsSync(file))fs.chmodSync(file,0o600);
    }
    fs.rmSync(root,{recursive:true,force:true});
  }
}
