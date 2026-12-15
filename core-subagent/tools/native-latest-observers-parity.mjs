import ts from 'typescript';
import {createContext,Script} from 'node:vm';
import {readFileSync} from 'node:fs';
import {isDeepStrictEqual} from 'node:util';
import {referenceBytes} from './reference-values.mjs';
import {rustString} from './contracts.mjs';
import {join} from 'node:path';
import {wireModuleId} from './wire-catalog.mjs';
import {nativeLatestObservers} from './native-latest-observers.mjs';

async function scenario(C, r) {
  const trace=[], waits=[], sentinel={};
  let mode='promise';
  function inspect() {
    trace.push('inspect');
    if(mode==='sync')throw Error('sync\ud800');
    if(mode==='convert')throw {toString(){throw sentinel;}};
    return new Promise((resolve,reject)=>waits.push({resolve,reject}));
  }
  const o=new C(inspect);
  const read=()=>o[r.snapshot]();
  const units=value=>typeof value==='string'?Array.from({length:value.length},(_,i)=>value.charCodeAt(i)):value;
  const snap=()=>Object.entries(read()).map(([k,v])=>[k,units(v)]);
  const watch=(p,label)=>p.then(()=>trace.push(label+':ok'),e=>trace.push(label+(e===sentinel?':same':':error')));
  const tick=label=>{trace.push([label,snap()]);};
  const sub=f=>o[r.subscribe](f);
  const original=read();
  trace.push(read()===original,new C(inspect)[r.snapshot]()!==original);
  const third=()=>trace.push('third');
  let removeSecond;
  const first=()=>{trace.push('first');removeSecond();sub(third);};
  const removeFirst=sub(first),duplicate=sub(first);
  removeSecond=sub(()=>trace.push('second'));
  watch(o[r.refresh](),'older');watch(o[r.refresh](),'newer');
  const newer={status:'new\udfff'};
  waits[1].resolve(newer);tick('before');await 0;tick('one');await 0;tick('two');await 0;
  trace.push(read()===newer);
  waits[0].resolve({status:'old'});await 0;await 0;await 0;tick('older');
  duplicate();removeFirst();
  const removeThrow=sub(()=>{trace.push('throws');throw sentinel;});
  const last=()=>trace.push('last');sub(last);
  watch(o[r.refresh](),'reject');
  waits.at(-1).reject({toString(){trace.push('string');return 'bad\ud800';}});
  await 0;tick('rejection-one');await 0;await 0;removeThrow();
  mode='sync';watch(o[r.refresh](),'sync');tick('sync-return');await 0;tick('after-sync');
  mode='convert';watch(o[r.refresh](),'convert');await 0;await 0;
  mode='promise';
  if(r.prepare){o[r.prepare]();waits.at(-1).resolve({status:'prepared'});}
  if(r.cancel)watch(o[r.cancel](),'cancel');
  await 0;await 0;await 0;
  watch(o[r.refresh](),'stopped');o[r.stop]();sub(()=>trace.push('post-stop'));
  waits.at(-1).reject({toString(){trace.push('late-string');return 'late';}});
  await 0;await 0;await 0;tick('stopped');
  // A stopped observer still starts inspections. An outstanding operation is never cancelled by stop().
  watch(o[r.refresh](),'again');waits.at(-1).resolve({status:'ignored'});await 0;await 0;await 0;
  return trace;
}
export async function latestObserverReference(rows,read=referenceBytes){
  const result=[];
  for(const row of rows){
    const js=ts.transpileModule(read(row).toString(),{fileName:row.path,compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.CommonJS}}).outputText;
    const scope=createContext({exports:{},roles:row.roles},{codeGeneration:{strings:false,wasm:false}});
    new Script(js,{filename:row.path}).runInContext(scope,{timeout:1000});
    const trace=await new Script('('+scenario.toString()+')(exports['+JSON.stringify(row.className)+'],roles)').runInContext(scope,{timeout:1000});
    result.push([row.path,JSON.parse(JSON.stringify(trace))]);
  }
  return result;
}
export function latestObserverProbe(rows){
  const header=readFileSync(new URL('./native-latest-observers-probe.rs.in',import.meta.url),'utf8');
  const out=[header];
  const roots=[];
  for(const row of rows){
    if(row.module!==wireModuleId(row.path)||[row.className,...Object.values(row.roles)].some(s=>!/^[a-zA-Z_]\w*$/.test(s)))throw Error('Invalid observation probe target');
    const c='ported_runtime::latest_observers::'+row.module+'::T_'+row.className,r=row.roles;
    out.push('impl Api for '+c+' {',
      '    fn create(q:Queue,i:Inspection)->Self { Self::new(q,i) }',
      '    fn snapshot(&self)->Value { self.m_'+r.snapshot+'() }',
      '    fn subscribe(&self,f:Listener)->Rc<dyn Fn()> { self.m_'+r.subscribe+'(f) }',
      '    fn refresh(&self)->Promise<()> { self.m_'+r.refresh+'() }',
      '    fn stop(&self) { self.m_'+r.stop+'() }',
      '    fn prepare(&self)->bool { '+(r.prepare?'self.m_'+r.prepare+'();true':'false')+' }',
      '    fn cancel(&self)->Option<Promise<()>> { '+(r.cancel?'Some(self.m_'+r.cancel+'())':'None')+' }','}');
    roots.push('('+rustString(row.path)+',scenario::<'+c+'>())');
  }
  out.push('fn main(){println!("{}",serde_json::json!(['+roots.join(',')+']));}');return out.join('\n')+'\n';
}
export async function compareLatestObservers(rows,run,read=referenceBytes){
  const original=await latestObserverReference(rows,read),native=await run();
  if(!isDeepStrictEqual(native,original))throw Error('Latest observation lifecycle differs from pinned TypeScript');
  return {files:rows.length,observations:original.reduce((sum,row)=>sum+row[1].length,0)};
}

