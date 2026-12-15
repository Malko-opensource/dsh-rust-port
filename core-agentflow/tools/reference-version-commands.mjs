import { compareConfigDumps } from './reference-config-dump.mjs';
import assert from 'node:assert/strict';
import * as fs from 'node:fs';
import * as files from 'node:fs/promises';
import {spawnSync,execFile} from 'node:child_process';
import {createHash,randomBytes} from 'node:crypto';
import {tmpdir} from 'node:os';
import {basename,dirname,join} from 'node:path';
import {promisify} from 'node:util';
import {runInNewContext} from 'node:vm';
import {setTimeout as wait} from 'node:timers/promises';
import semver from 'semver';
import {evaluateDeclarations} from './reference-declarations.mjs';

const execFileAsync=promisify(execFile);
const cliSource='apps/cli/src/plugin.ts';
const policySource='packages/boot/app-boot/src/profile-compatibility.ts';
const atomicSource='packages/util/atomic-write/src/index.ts';

function references(adapted,home,runtime) {
  let stdout='',stderr='';
  const mockProcess={pid:process.pid,platform:process.platform,kill:process.kill.bind(process),
    stdout:{write:s=>{stdout+=s;}},stderr:{write:s=>{stderr+=s;}}};
  const context={...files,...Object.fromEntries(['existsSync','readFileSync','mkdirSync','writeFileSync'].map(k=>[k,fs[k]])),
    process:mockProcess,createHash,randomBytes,wait,basename,dirname,join,parse:semver.parse,
    getDshRuntimeVersion:()=>runtime, resolveDshHome:()=>home};
  evaluateDeclarations(adapted,{
    'packages/util/error/src/index.ts':['HarnessError'],
    [atomicSource]:['WINDOWS_TRANSIENT_RENAME_ERRORS','WINDOWS_RENAME_RETRY_INITIAL_MS','WINDOWS_RENAME_RETRY_MAX_MS','WINDOWS_RENAME_RETRY_LIMIT','isTransientWindowsRenameError','renameAtomicTemp','writeFileAtomic','isLockContention','holderExited','readLockRecord','takeOverExitedLock','LOCK_RETRY_INITIAL_MS','LOCK_RETRY_MAX_MS','DEFAULT_LOCK_WAIT_MS','FileLockError','withFileLock'],
    [policySource]:['PROFILE_COMPATIBILITY_FILENAME','PACKAGE_NAME','isVersionList','isExactPluginVersion','validatePluginVersionExemption','readProfileCompatibility','setProfileVersionExemption'],
    'packages/util/official-bundles/src/bundles.ts':['PROFILE_TEMPLATES','DEFAULT_PROFILE_BUNDLES'],
    'packages/boot/app-boot/src/profile.ts':['PROFILES_DIR','PROFILE_PATCH_FILENAME','PROFILE_PATCH_TEMPLATE','PROFILE_PNPM_WORKSPACE','resolveProfileDir','initProfile'],
    [cliSource]:['requireDesktopProfile','versionCommand','runPlugin'],
  },context);
  const [run,lock,write]=runInNewContext('[runPlugin,withFileLock,writeFileAtomic]',context);
  return {async invoke(profile,args){stdout='';stderr='';const status=await run(profile,args);return {status,stdout,stderr};},lock,write};
}

export function referenceAtomicFiles(adapted) {
  const {lock, write} = references(adapted, '', '');
  return {withFileLock:lock, writeFileAtomic:write};
}

function buildCli(root,dir,crate) {
  const result=spawnSync('cargo',['build','--locked','--manifest-path',crate+'/Cargo.toml','--bin','dsh','--message-format=json'],{cwd:root,encoding:'utf8',maxBuffer:64*1024*1024});
  if(result.error)throw result.error;
  if(result.status!==0)throw Error(result.stderr+'\n'+result.stdout);
  const output=result.stdout.trim().split('\n').map(line=>JSON.parse(line)).findLast(v=>v.target?.name==='dsh' && v.executable);
  assert.ok(output?.executable,crate+' CLI executable');
  const dest=join(dir,crate+'-dsh.exe');
  fs.copyFileSync(output.executable,dest);
  return dest;
}

const snapshot=(home,profile)=>Object.fromEntries(['package.json','cordis.patch.yml','pnpm-workspace.yaml','compatibility.json'].flatMap(name=>{
  const path=join(home,'profiles',profile,name);
  return fs.existsSync(path)?[[name,fs.readFileSync(path,'utf8')]]:[];
}));
function captured(cli,home,args) {
  const r=spawnSync(cli,args,{env:{...process.env,DSH_HOME:home},encoding:'utf8',timeout:30000});
  if(r.error)throw r.error;
  return {status:r.status,stdout:r.stdout,stderr:r.stderr};
}

