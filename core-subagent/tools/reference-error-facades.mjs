import {readFileSync} from 'node:fs';
import {join,posix} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';
import {nativeErrorFacades} from './native-error-facades.mjs';
import {wireModuleId} from './wire-catalog.mjs';

export function checkErrorFacades(root,manifest,resources) {
  const rows=manifest.errorFacadeModules;
  const paths=new Set(rows.flatMap(r=>[r.path,...r.dependencies,...r.runtimeImports.map(e=>e.target)]));
  const sources=new Map(),packages=new Map();
  for(const group of [rows,manifest.errorModules,manifest.recordsOnWire,manifest.partialScalars,manifest.scalarModules,manifest.nativeContracts,
    manifest.branded,manifest.rust,manifest.initializerModules])for(const row of group){
    if(paths.has(row.path)&&row.source&&!sources.has(row.path))sources.set(row.path,referenceBytes(row));
  }
  for(const [path,r] of resources)if(path.endsWith('/package.json')){
    const pkg=JSON.parse(r.data);if(pkg.name&&pkg.exports)packages.set(pkg.name,{root:posix.dirname(path),exports:pkg.exports});
  }
  const tracked=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'),'utf8')).files.map(r=>[r.path,r]));
  const buildInputs=new Map(manifest.linkedBuildInputs.map(r=>[r.path,referenceBytes(r)]));
  const config=ts.parseConfigFileTextToJson('tsconfig.base.json',referenceBytes(manifest.gatewayTypeGraph.tsconfig).toString());
  const eligible=new Set(rows.map(r=>r.path));
  const {modules}=nativeErrorFacades(sources,manifest,{eligible,packages,paths:config.config.compilerOptions.paths,buildInputs,tracked});
  if(modules.size!==rows.length)throw Error('Native error module ownership differs');
  for(const row of rows){
    const result=modules.get(row.path),module=wireModuleId(row.path),target='runtime/src/error_module_facades/'+module+'.rs';
    if(!result||row.module!==module||row.target!==target||result.rust!==readFileSync(join(root,target),'utf8')||
      ['exports','declarations','dependencies','initializers','runtimeImports','packageEntries'].some(k=>!isDeepStrictEqual(row[k],result[k])))
      throw Error('Native error module differs: '+row.path);
  }
  return modules.size;
}
