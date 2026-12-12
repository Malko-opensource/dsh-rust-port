import assert from 'node:assert/strict';
import {wireModuleId} from './wire-catalog.mjs';
import {nativeValueBodies} from './native-composed-modules.mjs';

export function projectionInput(path){
  return /^(?:apps\/desktop|packages\/(?:attachment|boot|client|compaction|context|deliverables|document|host|session|session-query|storage|util|workspace)\/[^/]+)\/src\/.*\.ts$/.test(path)&&!path.endsWith('.d.ts');
}
export function multiInputProjections(sources,eligible,occupied=new Map()){
  const paths=new Set([...eligible.keys()].filter(projectionInput));
  return nativeValueBodies(sources,{eligible:paths,occupied,parameterList:true});
}

export function verifyMultiInputProjections(manifest,readSource,readTarget){
  const rows=manifest.multiInputModules,sources=new Map(rows.map(r=>[r.path,readSource(r)]));
  const unrestricted=multiInputProjections(sources,sources);
  const occupied=new Map();
  for(const row of rows){
    const names=new Set(row.functions.map(fn=>fn.name));
    const owner=unrestricted.modules.get(row.path);
    if(!owner)throw Error('No matching original data constructor: '+row.path);
    occupied.set(row.path,new Set(owner.functions.filter(fn=>!names.has(fn.name)).map(fn=>fn.name)));
  }
  const rebuilt=multiInputProjections(sources,sources,occupied);
  const index=[rebuilt.support,...rows.map(r=>'pub mod '+r.module+';'),''].join('\n');
  assert.equal(readTarget('runtime/src/multi_input_projections/mod.rs').toString(),index);
  for(const row of rows){
    const entry=rebuilt.modules.get(row.path);
    assert.equal(row.module,wireModuleId(row.path));
    assert.equal(row.target,'runtime/src/multi_input_projections/'+row.module+'.rs');
    assert.deepEqual(entry?.functions,row.functions);
    assert.equal(entry.rust,readTarget(row.target).toString());
  }
  return {modules:rows.length,functions:rows.reduce((n,r)=>n+r.functions.length,0)};
}
