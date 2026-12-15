import {posix} from 'node:path';
import {compileFunction} from 'node:vm';
import ts from 'typescript';
import {referenceBytes} from './reference-values.mjs';

// Install each export object before following imports so cyclic modules keep their identity.
export function pinnedCommonJs(manifest,packages,moduleExports=new Map()) {
  const pins=new Map([...(manifest.rust??[]),...manifest.recordsOnWire,...manifest.adapted,...manifest.testHelpers].map(r=>[r.path,r]));
  const cache=new Map();
  function load(path) {
    if(cache.has(path)) return cache.get(path);
    const row=pins.get(path);
    if(!row)throw Error('Missing pinned reference dependency '+path);
    const raw=referenceBytes(row).toString('utf8');
    const js=ts.transpileModule(raw,{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022}}).outputText;
    const value={};cache.set(path,value);
    const require=spec=>{
      if(moduleExports.has(spec))return moduleExports.get(spec)(load);
      const target=spec.startsWith('.')?posix.join(posix.dirname(path),spec):packages.get(spec);
      if(!target)throw Error('Unbound reference '+path+' '+spec);
      return load(target);
    };
    compileFunction(js,['exports','require'],{filename:path})(value,require);
    return value;
  }
  return load;
}
