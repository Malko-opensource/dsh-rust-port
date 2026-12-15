import assert from 'node:assert/strict';
import * as fs from 'node:fs';
import * as files from 'node:fs/promises';
import * as crypto from 'node:crypto';
import * as path from 'node:path';
import * as timers from 'node:timers/promises';
import {tmpdir} from 'node:os';
import {z} from 'zod';
import {pinnedCommonJs} from './reference-ts.mjs';
import {configurationPath} from './desktop-settings-failure.mjs';
import {referenceBytes} from './reference-values.mjs';
import {launchers,userDataArgument} from './desktop-user-data.mjs';
import {settingsPaths} from './desktop-settings.mjs';

function oracle(manifest) {
  const packages = new Map([
    ['@deepseek-ai/dsh-atomic-write','packages/util/atomic-write/src/index.ts'],
    ['@deepseek-ai/dsh-error','packages/util/error/src/index.ts'],
  ]);
  const modules = new Map(Object.entries({'node:fs/promises':files,'node:fs':fs,'node:crypto':crypto,'node:path':path,
    'node:timers/promises':timers,zod:{z}}).map(([k,v])=>[k,()=>v]));
  const load = pinnedCommonJs(manifest,packages,modules);
  return Object.assign({},...settingsPaths.map(load),load(configurationPath));
}

export function desktopSettingsFixture(manifest) {
  const sources=new Map(launchers.map(p=>[p,referenceBytes(manifest.adapted.find(row=>row.path===p))]));
  return {switch:userDataArgument(sources),relative:new (oracle(manifest).DesktopSettingsFile)('').path};
}

async function runOriginal(api,c) {
  const file=new api.DesktopSettingsFile(c.home);
  const channels=new api.DesktopUpdateSettings(c.home);
  async function inspect() {
    const r=await channels.load();
    if(r.kind==='error')return {error:r.error.problem};
    const {kind,...ready}=r;
    return {ok:ready};
  }
  async function save(f){
    try{await f();return {ok:null};}catch(e){if(!(e instanceof api.DesktopSettingsFileError))throw e;return {error:e.problem};}
  }
  const before=await inspect();
  let popup=null,state=null,operation=null;
  if(c.op==='open'||c.op==='open-save'){
    popup=(await api.readDesktopSettings(c.home)).updates.allowTestAuthPopupWindow;
    const r=await channels.load();
    state=r.kind==='ready'?{channel:r.channel,unlocked:r.unlocked,changing:false}
      :{channel:null,unlocked:false,changing:false,error:api.configurationFailure(r.error)};
    if(c.op==='open-save')operation=await save(()=>channels.save('nightly'));
  }else if(c.op==='save')operation=await save(()=>channels.save('nightly'));
  else if(c.op==='parallel')operation=await Promise.all([
    save(()=>file.saveUpdates({allowTestAuthPopupWindow:true})),save(()=>channels.save('nightly'))]);
  return {before,after:await inspect(),popup,state,operation};
}

