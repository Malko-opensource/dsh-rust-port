import {createHash} from 'node:crypto';
import {posix} from 'node:path';
import ts from 'typescript';
import {pluginConfig} from './plugin-config.mjs';
import {settingPattern} from './setting-patterns.mjs';

const unavailable=Symbol('open settings declaration');
const check=value=>{if(!value) throw unavailable;};
const K=ts.SyntaxKind;
const primitive=value=>({kind:'data', value});
const schema=code=>({kind:'schema', code});
const exported=stmt=>stmt.modifiers?.some(m=>m.kind===K.ExportKeyword);
const isType=stmt=>ts.isInterfaceDeclaration(stmt)||ts.isTypeAliasDeclaration(stmt);
const data=value=>{check(value.kind==='data'); return value.value;};
const js=value=>value.kind==='schema'||value.kind==='regexp' ? value.code : JSON.stringify(data(value));
const sensitiveKeys=new Set([...Object.getOwnPropertyNames(Object.prototype),'prototype']);
const methods=new Set(['string','boolean','number','natural','array','dict','object','union','const','any','never']);
const modifiers=new Set(['volatile','role','min','max','step','default','required','loose','pattern']);
const hash=bytes=>createHash('sha1').update('blob '+bytes.length+'\0').update(bytes).digest('hex');
function nameOf(n,resolve) {
  const key=ts.isComputedPropertyName(n)?data(resolve(n.expression)):
    ts.isStringLiteral(n)||ts.isIdentifier(n)?n.text:undefined;
  check(typeof key==='string'&&key.isWellFormed()&&!sensitiveKeys.has(key));
  return key;
}
function objectCode(fields) {
  return '{'+[...fields].map(([key,v])=>JSON.stringify(key)+':'+js(v)).join(',')+'}';
}
// Resolve this small expression language against earlier immutable module bindings only.
// Array spreads copy a known primitive array in declaration order. Field table reads
// inspect a proven own data property, without consulting getters or prototypes.
function expressions(binding,get) {
  function read(n) {
    if(ts.isAsExpression(n)||ts.isSatisfiesExpression(n)||ts.isParenthesizedExpression(n)) return read(n.expression);
    if(ts.isStringLiteralLike(n)){check(n.text.isWellFormed()); return primitive(n.text);}
    if(ts.isNumericLiteral(n)){const v=Number(n.text);check(Number.isFinite(v));return primitive(v);}
    if(n.kind===K.TrueKeyword||n.kind===K.FalseKeyword||n.kind===K.NullKeyword)
      return primitive(n.kind===K.NullKeyword?null:n.kind===K.TrueKeyword);
    if(ts.isIdentifier(n)){const v=get(n.text);check(v);return v;}
    if(n.kind===K.RegularExpressionLiteral) {check(settingPattern(n.text));return {kind:'regexp',code:n.text};}
    if(ts.isArrayLiteralExpression(n)) {
      const list=[];
      for(const e of n.elements) {
        if(ts.isSpreadElement(e)){const v=data(read(e.expression));check(Array.isArray(v));list.push(...v.map(primitive));}
        else list.push(read(e));
      }
      if(list.every(v=>v.kind==='data'))return primitive(list.map(data));
      return {kind:'schemaList',code:'['+list.map(js).join(',')+']'};
    }
    if(ts.isObjectLiteralExpression(n)) {
      const fields=new Map();
      for(const p of n.properties){
        check(ts.isPropertyAssignment(p)); const key=nameOf(p.name,read);check(!fields.has(key));
        const v=read(p.initializer);check(v.kind==='schema');fields.set(key,v);
      }
      return {kind:'fields',fields};
    }
    if(ts.isCallExpression(n)) {
      const op=n.expression;check(!n.questionDotToken&&ts.isPropertyAccessExpression(op)&&!op.questionDotToken);
      const method=op.name.text,root=ts.isIdentifier(op.expression)&&op.expression.text===binding;
      check((root?methods:modifiers).has(method));
      let code='z';
      if(!root){const prior=read(op.expression);check(prior.kind==='schema');code=prior.code;}
      const args=n.arguments.map(read).map(v=>v.kind==='fields'?objectCode(v.fields):v.kind==='schemaList'?v.code:js(v));
      return schema(code+'.'+method+'('+args.join(',')+')');
    }
    if(ts.isPropertyAccessExpression(n)||ts.isElementAccessExpression(n)) {
      check(!n.questionDotToken); const target=read(n.expression);check(target.kind==='fields');
      const key=ts.isPropertyAccessExpression(n)?n.name.text:data(read(n.argumentExpression));
      check(typeof key==='string'&&target.fields.has(key));return target.fields.get(key);
    }
    throw unavailable;
  }
  return read;
}
const schemaPkg='@deepseek-ai/schemastery';
function parse(path,bytes){const file=ts.createSourceFile(path,bytes.toString('utf8'),ts.ScriptTarget.Latest,true);check(!file.parseDiagnostics.length);return file;}
function bindingOf(file){
  const imports=file.statements.filter(s=>ts.isImportDeclaration(s)&&s.moduleSpecifier.text===schemaPkg&&!s.importClause?.isTypeOnly);
  check(imports.length===1&&!imports[0].importClause?.namedBindings&&imports[0].importClause?.name);return imports[0].importClause.name.text;
}
function typeImport(s){return s.importClause?.isTypeOnly||s.importClause?.namedBindings&&ts.isNamedImports(s.importClause.namedBindings)&&
  !s.importClause.name&&s.importClause.namedBindings.elements.length>0&&s.importClause.namedBindings.elements.every(e=>e.isTypeOnly);}
