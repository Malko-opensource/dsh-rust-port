import {createHash} from 'node:crypto';
import ts from 'typescript';
import {parseModule} from './language.mjs';

export const identifier=n=>typeof n==='string'&&/^[A-Za-z_][A-Za-z0-9_]*$/.test(n);
const safeRust=/^crate::(?:[a-zA-Z_][a-zA-Z_0-9]*::)*[a-zA-Z_][a-zA-Z_0-9]*$/;
const id=(p,n)=>p+'\0'+n;
const sourceDigest=b=>createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');

// A registry is provenance for a symbol, not evidence that it has a public
// Rust ABI. Check the already generated module before issuing any pub use.
export function importOwners(sources,registries,generated,info){
  const values=new Map(),types=new Map(),guardTypes=new Map(),seen=new Map(),publicItems=new Map();
  function insert(table,path,name,item){if(!table.has(id(path,name)))table.set(id(path,name),item);}
  function group(key,namespace,visit){
    for(const r of registries[key]??[]){
      if(!sources.has(r.path))continue;
      if(!seen.has(r.path))seen.set(r.path,sourceDigest(Buffer.from(sources.get(r.path))));
      if(seen.get(r.path)!==r.gitBlob||!identifier(r.module)||r.target!=='runtime/src/'+namespace+'/'+r.module+'.rs')
        throw Error('Stale native import registry '+key+': '+r.path);
      if(!publicItems.has(r.target)){
        const raw=generated?.get(r.target);if(raw===undefined)throw Error('Missing emitted native import source: '+r.target);
        const names=new Set(),text=raw.toString('utf8');
        for(const match of text.matchAll(/^\s*pub\s+(?:unsafe\s+)?(?:fn|type|const|static|enum|struct)\s+([A-Za-z_]\w*)\b/gm))names.add(match[1]);
        for(const match of text.matchAll(/^\s*pub\s+use\s+[^;{}]+?(?:::|\s+as\s+)([A-Za-z_]\w*)\s*;/gm))names.add(match[1]);
        if(namespace==='wire_records')for(const match of text.matchAll(/^crate::(?:named_wire_record|tagged_wire_union|wire_choices|wire_integer_choices|wire_shape_union)!\(\s*([A-Za-z_]\w*)\b/gm))names.add(match[1]);
        publicItems.set(r.target,names);
      }
      const items=publicItems.get(r.target),prefix='crate::'+namespace+'::'+r.module+'::';
      function add(name,kind,symbol,options={}){
        if(!identifier(name)||!identifier(symbol)||!items.has(symbol))return;
        const {file,locals}=info(r.path);
        const declared=kind==='type'?file.statements.some(s=>s.name?.text===name&&(ts.isClassDeclaration(s)||ts.isTypeAliasDeclaration(s)||ts.isInterfaceDeclaration(s))):locals.get(name)?.decl;
        if(!declared)return;
        const item={name,path:r.path,kind,rust:prefix+symbol,registry:key,full:true,...options};
        if(!safeRust.test(item.rust))throw Error('Invalid native symbol '+item.rust);
        insert(kind==='type'?types:values,r.path,name,item);
      }
      visit(r,add,items);
    }
  }
  for(const [key,ns]of [['errorFacadeModules','error_module_facades'],['moduleFacades','module_facades']]){
    group(key,ns,(r,add)=>{
      for(const v of r.exports??[])if(v.origin===r.path&&v.local===v.name)
        add(v.name,v.kind==='literal'?'binding':v.kind,v.symbol);
    });
  }
  group('dataClosureModules','data_closures',(r,add)=>{
    for(const v of r.exports)if(v.origin===r.path&&v.local===v.name)add(v.name,'binding','C_'+v.name);
    for(const t of r.types)add(t.name,'type','T_'+t.name);
  });
  group('branded','brands',(r,add)=>{
    for(const t of r.types)add(t.name,'type','T_'+t.name);
    for(const f of r.functions)add(f.name,'function','f_'+f.name);
  });
  for(const [key,ns] of [['nativeContracts','contracts'],['recordsOnWire','wire_records'],['publicTypeModules','public_types']])
    group(key,ns,(r,add)=>{for(const t of r.types){const n=t.name??t;add(n,'type','T_'+n);}});
  // A narrowed dynamic reference needs a canonical public type, including a
  // struct whose generated derive and declaration are on the same line. This
  // says nothing about the initialization or value surface of the type owner.
  for(const r of registries.publicTypeModules??[]){
    if(!sources.has(r.path))continue;
    const code=generated.get(r.target)?.toString('utf8')??'';
    const names=new Set([...code.matchAll(/^[ \t]*(?:#\[derive\([A-Za-z_][A-Za-z0-9_, \t]*\)\][ \t]*)?pub (?:type|struct|enum) (T_[A-Za-z_]\w*)\b/gm)].map(m=>m[1]));
    for(const t of r.types){
      if(!t.publicDeclaration||!identifier(t.name)||!names.has('T_'+t.name)||t.rust!=='crate::public_types::'+r.module+'::T_'+t.name)continue;
      guardTypes.set(id(r.path,t.name),{path:r.path,name:t.name,rust:t.rust,registry:'publicTypeModules'});
    }
  }
  group('rust','translated',(r,add)=>{
    const tree=parseModule(r.path,sources.get(r.path).toString('utf8'));
    for(const f of tree.functions)add(f.name,'function',f.rust??'f_'+f.name);
    for(const v of tree.constants)add(v.name,'constant',v.rust??'C_'+v.name);
  });
  group('scalarModules','scalar_functions',(r,add)=>{
    for(const f of r.functions)add(f.name,'function','f_'+f.name);
    for(const v of r.exportedConstants)add(v.name,'constant','C_'+v.name);
  });
  group('partialScalars','scalar_declarations',(r,add)=>{for(const v of r.exports)add(v.local??v.name,'constant',v.rust);});
  group('dataClosureFragments','data_closure_fragments',(r,add)=>{for(const v of r.items)add(v.name,'constant','C_'+v.name);});
  group('errorModules','error_classes',(r,add,items)=>{
    for(const c of r.classes){
      add(c.name,'constructor','C_'+c.name);
      const found=values.get(id(r.path,c.name));
      if(found?.kind==='constructor' && items.has(c.name)){
        found.call='crate::error_classes::'+r.module+'::'+c.name;
        found.signature=c;
      }
      add(c.name,'type','T_'+c.name);
    }
  });
  for(const r of registries.errorModules??[]){
    const generatedRust=generated.get(r.target)?.toString('utf8')??'';
    for(const name of r.tuples??[]){
      if(!identifier(name)||!info(r.path).locals.get(name)?.decl||!generatedRust.includes('pub(crate) fn init_'+name+'('))continue;
      insert(values,r.path,name,{name,path:r.path,kind:'binding',getter:'error-tuple',registry:'errorModules',full:true,
        factory:'crate::error_classes::'+r.module+'::init_'+name});
    }
  }
  group('dataModules','data_modules',(r,add,items)=>{
    if(!items.has('DECLARATIONS'))return;
    for(const name of r.exports)if(identifier(name)&&info(r.path).locals.get(name)?.decl){
      insert(values,r.path,name,{name,path:r.path,kind:'binding',getter:true,registry:'dataModules',full:true});
    }
  });
  for(const [key,ns] of [['recordFunctions','record_functions'],['linkedFunctions','linked_functions'],
    ['predicateModules','native_predicates'],['predicateConsumerModules','predicate_consumers'],
    ['nativeValueModules','native_value_bodies'],['publicConsumerModules','public_record_consumers']]){
    group(key,ns,(r,add)=>{for(const f of r.functions){
      if(f.kind&&!['declaration','arrow'].includes(f.kind))continue;
      add(f.name,'function',f.symbol??'f_'+f.name,{full:false,domain:f.domain??f.scope??'native typed body after original module initialization'});
    }});
  }
  return {values,types,guardTypes};
}
