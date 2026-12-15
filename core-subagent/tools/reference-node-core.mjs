import {readFileSync} from 'node:fs';
import {join} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import {nodeCoreModules} from './node-core-modules.mjs';
import {nodeCoreProbe} from './node-core-parity.mjs';
import {referenceBytes} from './reference-values.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export function verifyNodeCoreModules(root,manifest,host,tracked){
  const inputs=new Map(manifest.coreInputs.map(row=>{
    if(tracked.get(row.path)?.blob!==row.gitBlob)throw Error('Node core input differs: '+row.path);
    return [row.path,referenceBytes(row)];
  }));
  const sources=new Map([...inputs].filter(([p])=>p.endsWith('.ts')));
  const rebuilt=nodeCoreModules(sources,{eligible:new Set(sources.keys()),candidates:new Set(manifest.coreModules.map(r=>r.path)),
    tracked,buildInputs:inputs,hostSolution:inputs.get('tsconfig.host.json'),hostDeclarations:host.declarations,publicTypeModules:manifest.publicTypeModules});
  if(!isDeepStrictEqual([...inputs.keys()],rebuilt.inputs)||rebuilt.modules.size!==manifest.coreModules.length)throw Error('Node core graph differs');
  for(const row of manifest.coreModules){
    const original=rebuilt.modules.get(row.path),id=wireModuleId(row.path);
    if(!original||row.module!==id||row.target!=='runtime/src/node_core_modules/'+id+'.rs'||row.gitBlob!==tracked.get(row.path).blob)throw Error('Incorrect Node core module: '+row.path);
    const {rust,...metadata}=original;
    for(const [k,v] of Object.entries(metadata))if(!isDeepStrictEqual(v,row[k]))throw Error('Node core ownership differs: '+row.path+' '+k);
    if(rust!==readFileSync(join(root,row.target),'utf8'))throw Error('Node core implementation differs: '+row.path);
  }
  const index=rebuilt.support+'\n'+manifest.coreModules.map(r=>'pub mod '+r.module+';').join('\n')+'\n';
  if(index!==readFileSync(join(root,'runtime/src/node_core_modules/mod.rs'),'utf8')||nodeCoreProbe(manifest.coreModules)!==readFileSync(join(root,'runtime/examples/node_core.rs'),'utf8'))throw Error('Node core registry or probe differs');
  return {modules:rebuilt.modules.size,functions:rebuilt.coverage.functions,uses:rebuilt.coverage.callSites};
}