export function verifyLatestObservers(manifest,tracked,host,root){
  const rows=manifest.latestObserverModules;
  const sources=new Map(manifest.latestObserverInputs.map(r=>{
    if(tracked.get(r.path)?.blob!==r.gitBlob)throw Error('Changed latest observer input '+r.path);
    return [r.path,referenceBytes(r)];
  }));
  const replay=nativeLatestObservers(sources,{candidates:new Set(rows.map(r=>r.path)),hostDeclarations:host.declarations,tracked});
  if(!isDeepStrictEqual([...sources.keys()],replay.inputs)||replay.modules.size!==rows.length)throw Error('Observer graph differs');
  for(const r of rows){
    const gen=replay.modules.get(r.path);
    if(!gen||r.module!==wireModuleId(r.path)||r.gitBlob!==tracked.get(r.path)?.blob||
      r.target!=='runtime/src/latest_observers/'+r.module+'.rs')throw Error('Observer owner differs '+r.path);
    const {rust,...details}=gen;
    if(Object.keys(details).some(k=>!isDeepStrictEqual(r[k],details[k]))||rust!==readFileSync(join(root,r.target),'utf8'))
      throw Error('Observer proof or generated methods differ '+r.path);
  }
  if(readFileSync(join(root,'runtime/src/latest_observers/mod.rs'),'utf8')!==latestObserverRegistry(replay.support,rows)||
    readFileSync(join(root,'runtime/examples/latest_observers.rs'),'utf8')!==latestObserverProbe(rows))throw Error('Observer registry or probe differs');
  return replay.coverage;
}
export function latestObserverRegistry(support,rows){
  if(rows.some(r=>wireModuleId(r.path)!==r.module))throw Error('Invalid observer registry target');
  return support+'\n'+rows.map(r=>'pub mod '+r.module+';').join('\n')+'\n';
}
