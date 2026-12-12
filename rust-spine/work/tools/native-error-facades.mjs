import {createHash} from 'node:crypto';
import {nativeModuleFacades} from './native-module-facades.mjs';
import {linkedOwners} from './linked-scalar-owners.mjs';
import {harnessPath} from './error-classes.mjs';
import {rustString} from './contracts.mjs';

const nameOk = name => /^[A-Za-z_][A-Za-z0-9_]*$/.test(name);
function verified(sources,row) {
  const input=sources.get(row.path);
  if(!input)return false;
  const bytes=Buffer.from(input);
  const blob=createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
  if(blob!==row.gitBlob || !nameOk(row.module))throw Error('Stale native Error owner: '+row.path);
  return true;
}

function bindings(sources,registries) {
  const result=new Map();
  for(const row of registries.errorModules??[]) {
    if(!verified(sources,row))continue;
    const owner='crate::error_classes::'+row.module+'::';
    const items=[];
    for(const c of row.classes) {
      if(!nameOk(c.name))throw Error('Invalid Error class: '+c.name);
      const baseName=c.parents?.at(-1)??c.base;
      const baseOwner=c.parents?.length?row.path:c.baseOwner??(c.base==='HarnessError'?harnessPath:undefined);
      const shared={origin:row.path,local:c.name,visible:true};
      items.push({...shared,kind:'type',rust:owner+'T_'+c.name},
        {...shared,kind:'constructor',rust:owner+'C_'+c.name,baseOwner,baseName});
    }
    for(const tuple of row.tuples??[]) {
      if(!nameOk(tuple))throw Error('Invalid Error tuple: '+tuple);
      items.push({origin:row.path,local:tuple,kind:'literal',visible:true,rust:owner+'init_'+tuple});
    }
    result.set(row.path,items);
  }
  // Only closed literal factories may populate mutable bindings. Other initializers
  // can observe earlier bindings, throw, or depend on an actual service.
  for(const row of registries.initializerModules??[]) {
    if(!result.has(row.path) || !verified(sources,row))continue;
    for(const v of row.items) {
      if(!nameOk(v.name)||v.symbol!=='init_'+v.name||result.get(row.path).some(i=>i.kind==='literal'&&i.local===v.name))continue;
      result.get(row.path).push({origin:row.path,local:v.name,kind:'literal',visible:v.exported,
        rust:'crate::literal_initializers::'+row.module+'::'+v.symbol});
    }
  }
  return result;
}

function rustFacade(exports,initializers) {
  const lines=['//! Pinned public bindings. Constructor descriptors and checked instance types retain their source owner.',
    '#![allow(non_snake_case, unused_imports)]'];
  const native='crate::error_classes::ErrorModuleBindings';
  const get=v=>'realm.literal('+rustString(v.origin)+', '+rustString(v.local)+', '+v.rust+')';
  if(initializers.length) {
    lines.push('pub fn initialize(realm: &mut '+native+') {');
    for(const v of initializers)lines.push('    '+get(v)+';');
    lines.push('}');
  }
  for(const v of exports) {
    if(v.kind==='literal') {
      lines.push('pub fn '+v.symbol+'(realm: &mut '+native+') -> crate::data_values::Value {',
        '    initialize(realm);','    '+get(v),'}');
    } else {
      lines.push('pub use '+v.rust+' as '+v.symbol+';');
      if(v.kind==='constructor')lines.push('pub use '+v.rust.slice(0,-('C_'+v.local).length)+v.local+' as f_'+v.name+';');
    }
  }
  return lines.join('\n')+'\n';
}

export function nativeErrorFacades(sources,registries,options={}) {
  const errors=bindings(sources,registries);
  const resolver=linkedOwners(sources,{},options);
  const modules=new Map(),coverage={classOwners:errors.size,constructors:0,complete:0};
  for(const items of errors.values())coverage.constructors+=items.filter(i=>i.kind==='constructor').length;
  const result=nativeModuleFacades(sources,registries,{...options,errorBindings:errors,runtimeResolve:resolver.target});
  for(const [path,row] of result) {
    if(!errors.has(path) && !row.exports.some(v=>errors.get(v.origin)?.some(i=>i.kind==='constructor'&&i.local===v.local)))continue;
    const {exports,declarations,dependencies,initializers,runtimeImports}=row;
    const packageEntries=runtimeImports.flatMap(edge=>{
      const proof=resolver.buildEvidence.get(edge.specifier);
      return proof?.path===edge.target?[{...edge,inputs:proof.inputs}]:[];
    });
    modules.set(path,{rust:rustFacade(exports,initializers),exports,declarations,dependencies,runtimeImports,packageEntries,
      initializers:initializers.map(({origin,local,rust})=>({origin,local,rust}))});
  }
  coverage.complete=modules.size;
  return {modules,coverage};
}
