import {readFileSync} from 'node:fs';
import {join,posix} from 'node:path';
import {isDeepStrictEqual} from 'node:util';
import ts from 'typescript';
import {linkedBuildResolver} from './linked-scalar-build.mjs';
import {referenceBytes} from './reference-values.mjs';

export function checkLinkedBuilds(root,manifest) {
  const evidence=manifest.linkedBuildEvidence;
  const names=[...new Set(manifest.linkedFunctions.flatMap(r=>r.functions.flatMap(f=>
    f.dependencies.flatMap(d=>d.buildSpecifiers??[]))))].sort();
  if (!isDeepStrictEqual(evidence.map(e=>e.specifier),names)) throw Error('Linked Rust package imports differ');
  const inputs=new Map(manifest.linkedBuildInputs.map(r=>[r.path,referenceBytes(r)]));
  const bases=manifest.errorModules.flatMap(r=>r.classes.flatMap(c=>c.baseBinding?.packageEntries??[]));
  const reexports=(manifest.errorFacadeModules??[]).flatMap(r=>r.packageEntries??[]);
  const nativeModules=[...(manifest.importModules??[]),...(manifest.dataClosureModules??[])].flatMap(r=>r.packageEntries??[]);
  const combined=[...evidence,...bases,...nativeModules,...reexports.map(r=>({specifier:r.specifier,path:r.target,inputs:r.inputs}))];
  if (!isDeepStrictEqual([...inputs.keys()].sort(),[...new Set(combined.flatMap(row=>row.inputs))].sort()))
    throw Error('Native package build input closure differs');
  if (!combined.length) return 0;
  const cfg=ts.parseConfigFileTextToJson('tsconfig.base.json',inputs.get('tsconfig.base.json').toString());
  const tracked=new Map(JSON.parse(readFileSync(join(root,'inventory/all-files.json'),'utf8')).files.map(r=>[r.path,r]));
  const resolver=linkedBuildResolver({buildInputs:inputs,tracked,paths:cfg.config.compilerOptions.paths,sources:tracked});
  for (const row of combined) {
    const dir=posix.dirname(posix.dirname(row.path)),pkg=JSON.parse(inputs.get(dir+'/package.json'));
    const spec=row.specifier;
    const key=spec===pkg.name?'.':spec.startsWith(pkg.name+'/')?'.'+spec.slice(pkg.name.length):undefined;
    const exp=pkg.exports[key];
    if (!exp||resolver.resolve({root:dir},spec,exp.types,exp.default,key)!==row.path||
        !isDeepStrictEqual(resolver.evidence.get(spec),row)) throw Error('Native package build changed: '+spec);
  }
  return names.length;
}
