import ts from 'typescript';
import {Script} from 'node:vm';
import {units} from './language.mjs';
import {rustString} from './contracts.mjs';

const texts=['','x\0\ud800','\udc00😀'];
const rtype=path=>path.replaceAll('crate::','ported_runtime::');
const wtext=s=>'ported_runtime::wire::WireText(vec!['+units(s).join(',')+'])';
function recordField(f,i,mode){
  const t=rtype(f.rust);
  if(t.startsWith('ported_runtime::public_types::MaybeMissing<'))return mode==='js'?undefined:'ported_runtime::public_types::MaybeMissing::Missing';
  if(mode==='js'){
    if(t==='f64')return i;if(t==='bool')return !!i;
    return f.domain?.[0]??texts[i];
  }
  if(t==='f64')return i+'f64';
  if(t==='bool')return String(!!i);
  if(t==='ported_runtime::wire::WireText')return wtext(texts[i]);
  if(t.startsWith('ported_runtime::contracts::')&&f.domain?.length)return t+'::ALL[0]';
  if(t.startsWith('ported_runtime::brands::'))return t+'::new('+wtext(texts[i])+')';
  throw Error('Missing frozen-record probe input '+t);
}
export function canProbeFrozen(type){
  if(type.kind!=='record')return true;
  return type.fields.every(f=>{
    const t=f.rust;
    return t.startsWith('crate::public_types::MaybeMissing<')||['f64','bool','crate::wire::WireText'].includes(t)||
      t.startsWith('crate::brands::')||t.startsWith('crate::contracts::')&&f.domain?.length;
  });
}
export function frozenReference(row,bytes){
  const source=bytes.toString(),f=row.frozen;
  const js=ts.transpileModule(source,{compilerOptions:{target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.CommonJS}}).outputText;
  function load(){const scope={exports:{}};new Script(js,{filename:row.path}).runInNewContext(scope,{timeout:1000,contextCodeGeneration:{strings:false,wasm:false}});return scope.exports[f.name];}
  const Type=load(),Other=load();
  return texts.map((text,i)=>{
    const args=f.params.map(({type:t})=>t.kind==='text'?text:t.kind==='container'?i%2?{}:[]:
      Object.fromEntries(t.fields.flatMap(field=>{const value=recordField(field,i,'js');return value===undefined?[]:[[field.name,value]];})));
    const a=new Type(...args),b=new Type(...args);
    const values=f.fields.map(field=>{
      const v=a[field.name],example=args[field.param],descriptor=Object.getOwnPropertyDescriptor(a,field.name);
      let observed;
      if(field.type.kind==='text')observed=units(v);
      else if(field.type.kind==='container'){
        if(Array.isArray(example))example.push(text);else example.key=text;
        observed=[v===example,units(Array.isArray(v)?v.at(-1):v.key)];
      }else{
        const scalar=field.type.fields.find(p=>p.rust==='f64'&&!p.readonly);
        if(scalar)example[scalar.name]=100+i;
        observed=[v===example,scalar?v[scalar.name]:null];
      }
      return [field.name,descriptor.writable,descriptor.enumerable,descriptor.configurable,observed];
    });
    return [row.path,f.name,i,{keys:Object.keys(a),values,frozen:Object.isFrozen(a),
      distinct:a!==b,here:a instanceof Type,other:a instanceof Other,missing:Object.getOwnPropertyDescriptor(a,'absent')===undefined}];
  });
}
export function frozenProbe(row){
  const f=row.frozen,base='ported_runtime::node_core_modules::',owner=base+row.module+'::',out=[];
  for(const [i,text]of texts.entries()){
    const lines=['{ let realm='+owner+'Realm::default(); let class=realm.load();', 'let original_class='+owner+row.consumers[0].symbol+'(&realm);',
      'assert!(class.same_constructor(&original_class));','let other='+owner+'Realm::default().load();'];
    for(const [j,{type:t}] of f.params.entries()){
      let expr;
      if(t.kind==='text')expr=wtext(text);
      else if(t.kind==='container')expr=i%2?base+'JsonContainer::Object(ported_runtime::public_types::Dictionary::new())':
        base+'JsonContainer::Array(ported_runtime::public_types::NativeArray::new(Vec::new()))';
      else expr=rtype(t.rust)+'::new('+t.fields.map(v=>recordField(v,i,'rust')).join(',')+')';
      lines.push('let x'+j+'='+expr+';');
    }
    const args=f.params.map((_,j)=>'x'+j+'.clone()').join(',');
    lines.push('let a=original_class.construct('+args+');let b=class.construct('+args+');','let mut values=Vec::new();');
    for(const field of f.fields){
      const get='a.f_'+field.name+'()',x='x'+field.param,key='&['+units(field.name).join(',')+']';
      lines.push('{ let d=a.own_descriptor('+key+').unwrap(); let value='+get+'; let observed=');
      if(field.type.kind==='text')lines.push('json!(value.0);');
      else if(field.type.kind==='container'){
        lines.push('match (&'+x+',value) {',i%2?
          '('+base+'JsonContainer::Object(input),'+base+'JsonContainer::Object(observed))=>{ let key='+wtext('key')+';input.set(key.clone(),'+base+'LiveJson::String('+wtext(text)+')); let ported_runtime::public_types::MaybeMissing::Present('+base+'LiveJson::String(v))=observed.get_own(&key.0) else {panic!("dictionary")}; json!([input.same_object(&observed),v.0])},':
          '('+base+'JsonContainer::Array(input),'+base+'JsonContainer::Array(observed))=>{ input.replace_slots(vec![ported_runtime::public_types::MaybeMissing::Present('+base+'LiveJson::String('+wtext(text)+'))]); let ported_runtime::public_types::MaybeMissing::Present('+base+'LiveJson::String(v))=observed.readonly().slot(0) else {panic!("array")}; json!([input.same_array(&observed),v.0])},',
          '_=>panic!("container kind") };');
      }else{
        const scalar=field.type.fields.find(p=>p.rust==='f64'&&!p.readonly);
        lines.push('{ '+(scalar?x+'.set_'+scalar.id+'('+String(100+i)+'f64); ':'')+'json!([value.same_object(&'+x+'),'+(scalar?'value.'+scalar.id+'() as i64':'Value::Null')+']) };');
      }
      lines.push('values.push(json!(['+rustString(field.name)+',d.writable(),d.enumerable(),d.configurable(),observed])); }');
    }
    lines.push('let keys=a.own_keys().iter().map(|k|String::from_utf16(k).unwrap()).collect::<Vec<_>>();',
      'rows.push(json!(['+rustString(row.path)+','+rustString(f.name)+','+i+',{"keys":keys,"values":values,"frozen":a.is_frozen(),"distinct":!a.same_object(&b),"here":class.is_instance(&a),"other":other.is_instance(&a),"missing":a.own_descriptor(&[97,98,115,101,110,116]).is_none()}])); }');
    out.push(...lines);
  }
  return out;
}
