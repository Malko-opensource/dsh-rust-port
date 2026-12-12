import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import test from 'node:test';
import {packageIntegrity,updaterInput} from './desktop-release-eligibility.mjs';
import {downloadContract,downloadTarget,nsisInput,providerInput,verifyDownloadInputs} from './desktop-update-download.mjs';

const read=path=>readFileSync(new URL('../'+path,import.meta.url),'utf8');
test('the pinned updater binds the executable selection, checksum and signature stage',()=>{
  const provider=read(providerInput),nsis=read(nsisInput);
  const lock='\n  electron-updater@6.8.9:\n    resolution: {integrity: '+packageIntegrity+'}';
  assert.equal(verifyDownloadInputs(read(updaterInput),provider,nsis,lock),read(downloadTarget));
  assert.throws(()=>downloadContract(provider,nsis.replace('await this.verifySignature(destinationFile)','await skip()')),/signature rules/);
  assert.throws(()=>downloadContract(provider.replace('n.includes(process.arch)','true'),nsis),/selection/);
});

test('the original Windows selector prefers the architecture-specific executable',async()=>{
  const [{default:ts},{runInNewContext}]=await Promise.all([import('typescript'),import('node:vm')]);
  const raw=read(providerInput),tree=ts.createSourceFile(providerInput,raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const fn=tree.statements.find(node=>ts.isFunctionDeclaration(node)&&node.name?.text==='findFile');
  const find=runInNewContext('('+fn.getText()+')',{process:{arch:'x64'}});
  const releases=['manual.txt','app-arm64.exe','app-x64.EXE'].map(file=>({
    url:new URL(file,'https://example.invalid/'),info:{url:file},
  }));
  assert.equal(find(releases,'exe'),releases[2]);
  assert.equal(find(releases.slice(0,2),'exe'),releases[1]);
});

test('the native handoff uses the original quiet installation and forced restart arguments', async () => {
  const [{default:ts},{runInNewContext}]=await Promise.all([import('typescript'),import('node:vm')]);
  const raw=read(nsisInput), tree=ts.createSourceFile(nsisInput,raw,ts.ScriptTarget.Latest,true,ts.ScriptKind.JS);
  const nsis=tree.statements.find(node=>ts.isClassDeclaration(node)&&node.name?.text==='NsisUpdater');
  const method=nsis.members.find(node=>ts.isMethodDeclaration(node)&&node.name.getText(tree)==='doInstall');
  const original=runInNewContext('({'+method.getText(tree)+'}).doInstall');
  let launch;
  const installer={
    installerPath:'prepared.exe',
    spawnLog(executable,args) { launch=[executable,Array.from(args)]; return Promise.resolve(); },
  };
  assert.equal(original.call(installer,{isSilent:true,isForceRunAfter:true,isAdminRightsRequired:false}),true);
  const target=read(downloadTarget);
  const compiledArgs=JSON.parse(target.match(/INSTALL_ARGS: \[&str; 3\] = (\[.+\]);/u)[1]);
  assert.deepEqual(launch,['prepared.exe',compiledArgs]);
});
