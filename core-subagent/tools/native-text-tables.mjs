import ts from 'typescript';
import {wireModuleId} from './wire-catalog.mjs';
import {blob} from './native-host-types.mjs';
import {units} from './language.mjs';
import {importedResult,need,plainModifiers,plainRef,publicNode,recordKeys,safeName,unrepresented} from './native-text-table-types.mjs';

const K=ts.SyntaxKind;
const root='runtime/src/native_text_tables/';
const literal=text=>'&['+units(text).join(', ')+']';
const keyName=n=>{
  need(n&&(ts.isStringLiteral(n)||ts.isIdentifier(n))&&n.text!=='__proto__'&&!Object.hasOwn(Object.prototype,n.text));
  return n.text;
};
const sameKeys=(actual,expected)=>actual.length===expected.length&&expected.every(k=>actual.includes(k));
const sameShape=(left,right)=>sameKeys([...left.keys()],[...right.keys()])&&[...left].every(([key,v])=>v.arity===right.get(key).arity);
const span=n=>[n.getStart(),n.end];

function member(n){
  if(ts.isStringLiteralLike(n))return {text:n.text};
  need(ts.isArrowFunction(n)&&!n.modifiers&&!n.typeParameters&&n.type?.kind===K.StringKeyword);
  const params=n.parameters.map(p=>{
    need(safeName(p.name)&&p.type?.kind===K.StringKeyword&&!p.modifiers&&!p.initializer&&!p.questionToken&&!p.dotDotDotToken);
    return p.name.text;
  });
  need(new Set(params).size===params.length);
  let body=n.body;
  if(ts.isBlock(body)){need(body.statements.length===1&&ts.isReturnStatement(body.statements[0]));body=body.statements[0].expression;}
  need(body);
  const chunks=[];
  if(ts.isStringLiteralLike(body))chunks.push(body.text);
  else {
    need(ts.isTemplateExpression(body));chunks.push(body.head.text);
    for(const part of body.templateSpans){
      need(safeName(part.expression));const p=params.indexOf(part.expression.text);need(p>=0);
      chunks.push(p,part.literal.text);
    }
  }
  return {arity:params.length,range:span(n),chunks};
}

