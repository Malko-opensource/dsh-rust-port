import assert from 'node:assert/strict';
import {runInNewContext} from 'node:vm';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {fileToolRoot} from './patch-admission.mjs';
import {patchRoot} from './fs-patch.mjs';

class ReplayFsError extends Error {
  constructor(message,code,options) { super(message,options);this.name='FsError';this.code=code; }
}

function originals(adapted, FsError=ReplayFsError) {
  function load(path,imports) {
    const entry=adapted.find(row=>row.path===path);
    const js=ts.transpileModule(referenceBytes(entry).toString('utf8'),{compilerOptions:{
      module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,
    }}).outputText;
    const exports={};
    const require=spec=>{
      if(!Object.hasOwn(imports,spec))throw Error('unbound patch reference import '+spec);
      return imports[spec];
    };
    runInNewContext(js,{exports,require},{filename:path});
    return exports;
  }
  const parser=load(patchRoot+'parse.ts',{}), updater=load(patchRoot+'apply.ts',{});
  const shared={
    '@deepseek-ai/dsh-fs':{FsError},'@deepseek-ai/dsh-fs-patch':{...parser,...updater},
    '@deepseek-ai/dsh-util-values':{assertNever(){throw Error('invalid original patch operation');}},
    '../session-cwd.ts':{async sessionResolveOptions(ctx,exec){return {cwd:ctx.cwd(),signal:exec.signal};}},
  };
  shared['../error.ts']=load(fileToolRoot+'error.ts',shared);
  for(const name of ['plan','preflight','execute']) shared['./'+name+'.ts']=load(fileToolRoot+'patch/'+name+'.ts',shared);
  return {FsError,execute:load(fileToolRoot+'patch/index.ts',shared).executePatch,apply:updater.applyHunks};
}

const pack=(...ops)=>['*** Begin Patch',...ops,'*** End Patch'].join('\n');
const add=(p,t='new')=>'*** Add File: '+p+'\n+'+t;
const update=(p,a='old',b='new')=>'*** Update File: '+p+'\n-'+a+'\n+'+b;
const remove=p=>'*** Delete File: '+p;
const move=(p,d,a='old',b='new')=>'*** Update File: '+p+'\n*** Move to: '+d+'\n-'+a+'\n+'+b;

export function patchAdmissionCases() {
  const list=[];
  function scenario(patch,options={}) {list.push({patch,...options});}
  scenario('not a patch');
  scenario(pack()); scenario(pack(),{aborted:true});
  scenario(pack(add('first'),update('./first','new','next'),remove('first'),add('first','again')));
  scenario(pack(move('a','b'),update('b','new','end'),add('a')));
  scenario(pack(update('a'),update('./a','new','last'),remove('b')),{files:{b:'drop\n'}});
  scenario(pack(move('a','./a'),remove('link'),add('existing'),remove('missing'),add('otherwise-ok')),{aliases:{link:'a'},symlinks:['link'],files:{existing:'keep'}});
  scenario(pack(move('a','bad'),update('a','absent'),remove('no')),{faults:{'resolve:2':'FS_PERMISSION_DENIED','resolve:4':'FS_NOT_FOUND'}});
  scenario(pack(remove('no'),remove('a'),remove('a'),update('a')),{observations:{no:null}});
  scenario(pack(update('a'),add('b')),{files:{a:'old\r\n'},unconditional:true});
  scenario(pack(update('a','x\ud800'),add('unused')),{files:{a:'other'}});
  scenario(pack(update('a','🙂'.repeat(81)+'\ud800')));
  scenario(pack(update('a','🙂'.repeat(79)+'\ud800')));
  scenario(pack('*** Update File: a\n@@ absent\n-old\n+new'));
  scenario(pack(update('a'),add('b')),{files:{a:'old\0ignored'}});
  for(const op of [add('a'),remove('a'),update('a'),move('a','b')]) {
    scenario(pack(op),{types:{a:'directory'},unconditional:true});
    scenario(pack(op),{observations:{a:'stale'}});
  }
  scenario(pack(move('a','b'),update('a')),{files:{b:'existing'},observations:{b:false}});
  scenario(pack(update('a')),{observations:{a:false}});
  scenario(pack(update('a')),{observations:{a:null}});
  scenario(pack(remove('a'),add('a'),update('./a','new','last')));
  scenario(pack(remove('link')),{aliases:{link:'a'},symlinks:['link']});
  scenario(pack(update('link')),{aliases:{link:'a'},symlinks:['link']});
  for(const method of ['read','cwd','resolve','lstat','stat','editIntent','deleteIntent','writeIntent']) {
    const op=method==='lstat'||method==='deleteIntent'?remove('a'):method==='writeIntent'?add('b'):update('a');
    scenario(pack(op,add('b')),{faults:{[method+':1']:'FS_IO_ERROR'}});
    scenario(pack(op),{faults:{[method+':1']:'defect'}});
  }
  scenario(pack(add('b'),update('a')),{aborted:true});
  scenario(pack(add('b'),update('a')),{abortAfter:1});
  scenario(pack(add('b')),{abortAfter:1});
  for(const err of ['FS_ABORTED','FS_IO_ERROR','FS_STALE_VERSION','FS_SANDBOX_DENIED','defect']) {
    scenario(pack(add('b'),update('a'),add('c')),{faults:{'edit:1':err}});
  }
  scenario(pack(update('a'),add('b')),{faults:{'edit:1':'FS_IO_ERROR'},lostReply:'a'});
  scenario(pack(move('a','b'),add('c')),{faults:{'move:1':'FS_IO_ERROR'},lostReply:'a'});
  for(const err of ['FS_IO_ERROR','defect'])scenario(pack(update('a')),{faults:{'edit:1':'FS_IO_ERROR','stat:3':err}});
  scenario(pack(move('a','b'),add('c')),{partialMove:true});
  scenario(pack(update('a')),{faults:{'editIntent:2':'FS_IO_ERROR'}});
  scenario(pack(move('a','b')),{faults:{'stat:3':'FS_PERMISSION_DENIED'}});
  scenario(pack(add('나\ud800','x\udfff'),remove('나\ud800')));
  return list;
}