export async function compareVersionCommands(adapted,root,runtime) {
  const tmp=fs.mkdtempSync(join(tmpdir(),'dsh-version-cli-'));
  try {
    const native=join(tmp,'native'),refHome=join(tmp,'ref');
    const desktop=buildCli(root,tmp,'desktop'),standalone=buildCli(root,tmp,'runtime');
    const ref=references(adapted,refHome,runtime);
    const adjust=(r,home)=>({...r,stderr:r.stderr.split(home).join('<home>')});
    const version=captured(desktop,native,['--version']);
    assert.deepEqual(version,{status:0,stdout:runtime+'\n',stderr:''});
    let cases=0;
    const run=async(profile,...args)=>{
      const want=await ref.invoke(profile,args);
      const got=captured(desktop,native,['plugin','--profile',profile,...args]);
      assert.deepEqual(adjust(got,native),adjust(want,refHome),JSON.stringify([profile,...args]));
      assert.deepEqual(snapshot(native,profile),snapshot(refHome,profile));
      cases++;
    };
    const grant=(key,v=runtime)=>['allow-version',key,'--dsh-version',v,'--accept-risk'];
    for(const profile of ['web','sdk-minimal','custom'])await run(profile,'version-exemptions');
    await run('desktop','version-exemptions');
    for(const home of [refHome,native]) {
      const desk=join(home,'profiles','desktop');fs.mkdirSync(desk,{recursive:true});
      fs.writeFileSync(join(desk,'package.json'),'{"private":true}\n');
    }
    for(const args of [
      ['version-exemptions'],grant('@example/p@1.2.3+build'),grant('z@1.0.0'),grant('a@1.0.0'),grant('z@1.0.0'),
      ['version-exemptions'],['revoke-version','z@1.0.0','--dsh-version','0.0.0'],
      ['revoke-version','z@1.0.0','--dsh-version='+runtime],
      ['allow-version','p@1.0.0','--dsh-version',runtime],grant('p@1.0.0','0.0.1'),grant('p@v1.2.3'),
      ['allow-version','p@1.0.0','--dsh-version'],['allow-version','p@1.0.0','--accept-risk','--accept-risk'],
      ['version-exemptions','x'],['revoke-version','a@1.0.0','--accept-risk'],['version-exemptions'],
    ])await run('desktop',...args);
    assert.equal(captured(standalone,native,['plugin','--profile','desktop','version-exemptions']).status,1);
    const nativeCustom=join(native,'profiles','custom','compatibility.json');
    const refCustom=join(refHome,'profiles','custom','compatibility.json');
    for(const path of [nativeCustom,refCustom])fs.writeFileSync(path+'.lock',String(process.pid)+'\n');
    try {await run('custom',...grant('held@1.0.0'));} finally {for(const path of [nativeCustom,refCustom])fs.rmSync(path+'.lock',{force:true});}
    const malformed='{"ok@1.0.0":["2.0.1"],"bad\\ud800":[],"invalid@1.0.0":["\\ud800"],"12":[],"2":[]}\n';
    for(const path of [nativeCustom,refCustom])fs.writeFileSync(path,malformed);
    await run('custom','version-exemptions');
    await run('custom',...grant('ok@1.0.0'));
    assert.equal(fs.readFileSync(nativeCustom,'utf8'),malformed);

    // Hold the original writer's compatibility lock. Observe the native command acquire its outer
    // manifest lock, then commit an independent record; the native read must occur after release.
    fs.writeFileSync(nativeCustom,'{}\n');
    let pending;
    await ref.lock(nativeCustom,async()=>{
      pending=execFileAsync(desktop,['plugin','--profile','custom',...grant('native@1.0.0')],{env:{...process.env,DSH_HOME:native},timeout:20000});
      pending.catch(()=>{}); // Assertions below still await and propagate the process outcome.
      const deadline=Date.now()+15000,outer=join(dirname(nativeCustom),'package.json.lock');
      while(!fs.existsSync(outer) && Date.now()<deadline)await wait(8);
      assert.ok(fs.existsSync(outer),'native command holds the outer manifest lock');
      await ref.write(nativeCustom,JSON.stringify({'original@2.0.0':[runtime]},null,2)+'\n',{mode:0o600});
    });
    await pending;
    assert.deepEqual(JSON.parse(fs.readFileSync(nativeCustom,'utf8')),{'original@2.0.0':[runtime],'native@1.0.0':[runtime]});
    const retired=spawnSync(process.execPath,['-e','process.stdout.write(String(process.pid))'],{encoding:'utf8'});
    assert.equal(retired.status,0);
    fs.writeFileSync(nativeCustom+'.lock',retired.stdout+'\n');
    assert.equal(captured(desktop,native,['plugin','--profile','custom',...grant('next@1.0.0')]).status,0);
    assert.ok(!fs.existsSync(nativeCustom+'.lock'));
    assert.ok(!fs.readdirSync(dirname(nativeCustom)).some(n=>n.includes('.takeover-') || n.endsWith('.tmp')));
    const configDumps=compareConfigDumps(adapted,tmp,desktop,standalone,runtime);
    return {configDumps,referenceCommands:cases,crossProcessHandoff:true,exitedWriterTakeover:true};
  } finally {fs.rmSync(tmp,{recursive:true,force:true});}
}