function lower(path,raw,context){
  // Most files are ineligible. A table and a real named function are both required.
  const source=raw.toString();if(!source.includes('const ')||!source.includes('function '))return;
  const file=ts.createSourceFile(path,source,ts.ScriptTarget.Latest,true);
  need(ts.isExternalModule(file)&&!file.parseDiagnostics.length);
  const tables=new Map(),aliases=new Map(),imported=new Map(),functionNodes=[];
  const bindings=new Set(),usedImports=new Set(),dependencies=context.dependencies;
  const bind=n=>{need(safeName(n)&&!['Record','undefined'].includes(n.text)&&!bindings.has(n.text));bindings.add(n.text);return n.text;};
  for(const s of file.statements){
    if(ts.isEmptyStatement(s))continue;
    if(ts.isImportDeclaration(s)){
      const c=s.importClause;need(c?.isTypeOnly&&!c.name&&c.namedBindings&&ts.isNamedImports(c.namedBindings)&&!s.attributes&&ts.isStringLiteral(s.moduleSpecifier));
      for(const e of c.namedBindings.elements)imported.set(bind(e.name),[s.moduleSpecifier.text,(e.propertyName??e.name).text]);continue;
    }
    need(plainModifiers(s));
    if(ts.isVariableStatement(s)){
      need((s.declarationList.flags&ts.NodeFlags.BlockScoped)===ts.NodeFlags.Const);
      for(const d of s.declarationList.declarations){
        const name=bind(d.name);let v=need(d.initializer);
        let satisfies;
        if(ts.isSatisfiesExpression(v)){
          need(ts.isTypeQueryNode(v.type)&&safeName(v.type.exprName)&&!v.type.typeArguments);
          satisfies=need(tables.get(v.type.exprName.text));v=v.expression;
        }
        need(ts.isObjectLiteralExpression(v)&&v.properties.length&&!d.exclamationToken);
        const fields=new Map();
        for(const p of v.properties){need(ts.isPropertyAssignment(p));const k=keyName(p.name);need(!fields.has(k));fields.set(k,member(p.initializer));}
        if(d.type){need(sameKeys([...fields.keys()],recordKeys(d.type,aliases))&&[...fields.values()].every(f=>f.arity===undefined));}
        if(satisfies)need(sameShape(fields,satisfies.fields));
        tables.set(name,{name,public:publicNode(s),range:span(d),fields});
      }
    }else if(ts.isTypeAliasDeclaration(s)){
      const name=bind(s.name),t=s.type;need(!s.typeParameters&&ts.isTypeOperatorNode(t)&&t.operator===K.KeyOfKeyword&&ts.isTypeQueryNode(t.type)&&safeName(t.type.exprName)&&!t.type.typeArguments);
      const table=need(tables.get(t.type.exprName.text)),keys=[...table.fields.keys()];
      const cap=need(context.registries.nativeContracts?.find(r=>r.path===path&&r.gitBlob===blob(raw)&&r.types?.includes(name)));
      const code=need(context.rustSources.get(cap.target)).toString();
      need(code.includes('pub enum T_'+name+' {')&&code.includes('pub fn as_str(self) -> &\'static str {'));
      aliases.set(name,{name,public:publicNode(s),keys,rust:'crate::contracts::'+cap.module+'::T_'+name,range:span(s)});
    }else if(ts.isFunctionDeclaration(s)){
      bind(s.name);need(s.body&&!s.typeParameters&&!s.asteriskToken&&publicNode(s));functionNodes.push(s);
    }else throw unrepresented;
  }
  need(tables.size&&functionNodes.length);
  const functions=functionNodes.map(s=>{
    const args=new Map(),params=[];
    for(const p of s.parameters){
      need(safeName(p.name)&&!bindings.has(p.name.text)&&!args.has(p.name.text)&&p.name.text!=='undefined'&&!p.initializer&&!p.dotDotDotToken&&!p.modifiers);
      const alias=plainRef(p.type)&&aliases.get(p.type.typeName.text);
      need(p.type?.kind===K.StringKeyword||alias&&!p.questionToken);
      const arg={name:p.name.text,optional:!!p.questionToken,...(alias&&{keyType:alias.name})};
      args.set(arg.name,arg);params.push(arg);
    }
    let importedType,expected;
    if(plainRef(s.type)&&imported.has(s.type.typeName.text)){
      usedImports.add(s.type.typeName.text);
      importedType=importedResult(path,imported.get(s.type.typeName.text),context);
      // This native result requires text fields. Private tables with no exposed
      // callbacks cannot be mutated by a consumer before or during the reads.
      need([...tables.values()].every(t=>!t.public&&[...t.fields.values()].every(f=>f.arity===undefined)));
    }else expected=recordKeys(s.type,aliases);
    function record(n,narrowed){
      need(n&&ts.isObjectLiteralExpression(n));const fields=[];
      for(const p of n.properties){
        need(ts.isPropertyAssignment(p));const key=keyName(p.name),value=p.initializer;
        need(!fields.some(f=>f.key===key));
        const access=ts.isCallExpression(value)?value.expression:value;
        need((ts.isPropertyAccessExpression(access)||ts.isElementAccessExpression(access))&&!access.questionDotToken&&safeName(access.expression));
        const table=need(tables.get(access.expression.text)),field={key,table:table.name};
        if(ts.isElementAccessExpression(access)){
          need(!ts.isCallExpression(value)&&safeName(access.argumentExpression));
          const arg=need(args.get(access.argumentExpression.text)),alias=need(aliases.get(arg.keyType));
          need(alias.keys.every(k=>table.fields.has(k)&&table.fields.get(k).arity===undefined));
          field.index=arg.name;
        }else{
          field.property=keyName(access.name);const slot=need(table.fields.get(field.property));
          if(ts.isCallExpression(value)){
            need(!value.questionDotToken&&!value.typeArguments&&value.arguments.length===slot.arity);
            field.spelling=access.getText();need(field.spelling===field.table+'.'+field.property);
            field.arguments=value.arguments.map(a=>{need(safeName(a));const arg=need(args.get(a.text));need(!arg.keyType&&(!arg.optional||narrowed===arg.name));return arg.name;});
          }else need(slot.arity===undefined);
        }
        fields.push(field);
      }
      need(expected?sameKeys(fields.map(f=>f.key),expected):importedType.required.every(k=>fields.some(f=>f.key===k)));
      return fields;
    }
    need(s.body.statements.length===1&&ts.isReturnStatement(s.body.statements[0]));
    const ret=need(s.body.statements[0].expression);
    let test,yes,no;
    if(ts.isConditionalExpression(ret)){
      const c=ret.condition;need(ts.isBinaryExpression(c)&&c.operatorToken.kind===K.EqualsEqualsEqualsToken&&safeName(c.left)&&ts.isIdentifier(c.right)&&c.right.text==='undefined');
      test=c.left.text;need(args.get(test)?.optional);yes=record(ret.whenTrue);no=record(ret.whenFalse,test);
    }else yes=record(ret);
    return {name:s.name.text,range:span(s),params,...(test&&{test,no}),yes,...(importedType&&{importedType})};
  });
  need(usedImports.size===imported.size);
  return {path,gitBlob:blob(raw),module:wireModuleId(path),whole:true,source:'upstream/native-text-tables/'+path,
    target:root+wireModuleId(path)+'.rs',dependencies:[...dependencies].sort(),types:[...aliases.values()],functions,
    tables:[...tables.values()].map(t=>({...t,fields:[...t.fields].map(([key,f])=>({key,...f}))}))};
}

