import ts from 'typescript';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {posix} from 'node:path';
import {binding,preloadChecker} from './electron-forwarding-shape.mjs';
import {units} from './language.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const K=ts.SyntaxKind;
const outside=Symbol('outside latest observation class');
const need=v=>{if(!v)throw outside;return v;};
const name=n=>need(n&&ts.isIdentifier(n)&&/^[a-zA-Z_]\w*$/.test(n.text))&&n.text;
const mods=n=>(n.modifiers??[]).map(m=>m.kind);
const jsOptions={target:ts.ScriptTarget.ES2024,module:ts.ModuleKind.ESNext,useDefineForClassFields:true,removeComments:true};
const tree=(p,s)=>ts.createSourceFile(p,s,ts.ScriptTarget.ES2024,true,p.endsWith('.js')?ts.ScriptKind.JS:ts.ScriptKind.TS);
const git=raw=>{const b=Buffer.from(raw);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
const hash=s=>createHash('sha256').update(s).digest('hex');
function ast(n) {
  if(ts.isParenthesizedExpression(n))return ast(n.expression);
  const children=[];ts.forEachChild(n,c=>{children.push(ast(c));});
  return [n.kind,ts.isIdentifier(n)||ts.isStringLiteralLike(n)||ts.isNumericLiteral(n)?n.text:null,...children];
}
function exact(n,code) {
  const sample=tree('pattern.js',code);
  return !sample.parseDiagnostics.length&&JSON.stringify(ast(n))===JSON.stringify(ast(sample.statements[0]));
}
const exactBody=(n,code)=>exact(n.body,'{'+code+'}');
function walk(n,predicate,result=[]) {
  if(predicate(n))result.push(n);
  ts.forEachChild(n,c=>{walk(c,predicate,result);});return result;
}
const only=xs=>need(xs.length===1)&&xs[0];
function properties(n,conditional=false){
  need(n&&ts.isObjectLiteralExpression(n)&&n.properties.length);
  const seen=new Set();
  return n.properties.map(p=>{
    need(ts.isPropertyAssignment(p));const key=ts.isStringLiteralLike(p.name)?p.name.text:name(p.name);
    need(key!=='__proto__'&&!seen.has(key));seen.add(key);
    if(conditional&&ts.isConditionalExpression(p.initializer))return {key,message:true};
    need(ts.isStringLiteralLike(p.initializer));return {key,text:p.initializer.text};
  });
}
function renderProps(node,err) {
  return '{'+node.properties.map(p=>p.name.getText()+':'+(ts.isConditionalExpression(p.initializer)?
    err+' instanceof Error ? '+err+'.message : String('+err+')':JSON.stringify(p.initializer.text))).join(',')+'}';
}
const typeRef=n=>n&&ts.isTypeReferenceNode(n)&&ts.isIdentifier(n.typeName)&&!n.typeArguments&&n.typeName.text;
function inspectorType(n,state){
  return n&&ts.isFunctionTypeNode(n)&&!n.parameters.length&&!n.typeParameters&&ts.isTypeReferenceNode(n.type)&&
    n.type.typeName.getText()==='Promise'&&n.type.typeArguments?.length===1&&typeRef(n.type.typeArguments[0])===state;
}
const voidFn=n=>n&&ts.isFunctionTypeNode(n)&&!n.parameters.length&&!n.typeParameters&&n.type.kind===K.VoidKeyword;
const promiseVoid=n=>n&&ts.isTypeReferenceNode(n)&&n.typeName.getText()==='Promise'&&n.typeArguments?.length===1&&n.typeArguments[0].kind===K.VoidKeyword;
function recognize(source) {
  need(!source.parseDiagnostics.length&&source.statements.every(s=>ts.isImportDeclaration(s)&&s.importClause?.isTypeOnly&&!s.attributes||
    ts.isTypeAliasDeclaration(s)||ts.isClassDeclaration(s)));
  const c=only(source.statements.filter(ts.isClassDeclaration)),className=name(c.name);
  need(mods(c).length===1&&mods(c)[0]===K.ExportKeyword&&!c.typeParameters&&c.heritageClauses?.length===1&&
    c.heritageClauses[0].token===K.ImplementsKeyword&&c.heritageClauses[0].types.length===1);
  const aliases=source.statements.filter(ts.isTypeAliasDeclaration);
  const tsFields=c.members.filter(ts.isPropertyDeclaration);
  const tsState=only(tsFields.filter(f=>f.initializer&&ts.isObjectLiteralExpression(f.initializer))),stateType=need(typeRef(tsState.type));
  const typeImports=new Set(source.statements.filter(ts.isImportDeclaration).flatMap(s=>{
    const n=s.importClause.namedBindings;need(!s.importClause.name&&n&&ts.isNamedImports(n));return n.elements.map(e=>e.name.text);
  }));
  need(typeImports.has(stateType)&&typeImports.has(c.heritageClauses[0].types[0].expression.getText())&&
    !['Error','String','Set','Promise'].some(n=>typeImports.has(n)||n===className));
  const ctor=only(c.members.filter(ts.isConstructorDeclaration)),arg=only([...ctor.parameters]),inspect=name(arg.name);
  need(arg.modifiers?.length===2&&mods(arg).includes(K.PrivateKeyword)&&mods(arg).includes(K.ReadonlyKeyword)&&!arg.initializer&&!arg.questionToken&&!arg.dotDotDotToken);
  const alias=aliases.find(a=>a.name.text===typeRef(arg.type));
  need(aliases.length===(alias?1:0)&&inspectorType(alias?.type??arg.type,stateType)&&
    (!alias||(!alias.typeParameters&&mods(alias).length===1&&mods(alias)[0]===K.ExportKeyword)));
  const js=ts.transpileModule(source.text,{compilerOptions:jsOptions,fileName:source.fileName}).outputText;
  const file=tree('emitted.js',js),out=only([...file.statements]);
  need(!file.parseDiagnostics.length&&ts.isClassDeclaration(out)&&out.name.text===className&&!out.heritageClauses);
  const fields=out.members.filter(ts.isPropertyDeclaration);
  const findField=pred=>only(fields.filter(f=>pred(f.initializer)));
  const state=findField(n=>n&&ts.isObjectLiteralExpression(n)),initial=properties(state.initializer),value=name(state.name);
  const generation=name(findField(n=>n&&ts.isNumericLiteral(n)&&n.text==='0').name);
  const closed=name(findField(n=>n?.kind===K.FalseKeyword).name);
  const listeners=name(findField(n=>n&&ts.isNewExpression(n)&&ts.isIdentifier(n.expression)&&n.expression.text==='Set'&&n.arguments?.length===0).name);
  need(fields.length===5&&name(findField(n=>!n).name)===inspect&&new Set(fields.map(f=>name(f.name))).size===5&&
    tsFields.every(f=>mods(f).includes(K.PrivateKeyword)&&mods(f).every(k=>[K.PrivateKeyword,K.ReadonlyKeyword].includes(k))));
  const originalSet=need(tsFields.find(f=>f.name.getText()===listeners)).initializer;
  need(ts.isNewExpression(originalSet)&&originalSet.typeArguments?.length===1&&voidFn(originalSet.typeArguments[0]));
  const methods=out.members.filter(ts.isMethodDeclaration);
  const constructor=only(out.members.filter(ts.isConstructorDeclaration));
  need(out.members.length===fields.length+methods.length+1&&exactBody(constructor,'this.'+inspect+'='+inspect));
  const refresh=only(methods.filter(m=>walk(m.body,n=>ts.isPrefixUnaryExpression(n)&&n.operator===K.PlusPlusToken).length));
  need(mods(refresh).length===1&&mods(refresh)[0]===K.AsyncKeyword&&!refresh.parameters.length);
  const method=name(refresh.name),statements=refresh.body.statements;
  const fresh=name(need(statements[0]?.declarationList?.declarations[0]).name);
  const forOf=only(statements.filter(ts.isForOfStatement)),item=name(need(forOf.initializer.declarations?.[0]).name);
  const next=name(need(statements.at(-2)?.expression?.right));
  const conditional=only(walk(refresh.body,ts.isConditionalExpression));
  const err=name(conditional.condition.left),fail=conditional.parent.parent;
  need(![err,fresh,next,item,inspect,className].some(n=>['Error','String','Set','Promise'].includes(n)));
  const failure=properties(fail,true);need(failure.filter(p=>p.message).length===1);
  const expr=renderProps(fail,err);
  const tryAwait=statements.some(ts.isTryStatement);
  const assign=tryAwait?'let '+next+'; try{'+next+'=await this.'+inspect+'()}catch('+err+'){'+next+'='+expr+'}':
    'const '+next+'=await this.'+inspect+'().catch(('+err+')=>('+expr+'))';
  need(exactBody(refresh,'const '+fresh+'=++this.'+generation+';'+assign+(tryAwait?'':' ;')+' if('+fresh+'!==this.'+generation+'||this.'+closed+')return;this.'+
    value+'='+next+';for(const '+item+' of this.'+listeners+')'+item+'();'));
  const roles={refresh:method},ranges={};
  for(const m of methods){
    const n=name(m.name);need(!m.asteriskToken&&!m.questionToken&&c.members.some(t=>ts.isMethodDeclaration(t)&&t.name.getText()===n&&mods(t).every(k=>k===K.AsyncKeyword||k===K.PublicKeyword)));
    const tsMember=c.members.find(t=>ts.isMethodDeclaration(t)&&t.name.getText()===n);
    ranges[n]={start:tsMember.getStart(source),end:tsMember.end};
    need(!tsMember.typeParameters&&!tsMember.asteriskToken&&!tsMember.questionToken&&tsMember.parameters.every(p=>!p.modifiers&&!p.initializer&&!p.dotDotDotToken&&!p.questionToken));
    if(n===method){need(promiseVoid(tsMember.type));continue;}
    const async=mods(m).includes(K.AsyncKeyword);let role;
    if(!async&&!m.parameters.length&&exactBody(m,'return this.'+value))role='snapshot';
    else if(!async&&m.parameters.length===1){
      const listener=name(m.parameters[0].name);
      need(!m.parameters[0].initializer&&!m.parameters[0].dotDotDotToken&&exactBody(m,'this.'+listeners+'.add('+listener+');return ()=>{this.'+listeners+'.delete('+listener+')}'));
      role='subscribe';
    }else if(!async&&!m.parameters.length&&exactBody(m,'this.'+closed+'=true;this.'+listeners+'.clear()'))role='stop';
    else if(!async&&!m.parameters.length&&exactBody(m,'void this.'+method+'()'))role='prepare';
    else if(async&&!m.parameters.length&&exactBody(m,''))role='cancel';
    else throw outside;
    need(role==='snapshot'?typeRef(tsMember.type)===stateType:role==='subscribe'?voidFn(tsMember.parameters[0].type)&&voidFn(tsMember.type):
      role==='cancel'?promiseVoid(tsMember.type):tsMember.type?.kind===K.VoidKeyword);
    need(!roles[role]);roles[role]=n;
  }
  need(roles.snapshot&&roles.subscribe&&roles.stop&&new Set(Object.values(roles)).size===Object.keys(roles).length);
  return {className,stateType,alias:alias?.name.text??null,initial,failure,roles,ranges,recovery:tryAwait?'TryAwait':'PromiseCatch'};
}
const vector=s=>'vec!['+units(s).join(',')+']';
function rustObject(props) {
  return 'object(['+props.map(p=>'('+vector(p.key)+',Value::Text('+(p.message?'message':vector(p.text))+'))').join(',')+'])';
}
function render(m){
  const r=m.roles,cls='T_'+m.className;
  const lines=['#![allow(non_snake_case, non_camel_case_types)]','use super::{object, Inspection, Latest, Listener, Promise, Queue, Recovery};',
    'use crate::data_values::Value;','use std::rc::Rc;'];
  if(m.alias)lines.push('pub type T_'+m.alias+' = Inspection;');
  lines.push('#[derive(Clone)]','pub struct '+cls+'(Latest);','impl '+cls+' {',
    '    pub fn new(queue: Queue, inspect: Inspection) -> Self {','        Self(Latest::new(queue,inspect,'+rustObject(m.initial)+',|message| '+rustObject(m.failure)+'))','    }',
    '    pub fn m_'+r.snapshot+'(&self) -> Value { self.0.snapshot() }',
    '    pub fn m_'+r.subscribe+'(&self, listener: Listener) -> Rc<dyn Fn()> { self.0.subscribe(listener) }',
    '    pub fn m_'+r.refresh+'(&self) -> Promise<()> { self.0.refresh(Recovery::'+m.recovery+') }',
    '    pub fn m_'+r.stop+'(&self) { self.0.stop() }');
  if(r.prepare)lines.push('    pub fn m_'+r.prepare+'(&self) { self.m_'+r.refresh+'(); }');
  if(r.cancel)lines.push('    pub fn m_'+r.cancel+'(&self) -> Promise<()> { self.0.resolved() }');
  lines.push('}');return lines.join('\n')+'\n';
}
export function nativeLatestObservers(sources,{eligible=sources,candidates=eligible,hostDeclarations,tracked}={}) {
  const h=new Map((hostDeclarations??[]).map(row=>[row.path,row])),modules=new Map(),inputs=new Set();
  const proof=(p,s)=>{
    const row=need(h.get(p)),sourceBlob=git(s);
    if(row.sourceBlob!==sourceBlob||tracked&&tracked.get(p)?.blob!==sourceBlob)throw Error('Changed observation input '+p);
    return {sourceBlob,project:row.project,declarationHash:hash(row.declaration)};
  };
  for(const p of candidates.keys()){
    if(!eligible.has(p)||!sources.has(p)||!h.has(p))continue;const raw=sources.get(p);
    if(!['.clear()',' instanceof Error','await','new Set'].every(x=>raw.includes(x)))continue;
    try{
      const m=recognize(tree(p,raw.toString())),row=proof(p,raw);
      const declared=ts.transpileDeclaration(raw.toString(),{fileName:p,compilerOptions:jsOptions});
      const actual=tree(p+'.d.ts',h.get(p).declaration),expected=tree(p+'.d.ts',declared.outputText);
      const printer=ts.createPrinter({removeComments:true});
      need(!declared.diagnostics?.length&&!actual.parseDiagnostics.length&&printer.printFile(expected)===printer.printFile(actual));
      modules.set(p,{module:wireModuleId(p),whole:false,...m,hostDeclaration:row,consumers:[],rust:render(m)});inputs.add(p);
    }catch(e){if(e!==outside)throw e;}
  }
  for(const p of eligible.keys()){
    const raw=sources.get(p);if(!raw||!h.has(p)||![...modules.values()].some(m=>raw.includes(m.className)))continue;
    const src=tree(p,raw.toString());if(src.parseDiagnostics.length)continue;
    const checker=preloadChecker(new Map([[p,src]]));
    let emitted;
    function emittedNew(spec,local) {
      if(!emitted) {
        const js=ts.transpileModule(raw.toString(),{fileName:p,compilerOptions:jsOptions}).outputText;
        const file=tree(p+'.js',js),lookup=preloadChecker(new Map([[file.fileName,file]]));
        emitted=new Map();
        for(const importNode of file.statements.filter(ts.isImportDeclaration)){
          const names=importNode.importClause?.namedBindings;
          if(!names||!ts.isNamedImports(names))continue;
          for(const sym of names.elements){
            const sites=walk(file,n=>ts.isNewExpression(n)&&ts.isIdentifier(n.expression)&&binding(n.expression,lookup)===sym&&
              n.arguments?.length===1&&ts.isArrowFunction(n.arguments[0]));
            emitted.set(importNode.moduleSpecifier.text+'\0'+sym.name.text,sites.length);
          }
        }
      }
      return emitted.get(spec+'\0'+local)??0;
    }
    for(const st of src.statements.filter(ts.isImportDeclaration)){
      const spec=st.moduleSpecifier.text,n=st.importClause?.namedBindings;
      if(!/^\.\.?\/[\w./-]+\.ts$/.test(spec)||st.attributes||st.importClause?.isTypeOnly||!n||!ts.isNamedImports(n))continue;
      const target=posix.join(posix.dirname(p),spec),m=modules.get(target);if(!m||h.get(p).project!==h.get(target).project)continue;
      for(const s of n.elements.filter(s=>!s.isTypeOnly&&(s.propertyName??s.name).text===m.className)){
        const sites=walk(src,n=>ts.isNewExpression(n)&&ts.isIdentifier(n.expression)&&binding(n.expression,checker)===s&&
          n.arguments?.length===1&&ts.isArrowFunction(n.arguments[0]));
        if(!sites.length||emittedNew(spec,s.name.text)!==sites.length)continue;
        for(const at of sites){
          m.consumers.push({path:p,specifier:spec,local:s.name.text,start:at.getStart(src),end:at.end,hostDeclaration:proof(p,raw)});inputs.add(p);
        }
      }
    }
  }
  for(const m of modules.values())m.consumers.sort((a,b)=>a.path.localeCompare(b.path)||a.start-b.start);
  return {modules,inputs:[...inputs].sort(),support:readFileSync(new URL('./native-latest-observers-support.rs.in',import.meta.url),'utf8'),
    coverage:{classes:modules.size,methods:[...modules.values()].reduce((n,m)=>n+Object.keys(m.roles).length,0),
      constructionSites:[...modules.values()].reduce((n,m)=>n+m.consumers.length,0),complete:0}};
}