function helper(path,bytes){
  const file=parse(path,bytes),binding=bindingOf(file),locals=new Map(),exports=new Map();
  const read=expressions(binding,name=>locals.get(name));
  for(const s of file.statements){
    if(isType(s)||ts.isImportDeclaration(s)&&(s.moduleSpecifier.text===schemaPkg||typeImport(s)))continue;
    check(ts.isVariableStatement(s)&&s.declarationList.flags&ts.NodeFlags.Const);
    for(const d of s.declarationList.declarations){
      check(ts.isIdentifier(d.name)&&d.initializer&&d.name.text!==binding&&!locals.has(d.name.text));
      const value=read(d.initializer);
      if(value.kind==='schema'||value.kind==='fields') {
        const code=value.kind==='fields'?'z.object('+objectCode(value.fields)+')':value.code;
        check(pluginConfig(path,"import z from '@deepseek-ai/schemastery'; export const Config="+code,undefined,true,true)?.length===1);
      }
      locals.set(d.name.text,value);
      if(exported(s))exports.set(d.name.text,value);
    }
  }
  return {exports,path,binding,gitBlob:hash(bytes),source:'upstream/linked-settings/'+path};
}
function host(path,bytes,sources){
  const file=parse(path,bytes),binding=bindingOf(file),imports=new Map(),modules=new Map(),used=new Set();let config;
  const read=expressions(binding,name=>{const i=imports.get(name); if(i)used.add(name); return i?.value;});
  const base=posix.dirname(path);
  for(const s of file.statements){
    if(isType(s)||ts.isFunctionDeclaration(s))continue;
    if(ts.isExportDeclaration(s)){
      check(s.isTypeOnly||s.exportClause&&ts.isNamedExports(s.exportClause)&&s.moduleSpecifier&&ts.isStringLiteral(s.moduleSpecifier)&&
        modules.has(posix.join(base,s.moduleSpecifier.text)));continue;
    }
    if(ts.isImportDeclaration(s)){
      if(typeImport(s)||s.moduleSpecifier.text===schemaPkg)continue;
      check(!s.importClause?.name&&s.moduleSpecifier.text.startsWith('./'));
      const target=posix.join(base,s.moduleSpecifier.text),named=s.importClause?.namedBindings;
      check(posix.dirname(target)===base&&ts.isNamedImports(named??{})&&sources.has(target));
      if(!modules.has(target))modules.set(target,helper(target,Buffer.from(sources.get(target))));
      const mod=modules.get(target);
      for(const e of named.elements){if(e.isTypeOnly)continue;const original=(e.propertyName??e.name).text,local=e.name.text;
        check(local!==binding&&!imports.has(local)&&mod.exports.has(original));imports.set(local,{target,original,value:mod.exports.get(original)});}
      continue;
    }
    check(!config&&ts.isVariableStatement(s)&&exported(s)&&s.declarationList.flags&ts.NodeFlags.Const&&s.declarationList.declarations.length===1);
    const d=s.declarationList.declarations[0];check(d.name.text==='Config'&&d.initializer);config=read(d.initializer);
  }
  function hostBindingUse(n) {
    if(ts.isTypeNode(n))return false;
    if(ts.isIdentifier(n)&&(used.has(n.text)||n.text===binding||n.text==='Config'))return true;
    return ts.forEachChild(n,hostBindingUse);
  }
  for(const s of file.statements.filter(ts.isFunctionDeclaration))check(!s.body||!hostBindingUse(s.body));
  check(config?.kind==='schema'&&[...used].some(local=>imports.get(local).value.kind==='fields'));
  const [entry]=pluginConfig(path,"import z from '@deepseek-ai/schemastery'; export const Config="+config.code,undefined,true,true)??[];
  check(entry?.schema.type==='object'&&Object.values(entry.schema.fields).some(f=>f.volatile));
  const fieldInputs=[];
  for(const [target,{binding:localBinding,source,gitBlob}] of modules){
    const names=[...used].filter(local=>imports.get(local).target===target).map(local=>[local,imports.get(local).original]);
    if(names.length)fieldInputs.push({path:target,gitBlob,source,binding:localBinding,names});
  }
  return [{...entry,binding,fieldInputs}];
}
// Only ordinary profile/UI setting packages. Registration and Host effects have separate owners.
export function linkedSettingConfigs(paths,sources){
  const rows=new Map();
  for(const path of paths){
    if(!/^packages\/client\/(?:locale|ui-settings|ui-conversation|ui-chat|ui-settings-account)\/src\/index\.ts$/.test(path)||!sources.has(path))continue;
    try{rows.set(path,host(path,sources.get(path),sources));}catch(error){if(error!==unavailable)throw error;}
  }
  return rows;
}