function emit(row){
  const code=['#![allow(non_snake_case, unused_variables)]','use super::support::*;','use crate::wire::WireText;'];
  for(const t of row.types)code.push((t.public?'pub ':'')+'use '+t.rust+' as T_'+t.name+';');
  code.push('pub struct Module {',...row.tables.map(t=>'    v_'+t.name+': Table,'),'}','impl Default for Module {','    fn default() -> Self {');
  for(const table of row.tables){
    const id='v_'+table.name;code.push('        let '+id+' = Table::default();');
    for(const f of table.fields){
      const prefix='        '+id+'.set('+literal(f.key)+', ';
      if(f.arity===undefined){code.push(prefix+'Value::Text(WireText(('+literal(f.text)+').to_vec())));');continue;}
      code.push(prefix+'Value::Formatter(Formatter::new(|_, args| {','            let mut text = Vec::new();');
      for(const c of f.chunks){
        if(typeof c==='number')code.push('            text.extend_from_slice(args.get('+c+').copied().unwrap_or('+literal('undefined')+'));');
        else if(c.length)code.push('            text.extend_from_slice('+literal(c)+');');
      }
      code.push('            Ok(Value::Text(WireText(text)))','        })));');
    }
  }
  code.push('        Self { '+row.tables.map(t=>'v_'+t.name).join(', ')+' }','    }','}','impl Module {');
  for(const t of row.tables.filter(t=>t.public))code.push('    pub fn C_'+t.name+'(&self) -> Table { self.v_'+t.name+'.clone() }');
  for(const f of row.functions){
    const typed=f.importedType;
    code.push('    pub fn f_'+f.name+'(&self'+f.params.map(p=>', a_'+p.name+': '+(p.keyType?'T_'+p.keyType:p.optional?'Option<&[u16]>':'&[u16]')).join('')+') -> Result<'+(typed?.type??'Table')+'> {');
    for(const param of f.params.filter(p=>p.keyType))code.push('        let k_'+param.name+' = a_'+param.name+'.as_str().encode_utf16().collect::<Vec<_>>();');
    const record=(fields,indent)=>{
      code.push(indent+'let out = '+(typed?'crate::public_types::Dictionary::new()':'Table::default()')+';');
      for(const field of fields){
        const lookup=field.index?'&k_'+field.index:literal(field.property),receiver='self.v_'+field.table;
        const expr=field.arguments?receiver+'.call('+lookup+', &['+field.arguments.map(k=>'a_'+k).join(', ')+'], '+literal(field.spelling)+')?':receiver+'.get('+lookup+')?';
        code.push(indent+'out.set('+(typed?'WireText(('+literal(field.key)+').to_vec())':literal(field.key))+', '+expr+(typed?'.into_text()?':'')+');');
      }
      code.push(indent+(typed?'Ok('+typed.type+'::'+typed.variant+'('+typed.payload+'::try_from_dictionary(&out.readonly()).ok_or(Error::OutsideTextDomain)?))':'Ok(out)'));
    };
    if(f.test){
      code.push('        if let Some(a_'+f.test+') = a_'+f.test+' {');record(f.no,'            ');
      code.push('        } else {');record(f.yes,'            ');code.push('        }');
    }else record(f.yes,'        ');
    code.push('    }');
  }
  code.push('}','');return code.join('\n');
}

export function nativeTextTables(sources,{eligible=sources,packages=new Map(),registries={},rustSources=new Map()}={}){
  const modules=new Map(),files=new Map();
  for(const path of [...eligible.keys()].sort()){
    if(!path.endsWith('.ts')||path.endsWith('.d.ts')||!sources.has(path))continue;
    try{
      const row=lower(path,sources.get(path),{sources,packages,registries,rustSources,dependencies:new Set()});
      if(row){modules.set(path,row);files.set(row.target,emit(row));}
    }catch(e){if(e!==unrepresented)throw e;}
  }
  const owners=[...modules.values()].map(r=>r.module);
  files.set(root+'mod.rs',[
    'pub mod support;',...owners.map(id=>'pub mod '+id+';'),
    '/// One cache per source-module realm. Separate realms receive separate table objects.',
    '#[derive(Default)]','pub struct Modules {',...owners.map(id=>'    '+id+': std::cell::OnceCell<'+id+'::Module>,'),'}',
    'impl Modules {',...owners.map(id=>'    pub fn '+id+'(&self) -> &'+id+'::Module { self.'+id+'.get_or_init(Default::default) }'),'}','',
  ].join('\n'));
  return {modules,files};
}