async function reference(api,c,observationApi) {
  const {FsError}=api;
  const calls=[],tape=[],occurrences=new Map();
  const files=new Map(Object.entries({a:'old\n',...c.files}).map(([p,text])=>[p,{text,version:'initial:'+p}]));
  const seen=new Map([...files].map(([key,v])=>[key,v.version]));
  for(const [key,v] of Object.entries(c.observations??{})){ if(v===false) seen.delete(key);else seen.set(key,v); }
  let sequence=0,mutations=0,aborted=!!c.aborted;
  const copy=v=>JSON.parse(JSON.stringify(v??null));
  function call(op,args,perform) {
    calls.push({op,args:copy(args)});
    const step={op};tape.push(step);
    const n=(occurrences.get(op)??0)+1;occurrences.set(op,n);
    try {
      const fault=c.faults?.[op+':'+n];
      if(fault) {
        if(c.lostReply && ['edit','move'].includes(op))files.set(c.lostReply,{version:'concurrent',text:'late'});
        if(fault==='defect')throw Error('unexpected '+op);
        throw new FsError('failed '+op,fault);
      }
      const v=perform();step.value=copy(v);return v;
    } catch(e) {
      if(e instanceof FsError)step.fault={code:e.code,message:e.message};
      else step.defect=e.message;
      throw e;
    }
  }
  const signal={get aborted(){return call('aborted',[],()=>aborted);}};
  const policy={mode:'workspace-write'},exec={signal};
  let observer,fiber,binding;
  if(observationApi) {
    observer=new observationApi.Context();
    if(!c.bare)fiber=await observer.plugin(observationApi.policy);
    const seedActor={agent:{session:{}}};
    if(!c.noOwner)exec.agent=c.otherSession?{session:{}}:seedActor.agent;
    binding={mounted:!c.bare,owner:!c.noOwner,otherSession:!!c.otherSession,seeds:[]};
    for(const [targetKey,version] of seen) {
      const target={targetKey,displayPath:targetKey},observation=version==null?{kind:'absent'}:{kind:'present',version};
      observer.emit('fs/observed',target,observation,seedActor);
      binding.seeds.push({target,observation});
    }
  }
  const info=target=>{const v=files.get(target.targetKey);return v&&{version:v.version,type:c.types?.[target.targetKey]??'file'};};
  const stat=(target,s)=>call('stat',[target,s===signal?'tool':'independent'],()=>info(target));
  function written(t,text) {
    const before=files.get(t.targetKey)?.text?.replaceAll('\r\n','\n')??null,version='write:'+(++sequence);
    files.set(t.targetKey,{text,version});return {version,before,after:text,operation:before===null?'create':'update'};
  }
  const fs={
    async resolve(p,o){assert.equal(o.signal,signal);return call('resolve',[p,o.cwd],()=>{
      const key=c.aliases?.[p]??p.replace(/^\.\//,'');return {targetKey:key,displayPath:'/workspace/'+p};
    });},
    async lstat(p,o){assert.equal(o.signal,signal);return call('lstat',[p,o.cwd],()=>{
      if(c.symlinks?.includes(p))return {type:'symlink',version:'link'};
      return info({targetKey:c.aliases?.[p]??p.replace(/^\.\//,'')});
    });},
    async stat(t,s){assert.ok(s===signal||s===undefined);return stat(t,s);},
    async readText(t,s){assert.equal(s,signal);return call('read',[t],()=>files.get(t.targetKey).text);},
    processPath(t){return call('processPath',[t],()=>'/absolute/'+t.targetKey);},
    async writeText(t,text,intent,s,p){assert.equal(s,signal);assert.equal(p,policy);
      return call('write',[t,text,intent],()=>written(t,text));},
    async patchText(t,hunks,intent,s,p){assert.equal(s,signal);assert.equal(p,policy);
      return call('edit',[t,hunks,intent?.version],()=>{
        const v=api.apply(files.get(t.targetKey).text.replaceAll('\r\n','\n'),hunks);assert.equal(v.ok,true);
        return written(t,v.after);
      });},
    async deleteFile(t,intent,s,p){assert.equal(s,signal);assert.equal(p,policy);return call('delete',[t,intent?.version],()=>{
      const before=files.get(t.targetKey)?.text??null;files.delete(t.targetKey);return {before};
    });},
    async moveFile(t,dest,opts,s,p){assert.equal(s,signal);assert.equal(p,policy);
      return call('move',[t,dest,opts.hunks,opts.expectedSource?.version,opts.expectedDestination],()=>{
        const sourceBefore=files.get(t.targetKey).text, v=api.apply(sourceBefore.replaceAll('\r\n','\n'),opts.hunks);
        assert.equal(v.ok,true);
        const destination=written(dest,v.after);
        if(c.partialMove)return {destination,sourceBefore,sourceDeleted:false,sourceFailure:{code:'FS_PERMISSION_DENIED',message:'cannot remove source'}};
        files.delete(t.targetKey);return {destination,sourceBefore,sourceDeleted:true};
      });},
  };
  const ctx={fs,cwd:()=>call('cwd',[],()=>'/cwd'),
    async waterfall(event,t,actor,next){
      assert.equal(actor,exec);
      if(observer)return observer.waterfall(event,t,actor,next);
      const key=t.targetKey;
      if(event==='fs/write-intent')return call('writeIntent',[t],()=>c.unconditional?next():seen.get(key)==null?
        {kind:'createIfAbsent'}:{kind:'replaceIfVersion',version:seen.get(key)});
      const verb=event==='fs/delete-intent'?'delete':'edit';
      assert.equal(event,'fs/'+verb+'-intent');
      const version=call(verb+'Intent',[t],()=>{
        if(c.unconditional)return undefined;
        if(!seen.has(key))throw new FsError('unread '+key,'FS_NOT_OBSERVED');
        if(seen.get(key)===null)throw new FsError('cannot '+verb+' "'+t.displayPath+'": not found','FS_NOT_FOUND');
        return seen.get(key);
      });return version===undefined?undefined:{version};
    },
    emit(event,t,observation,actor){assert.equal(event,'fs/observed');assert.equal(actor,exec);
      if(observer) {
        observer.emit(event,t,observation,actor);
        if(++mutations===c.abortAfter)aborted=true;
        return;
      }
      return call('observed',[t,observation.version],()=>{seen.set(t.targetKey,observation.version??null);
        if(++mutations===c.abortAfter)aborted=true;});
    }};
  const sandbox={mapError(e,p){assert.equal(p,policy);const fault=call('mapError',[e.code,e.message],()=>({
    code:e.code,message:e.code==='FS_SANDBOX_DENIED'?'denied in workspace':e.message,
  }));return new FsError(fault.message,fault.code);}};
  let result;
  try{result={report:copy(await api.execute(ctx,sandbox,exec,{patch:c.patch,sandboxPolicy:policy}))};}
  catch(e){
    if (!tape.some(step=>step.defect===e.message) || !Object.values(c.faults??{}).includes('defect')) throw e;
    result={defect:e.message};
  }
  if(fiber)await fiber.dispose();
  return {input:{patch:c.patch,tape,...(binding&&{binding})},expected:{calls,...result}};
}

export function patchObservationScenes() {
  return [
    {patch:pack(add('b'),update('./b','new','next'),remove('b'),add('b','again'))},
    {patch:pack(move('a','b'),update('b','new','end'),add('a'))},
    {patch:pack(update('a'),add('b')),observations:{a:false}},
    {patch:pack(remove('a')),observations:{a:null}},
    {patch:pack(update('a')),observations:{a:'older'}},
    {patch:pack(update('a')),otherSession:true},
    {patch:pack(add('b'),update('b','new','more')),noOwner:true},
    {patch:pack(update('a'),remove('a')),bare:true,noOwner:true},
    {patch:pack(move('a','b'),update('b')),partialMove:true},
    {patch:pack(add('a'),remove('a')),observations:{a:false}},
  ];
}
export async function comparePatchAdmission(adapted,run,observationApi) {
  const api=originals(adapted,observationApi?.FsError);
  const scenes=observationApi?patchObservationScenes():patchAdmissionCases();
  const pairs=[];
  for(const scene of scenes)pairs.push(await reference(api,scene,observationApi));
  const actual=run(pairs.map(p=>p.input));
  assert.equal(actual.length,pairs.length);
  for(const [i,pair] of pairs.entries())assert.deepStrictEqual(actual[i],pair.expected,'patch scenario '+i);
  return {scenarios:pairs.length,serviceCalls:pairs.reduce((n,p)=>n+p.expected.calls.length,0)};
}
