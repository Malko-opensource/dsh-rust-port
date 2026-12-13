import assert from 'node:assert/strict';
import {spawn,spawnSync} from 'node:child_process';
import {mkdirSync,writeFileSync,rmSync,mkdtempSync,readdirSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {createInterface} from 'node:readline';
import {pathToFileURL} from 'node:url';
import ts from 'typescript';
import {evaluateDeclarations} from './reference-declarations.mjs';
import {runInNewContext} from 'node:vm';
import {referenceBytes} from './reference-values.mjs';
import {persistenceSources} from './session-lease.mjs';

export async function originalWindowsLease(adapted,working){
  const context={};
  evaluateDeclarations(adapted,{[persistenceSources('lease')[1]]:['LEASE_FILENAME']},context);
  const filename=runInNewContext('LEASE_FILENAME',context);
  const source=referenceBytes(adapted.find(r=>r.path===persistenceSources('win32')[1])).toString('utf8');
  const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2022,module:ts.ModuleKind.ESNext}}).outputText;
  const specifier="import('koffi')";
  if(js.split(specifier).length!==2)throw Error('missing original Windows native binding');
  const file=join(working,'original-win32.mjs');
  writeFileSync(file,js.replace(specifier,'import('+JSON.stringify(import.meta.resolve('koffi'))+')'));
  const api=await import(pathToFileURL(file).href);
  return {
    claim:async dir=>api.acquireLockHandleWin32(join(dir,filename)),
    release:handle=>api.releaseLockHandleWin32(handle),
  };
}
function fixture(root){
  const build=spawnSync('cargo',['build','--quiet','--locked','--message-format=json','--manifest-path','runtime/Cargo.toml','--example','session_lease'],{cwd:root,encoding:'utf8',maxBuffer:32<<20});
  if(build.status!==0)throw Error(build.stderr||build.error?.message||'failed to build lease fixture');
  const target=build.stdout.trim().split('\n').map(line=>JSON.parse(line)).find(n=>n.target?.name==='session_lease'&&n.executable);
  if(!target)throw Error('missing native lease fixture');
  return target.executable;
}
async function hold(exe,dir){
  const child=spawn(exe,[dir,'hold'],{stdio:['pipe','pipe','inherit'],windowsHide:true});
  const ended=new Promise((resolve,reject)=>{child.once('error',reject);child.once('exit',(status,signal)=>resolve({status,signal}));});
  const lines=createInterface({input:child.stdout});
  let timer;
  try{
    const next=new Promise(resolve=>lines.once('line',resolve));
    assert.equal(await Promise.race([next,ended,new Promise((_,reject)=>{timer=setTimeout(()=>reject(Error('native lease wait timed out')),20000);})]),'HELD');
  }catch(e){child.kill();await ended;throw e;}finally{clearTimeout(timer);lines.close();}
  return {finish:async crash=>{
    if(child.exitCode===null&&child.signalCode===null){if(crash)child.kill();else child.stdin.end('\n');}
    const result=await ended;if(!crash)assert.equal(result.status,0);
  }};
}

export async function compareSessionLeases(adapted,root){
  const temp=mkdtempSync(join(tmpdir(),'session-ownership-'));
  try{
    const original=await originalWindowsLease(adapted,temp);
    const exe=fixture(root);
    const dir=join(temp,'DémO-한글'), same=join(temp,'DÉMO-한글');
    mkdirSync(dir,{recursive:true});
    const probe=dir=>{
      const p=spawnSync(exe,[dir,'probe'],{encoding:'utf8',timeout:20000});
      if(p.status!==0)throw Error(p.stderr||p.error?.message||'native probe failed');
      return p.stdout.trim();
    };
    let handle=await original.claim(dir);
    try{assert.equal(probe(same),'OWNED');assert.equal(probe(join(temp,'other')),'HELD');}
    finally{await original.release(handle);}
    assert.equal(probe(dir),'HELD');
    for(const crashed of [false,true]){
      const native=await hold(exe,dir);
      try{
        await assert.rejects(original.claim(same),e=>e.code==='EBUSY');
        assert.deepEqual(readdirSync(dir),[]);
      }finally{await native.finish(crashed);}
      handle=await original.claim(same);await original.release(handle);
    }
    return {originalBlocksNative:true,nativeBlocksOriginal:true,caseFold:true,otherSession:true,gracefulRelease:true,processExit:true};
  }finally{rmSync(temp,{force:true,recursive:true});}
}
