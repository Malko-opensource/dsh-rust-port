import {isDeepStrictEqual} from 'node:util';
import {posix} from 'node:path';
import ts from 'typescript';
import {blob} from './native-host-types.mjs';
import {nativeHostModules} from './native-host-modules.mjs';

const catalogs=['rust','scalarModules','partialScalars','branded','dataModules','recordFunctions','moduleFacades','publicTypeModules',
  'nativeContracts','hostFunctionModules','linkedFunctions','nativeValueModules','publicConsumerModules','predicateModules','predicateConsumerModules',
  'coreModules','dataClosureModules','importModules'];
export function nativeHostRegistry(manifest){
  return Object.fromEntries(catalogs.map(name=>[name,manifest[name]??[]]));
}

export function verifyNativeHostModules(manifest,hostDeclarations,projects,read,{tracked,paths}={}){
  const entries=manifest.nativeHostEntries,proof=manifest.nativeHostInputs;
  const sources=new Map(),packages=new Map(),buildInputs=new Map(),snapshots=new Map();
  for(const r of proof){
    if(snapshots.has(r.path))throw Error('Duplicate native Host proof input '+r.path);
    const data=Buffer.from(read(r.source));if(blob(data)!==r.gitBlob)throw Error('Native Host snapshot mismatch '+r.path);
    snapshots.set(r.path,r);buildInputs.set(r.path,data);
    if(/\.tsx?$/.test(r.path))sources.set(r.path,data);
    if(posix.basename(r.path)==='package.json'){
      const p=JSON.parse(data);if(p.name&&p.exports)packages.set(p.name,{root:posix.dirname(r.path),exports:p.exports});
    }
  }
  const selected=new Set(entries.map(r=>r.path));
  if(selected.size!==entries.length)throw Error('Duplicate native Host module');
  for(const r of entries)if(snapshots.get(r.path)?.gitBlob!==r.gitBlob||r.inputs.some(p=>!snapshots.has(p)))throw Error('Incomplete native Host proof '+r.path);
  const base=buildInputs.get('tsconfig.base.json');
  paths??=base?ts.parseConfigFileTextToJson('tsconfig.base.json',base.toString()).config.compilerOptions.paths??{}:{};
  const rebuilt=nativeHostModules(sources,nativeHostRegistry(manifest),{eligible:selected,candidates:selected,packages,buildInputs,paths,
    tracked:tracked??snapshots,hostDeclarations,projects});
  if(rebuilt.modules.size!==entries.length)throw Error('Native Host module count mismatch');
  for(const row of entries){
    const fresh=rebuilt.modules.get(row.path);
    if(!fresh||Object.entries(fresh).some(([k,v])=>k!=='rust'&&!isDeepStrictEqual(row[k],v)))throw Error('Native Host proof mismatch '+row.path);
  }
  for(const [target,code]of rebuilt.files)if(Buffer.from(read(target)).toString()!==code)throw Error('Native Host Rust mismatch '+target);
  const {candidates:_,...counts}=rebuilt.coverage;return counts;
}
