import ts from 'typescript';
import {Script} from 'node:vm';
import {compileCollections} from './node-core-collections.mjs';
import {rustString} from './contracts.mjs';
import {units} from './language.mjs';

export function collectionReference(row,bytes){
  const source=bytes.toString(),tree=ts.createSourceFile(row.path,source,99,true);
  const target=compileCollections(tree,row.collectionDeclaration);
  if(!target||JSON.stringify(target.collections)!==JSON.stringify(row.collections))throw Error('Changed collection source '+row.path);
  const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.CommonJS}}).outputText;
  const scope={exports:{}};
  new Script(js,{filename:row.path}).runInNewContext(scope,{timeout:1000});
  const probe=value=>{
    const values=Array.from(value,units);
    if(Array.isArray(value))return {values,length:value.length};
    const it=value.values(),first=it.next();
    value.clear(); value.add('\ud800').add('A').add('\ud800');
    const tail=Array.from(it,units);value.add('B');
    const seen=[];value.forEach((v,k,owner)=>{if(owner!==value||k!==v)throw Error('Set iteration');seen.push(units(v))});
    return {values,first:first.done?null:units(first.value),tail,done:it.next().done,seen,has:value.has('\ud800'),size:value.size};
  };
  return row.consumers.map((site,i)=>[row.path,site.export,i,probe(scope.exports[site.export])]);
}
export function collectionProbe(row){
  const owner='ported_runtime::node_core_modules::'+row.module+'::';
  const code=['{let realm='+owner+'Realm::default(); let fresh='+owner+'Realm::default();'];
  for(const [i,s]of row.consumers.entries()){
    if(!/^import_\d+_\d+$/.test(s.symbol))throw Error('Unproven reexport');
    const value='let value='+owner+s.symbol+'(&realm);';
    const fresh=owner+s.symbol+'(&fresh)';
    const op=row.collections.find(v=>v.name===s.export).kind==='set'?[
      'assert!(value.same_set(&'+owner+'Realm::get_'+s.export+'(&realm)) && !value.same_set(&'+fresh+'));',
      'let values=value.values().map(|v|v.0).collect::<Vec<_>>(); let mut it=value.values(); let first=it.next().map(|v|v.0);',
      'let object=value.as_js_object(); object.clear(); object.add(ported_runtime::wire::WireText(vec![55296])).add(ported_runtime::wire::WireText(vec![65])).add(ported_runtime::wire::WireText(vec![55296]));',
      'let tail=it.by_ref().map(|v|v.0).collect::<Vec<_>>(); object.add(ported_runtime::wire::WireText(vec![66]));',
      'let mut seen=Vec::new(); value.for_each(|v,k,set|{assert!(k==v && set.same_set(&value)); seen.push(v.0.clone());Ok::<_,()>(())}).unwrap();',
      'json!({"values":values,"first":first,"tail":tail,"done":it.next().is_none(),"seen":seen,"has":value.has(&[55296]),"size":value.size()})'
    ]:[
      'assert!(value.same_array(&realm.get_'+s.export+'()) && !value.same_array(&'+fresh+'));',
      'let slots=value.slots().into_iter().map(|v|match v {ported_runtime::public_types::MaybeMissing::Present(v)=>v.0,_=>panic!("missing slot")}).collect::<Vec<_>>();',
      'json!({"values":slots,"length":value.slot_length()})'
    ];
    code.push('{'+value+'let actual={',...op,'}; rows.push(json!(['+rustString(row.path)+','+rustString(s.export)+','+i+',actual]));}');
  }
  return [...code,'}'];
}