function cases() {
  const items=[];
  const add=(name,op,raw,layout)=>items.push({name,op,raw,layout});
  add('read leaves missing file absent','read');
  add('initialize missing','open');
  add('save without initialization','save');
  add('initialize then save with stable startup snapshot','open-save');
  for (const [name,raw] of Object.entries({
    'version only':'{"version":"1"}','blank legacy':'{}','unknown fields only':'{"extra":"kept"}',
    'legacy nightly':'{"x":1,"updates":{"custom":4,"channelUnlocked":true,"channel":"nightly","allowTestAuthPopupWindow":true}}',
    'locked nightly':'{"version":"1","updates":{"channel":"nightly"}}',
    'unlocked nightly':'{"version":"1","updates":{"channel":"nightly","channelUnlocked":true}}',
    'bad channel with consent':'{"updates":{"channel":"preview","allowTestAuthPopupWindow":true}}',
    'bad popup with valid channel':'{"version":"1","updates":{"channel":"nightly","channelUnlocked":true,"allowTestAuthPopupWindow":1}}',
    'invalid unlock':'{"version":"1","updates":{"channelUnlocked":null}}','two invalid fields':'{"updates":{"channel":false,"channelUnlocked":17}}',
    'bad json':'{private setting','array':'[]','null':'null','wrong version':'{"version":1}',
    'future version':'{"version":"9"}','bad updates':'{"updates":null}','bom':'\ufeff{}',
    'replace malformed UTF-8':Buffer.from([123,34,120,34,58,34,0xff,34,125]),
    'duplicate keys and JS number formatting':'{"2":false,"10":true,"2":3,"updates":{},"values":[1e19,-0,1e400,3.0,"🎨"],"unpaired":"\\ud800"}',
    'loose object boundaries':'{"__proto__":{"drop":1},"extra":{"__proto__":1},"updates":{"__proto__":5,"extra":[{"value":"\\u0000"}]}}',
  }))add(name,'open',raw);
  add('repair invalid channel only','save','{"x":true,"updates":{"allowTestAuthPopupWindow":"invalid","channel":1}}');
  add('refuse corrupt save','save','{"updates":42}');
  add('preserve concurrent patches','parallel','{"version":"1","updates":{"allowTestAuthPopupWindow":false,"channel":"stable","channelUnlocked":false,"future":4},"root":5}');
  add('preserve live writer and record warning','save','{"version":"1"}','busy');
  add('unreadable settings','open',undefined,'directory');
  add('unusable parent','open',undefined,'parent-file');
  if(process.platform==='win32')add('uncertain atomic replacement of read-only settings','save','{"version":"1"}','read-only');
  return items;
}
function prepare(api,home,c){
  fs.mkdirSync(home,{recursive:true});
  const target=new api.DesktopSettingsFile(home).path;
  if(c.layout==='parent-file'){fs.writeFileSync(path.dirname(target),'keep');return target;}
  if(c.raw!==undefined||c.layout){
    fs.mkdirSync(path.dirname(target),{recursive:true});
    if(c.layout==='directory')fs.mkdirSync(target);
    else if(c.raw!==undefined)fs.writeFileSync(target,c.raw);
  }
  if(c.layout==='read-only')fs.chmodSync(target,0o444);
  if(c.layout==='busy')fs.writeFileSync(target+'.lock',String(process.pid)+'\n');
  return target;
}
function filesAfter(target){
  if(!fs.statSync(path.dirname(target),{throwIfNoEntry:false})?.isDirectory())return null;
  const entries={};
  for(const name of fs.readdirSync(path.dirname(target)).sort()){
    const file=path.join(path.dirname(target),name);
    if(fs.statSync(file).isDirectory()){entries[name]={directory:true};continue;}
    if(file===target+'.save.jsonl'){
      entries[name]=fs.readFileSync(file,'utf8').trim().split('\n').map(line=>{
        const {time,path:p,reason,...event}=JSON.parse(line);
        assert.ok(Number.isFinite(Date.parse(time)));assert.equal(p,target);assert.ok(reason);
        return event;
      });
    }else entries[name]=fs.readFileSync(file).toString('base64');
  }
  return entries;
}
export async function compareDesktopSettings(manifest,run){
  const api=oracle(manifest),root=fs.mkdtempSync(path.join(tmpdir(),'dsh-settings-'));
  const all=cases(),native=[],expected=[],snapshot=[];
  try{
    for(const [i,c] of all.entries()){
      const home=path.join(root,'source',String(i)),ported=path.join(root,'native',String(i));
      const origFile=prepare(api,home,c),nativeFile=prepare(api,ported,c);
      const result=await runOriginal(api,{...c,home});
      if(c.layout==='read-only')assert.equal(result.operation.error?.effect,'unknown',c.name);
      if(c.layout==='busy')assert.equal(result.operation.error?.effect,'unchanged',c.name);
      expected.push(result);
      snapshot.push([filesAfter(origFile),nativeFile]);
      native.push({op:c.op,home:ported});
    }
    const actual=run(native);
    assert.equal(actual.length,all.length);
    for(const [i,c] of all.entries()){
      assert.deepEqual(actual[i],expected[i],c.name);
      assert.deepEqual(filesAfter(snapshot[i][1]),snapshot[i][0],c.name+' file effects');
    }
    return all.map(c=>c.name);
  }finally{fs.rmSync(root,{recursive:true,force:true});}
}

