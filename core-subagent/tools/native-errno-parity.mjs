import assert from 'node:assert/strict';
import {createContext,Script} from 'node:vm';
import {closeSync,openSync,mkdtempSync,writeFileSync,rmSync,readFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {errnoRegistry,nativeErrnoPredicates} from './native-errno-predicates.mjs';
import {wireModuleId} from './wire-catalog.mjs';
import {rustString} from './contracts.mjs';

const variants=['null','undefined','number','string','boolean','symbol','plain','ordinary-error','foreign-error','inherited','function','nonstring','absent','proxy','change','throw-prototype','throw-has','throw-read'];
function observe(fn,mode,code,foreign) {
  const seen=[],marker={};
  function put(o){o.code=code;return o;}
  let input,reads=0;
  switch(mode){
    case 'null': input=null;break;
    case 'undefined':break;
    case 'number':input=2;break;
    case 'string':input='x';break;
    case 'boolean':input=false;break;
    case 'symbol':input=Symbol('x');break;
    case 'plain':input=put({});break;
    case 'ordinary-error':input=put(Error('failure'));break;
    case 'foreign-error':input=foreign(code);break;
    case 'inherited':input=Object.create(put({}));break;
    case 'function':input=put(function(){});break;
    case 'nonstring':input=Error('failure');input.code={valueOf(){throw marker;}};break;
    case 'absent':input=Error('failure');break;
    default:
      input=new Proxy(put(Error('failure')),{
        getPrototypeOf(t){seen.push('prototype');if(mode==='throw-prototype')throw marker;return Reflect.getPrototypeOf(t);},
        has(t,k){seen.push('has:'+String(k));if(mode==='throw-has')throw marker;return Reflect.has(t,k);},
        get(t,k){seen.push('get:'+String(k));if(mode==='throw-read')throw marker;
          if(mode==='change'&&reads++===0)return 'X';return Reflect.get(t,k);}
      });
  }
  let outcome;
  try{outcome=fn(input);}catch(e){if(e===marker)outcome='marker';else if(e instanceof TypeError)outcome='TypeError';else throw e;}
  return [outcome,seen];
}
function fileErrors(){
  const dir=mkdtempSync(join(tmpdir(),'dsh-errno-original-')),file=join(dir,'ordinary');
  try{
    writeFileSync(file,'bytes');
    return [[join(dir,'absent'),'r'],[join(dir,'absent','entry'),'r'],[join(file,'entry'),'r'],[file,'wx']].map(([p,flags])=>{
      try{const fd=openSync(p,flags);closeSync(fd);}catch(e){return e;}
      throw Error('Expected local filesystem error');
    });
  }finally{rmSync(dir,{recursive:true,force:true});}
}
export function errnoPredicateReference(rows,read=referenceBytes,{filesystem=true}={}){
  const scope=createContext({},{codeGeneration:{strings:false,wasm:false}});
  const test=new Script('('+observe.toString()+')').runInContext(scope);
  const foreign=code=>Object.assign(new Error(),{code});
  // Real filesystem errors have the reference realm's Error prototype when
  // the original predicate is evaluated in that same realm.
  const real=filesystem?fileErrors():[];
  const observations=[],files=[];
  for(const r of rows){
    const text=read(r).toString();
    for(const s of r.sites){
      if(!/^[\w$]+$/.test(s.parameter)||!Number.isInteger(s.start)||!Number.isInteger(s.end))throw Error('Invalid errno reference source');
      const source='('+s.parameter+':unknown)=>('+text.slice(s.start,s.end)+')';
      const emitted=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.None}}).outputText;
      const script=new Script(emitted,{filename:r.path}),fn=script.runInContext(scope,{timeout:1000});
      for(const code of [...s.codes,'X'])for(const mode of variants){
        const value=test(fn,mode,code,foreign);
        observations.push([r.path,s.symbol,code,mode,JSON.parse(JSON.stringify(value))]);
      }
      if(s.system&&filesystem){
        const local=script.runInThisContext({timeout:1000});
        files.push([r.path,s.symbol,real.map(e=>local(e))]);
      }
    }
  }
  return {observations,filesystem:files};
}
export function errnoPredicateProbe(rows){
  const out=[readFileSync(new URL('./native-errno-probe.rs.in',import.meta.url),'utf8'),'fn main(){',
    '    let samples = file_errors();','    let mut observations=Vec::new();','    let mut files=Vec::new();'];
  for(const r of rows)for(const s of r.sites){
    if(wireModuleId(r.path)!==r.module||s.symbol!=='at_'+s.start||!Number.isInteger(s.start)||s.codes.some(k=>!/^E[A-Z][A-Z0-9_]+$/.test(k)))throw Error('Invalid errno predicate probe target');
    const owner='ported_runtime::errno_predicates::'+r.module+'::';
    out.push('    for code in ['+[...s.codes,'X'].map(rustString).join(',')+'] { for mode in MODES {',
      '        let mut v=Sample::new(mode,code);let result='+owner+s.symbol+'(&mut v);',
      '        let outcome=match result {Ok(b)=>json!(b),Err(tag)=>json!(tag)};',
      '        observations.push(json!(['+rustString(r.path)+','+rustString(s.symbol)+',code,mode,[outcome,v.trace]]));','    }}');
    if(s.system)out.push('    files.push(json!(['+rustString(r.path)+','+rustString(s.symbol)+',samples.iter().map('+owner+'io_'+s.symbol+').collect::<Vec<_>>() ]));');
  }
  out.push('    println!("{}",json!({"observations":observations,"filesystem":files}));','}');
  return out.join('\n')+'\n';
}
export function compareErrnoPredicates(rows,run,read=referenceBytes){
  const expected=errnoPredicateReference(rows,read),actual=run();
  assert.deepEqual(actual.filesystem,expected.filesystem,'Native filesystem errors differ from original errno checks');
  assert.equal(actual.observations.length,expected.observations.length);
  expected.observations.forEach((value,i)=>assert.deepEqual(actual.observations[i],value,'Errno condition '+value.slice(0,4).join(' ')));
  return {files:rows.length,observations:expected.observations.length,filesystem:expected.filesystem.length*4};
}
export function verifyErrnoPredicates(manifest,tracked,host,root) {
  const rows=manifest.errnoPredicateModules,inputs=new Map(manifest.errnoPredicateInputs.map(r=>{
    if(tracked.get(r.path)?.blob!==r.gitBlob)throw Error('Changed errno source '+r.path);
    return [r.path,referenceBytes(r)];
  }));
  const replay=nativeErrnoPredicates(inputs,{tracked,hostDeclarations:host.declarations});
  assert.deepEqual([...inputs.keys()],replay.inputs);assert.equal(replay.modules.size,rows.length);
  for(const r of rows){
    const x=replay.modules.get(r.path);
    assert.ok(x&&r.module===wireModuleId(r.path)&&r.target==='runtime/src/errno_predicates/'+r.module+'.rs'&&r.gitBlob===tracked.get(r.path).blob);
    const {rust,...details}=x;
    for(const [key,v] of Object.entries(details))assert.deepEqual(r[key],v,r.path+' '+key);
    assert.equal(readFileSync(join(root,r.target),'utf8'),rust);
  }
  assert.equal(readFileSync(join(root,'runtime/src/errno_predicates/mod.rs'),'utf8'),errnoRegistry(replay.support,rows));
  assert.equal(readFileSync(join(root,'runtime/examples/errno_predicates.rs'),'utf8'),errnoPredicateProbe(rows));
  return replay.coverage;
}
