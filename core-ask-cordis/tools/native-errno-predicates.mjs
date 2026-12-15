import ts from 'typescript';
import {createHash} from 'node:crypto';
import {readFileSync} from 'node:fs';
import {binding,preloadChecker,untyped} from './electron-forwarding-shape.mjs';
import {wireModuleId} from './wire-catalog.mjs';

const K=ts.SyntaxKind;
const outside=Symbol('unsupported errno predicate');
const need=x=>{if(!x)throw outside;return x;};
const ident=n=>n&&ts.isIdentifier(n);
const hasMod=(n,k)=>n.modifiers?.some(m=>m.kind===k);
const blob=s=>{const b=Buffer.from(s);return createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex');};
const asCode=s=>/^E[A-Z][A-Z0-9_]+$/.test(s);
const nativeCodes=new Set(['ENOENT']);
const sourceFile=(p,s)=>ts.createSourceFile(p,s,ts.ScriptTarget.ES2024,true);
function parentFunction(n) {
  for(let p=n.parent;p;p=p.parent)if(ts.isFunctionLike(p))return p;
}
function ownerName(fn) {
  if(fn?.name&&ident(fn.name))return fn.name.text;
  if(fn&&ts.isVariableDeclaration(fn.parent)&&ident(fn.parent.name))return fn.parent.name.text;
  return null;
}
function read(n,checker) {
  const comparisons=new Set();let parameter;
  function operand(raw) {
    const v=untyped(raw);need(ident(v));const p=binding(v,checker);
    need(p&&ident(p.name)&&/^[A-Za-z_$][A-Za-z0-9_$]*$/.test(p.name.text)&&(ts.isVariableDeclaration(p)&&ts.isCatchClause(p.parent)||
      ts.isParameter(p)&&p.type?.kind===K.UnknownKeyword));
    need(!parameter||parameter===p);parameter=p;
  }
  function parse(raw){
    const n=untyped(raw);
    if(ts.isPrefixUnaryExpression(n)&&n.operator===K.ExclamationToken)return '!('+parse(n.operand)+')';
    need(ts.isBinaryExpression(n));const op=n.operatorToken.kind,l=untyped(n.left),r=untyped(n.right);
    if(op===K.AmpersandAmpersandToken||op===K.BarBarToken)return '('+parse(l)+(op===K.AmpersandAmpersandToken?' && ':' || ')+parse(r)+')';
    if(op===K.InstanceOfKeyword){
      operand(l);need(ident(r)&&r.text==='Error'&&!binding(r,checker));return 'value.instance_of_error()?';
    }
    if(op===K.InKeyword){need(ts.isStringLiteralLike(l)&&l.text==='code');operand(r);return 'value.has_code()?';}
    need(op===K.EqualsEqualsEqualsToken||op===K.ExclamationEqualsEqualsToken);const neg=op===K.ExclamationEqualsEqualsToken;
    function equality(a,b){
      if(b.kind===K.NullKeyword){operand(a);return 'value.kind() == Kind::Null';}
      if(ts.isTypeOfExpression(a)&&ts.isStringLiteralLike(b)&&b.text==='object'){
        operand(a.expression);return 'matches!(value.kind(), Kind::Null | Kind::Object)';
      }
      need(ts.isPropertyAccessExpression(a)&&ident(a.name)&&a.name.text==='code'&&ts.isStringLiteralLike(b)&&asCode(b.text));
      operand(a.expression);comparisons.add(b.text);
      const get='value.code_equals("'+b.text+'")?';
      return a.questionDotToken?'(!matches!(value.kind(), Kind::Null | Kind::Undefined) && '+get+')':get;
    }
    let e;
    if(ts.isStringLiteralLike(l)||l.kind===K.NullKeyword)e=equality(r,l);
    else e=equality(l,r);
    return neg?'!('+e+')':'('+e+')';
  }
  const code=parse(n);
  need(parameter&&comparisons.size);
  return {code,parameter,codes:[...comparisons]};
}
function choose(source){
  const found=[],checker=preloadChecker(new Map([[source.fileName,source]]));
  function visit(n){
    if(ts.isTypeNode(n)||ts.isModuleDeclaration(n)||hasMod(n,K.DeclareKeyword)||ts.isClassStaticBlockDeclaration(n))return;
    const raw=ts.isIfStatement(n)||ts.isReturnStatement(n)?n.expression:ts.isArrowFunction(n)&&!ts.isBlock(n.body)?n.body:undefined;
    if(raw)try{
      const {code,parameter,codes}=read(raw,checker),fn=parentFunction(raw),name=ownerName(fn);
      const complete=!!(fn&&fn.parameters.length===1&&fn.parameters[0]===parameter&&!parameter.questionToken&&!parameter.initializer&&!parameter.dotDotDotToken&&
        !fn.typeParameters&&!fn.asteriskToken&&!hasMod(fn,K.AsyncKeyword)&&fn.type?.kind===K.BooleanKeyword&&
        (fn.body===raw||fn.body&&ts.isBlock(fn.body)&&fn.body.statements.length===1&&fn.body.statements[0]===n&&ts.isReturnStatement(n)));
      const start=raw.getStart(source);
      found.push({code,kind:complete?'function':ts.isIfStatement(n)?'if':'return',owner:name,parameter:parameter.name.text,
        binding:ts.isParameter(parameter)?'parameter':'catch',start,end:raw.end,codes,
        symbol:'at_'+start,system:codes.every(k=>nativeCodes.has(k))});
    }catch(e){if(e!==outside)throw e;}
    ts.forEachChild(n,visit);
  }
  visit(source);return found;
}
function body(sites){
  const rust=['#![allow(dead_code,unused_imports,unused_parens)]','use super::{ErrnoValue,Kind};'];
  for(const s of sites){
    rust.push('pub fn '+s.symbol+'<V:ErrnoValue>(value: &mut V) -> Result<bool,V::Thrown> {','    Ok('+s.code+')','}');
    if(s.system)rust.push('pub fn io_'+s.symbol+'(error: &std::io::Error) -> bool {',
      '    '+s.symbol+'(&mut super::FileError::new(error)).unwrap_or_else(|never| match never {})','}');
  }
  return rust.join('\n')+'\n';
}
export function nativeErrnoPredicates(sources,{eligible=sources,candidates=eligible,hostDeclarations,tracked}={}){
  const host=new Map((hostDeclarations??[]).map(r=>[r.path,r])),modules=new Map();
  for(const p of [...candidates.keys()].sort()){
    const raw=sources.get(p);
    if(!eligible.has(p)||!host.has(p)||!raw||!raw.includes('code'))continue;
    const text=raw.toString();if(!/['"`]E[A-Z][A-Z0-9_]+['"`]/.test(text))continue;
    const src=sourceFile(p,text);if(src.parseDiagnostics.length)continue;
    const sites=choose(src);if(!sites.length)continue;
    const h=host.get(p),sourceBlob=blob(raw);
    if(h.sourceBlob!==sourceBlob||tracked&&tracked.get(p)?.blob!==sourceBlob)throw Error('Changed errno predicate input '+p);
    modules.set(p,{module:wireModuleId(p),whole:false,hostDeclaration:{sourceBlob,project:h.project,declarationHash:createHash('sha256').update(h.declaration).digest('hex')},
      sites:sites.map(({code,...s})=>s),rust:body(sites)});
  }
  const sites=[...modules.values()].flatMap(r=>r.sites);
  return {modules,inputs:[...modules.keys()].sort(),support:readFileSync(new URL('./native-errno-support.rs.in',import.meta.url),'utf8'),
    coverage:{files:modules.size,sites:sites.length,functions:sites.filter(s=>s.kind==='function').length,
      systemSites:sites.filter(s=>s.system).length,complete:0}};
}
export function errnoRegistry(support,rows){
  if(rows.some(r=>wireModuleId(r.path)!==r.module))throw Error('Invalid errno predicate registry target');
  return support+'\n'+rows.map(r=>'pub mod '+r.module+';').join('\n')+'\n';
}

// Existing source converters can bind their checked condition to this exact
// predicate without transcribing a separately maintained native test.
export function errnoSystemBinding(tree,expression) {
  const raw=expression.getStart(tree),site=choose(tree).find(s=>s.start===raw&&s.end===expression.end&&s.system);
  if(!site)throw Error('Unsupported native filesystem error condition in '+tree.fileName);
  return 'crate::errno_predicates::'+wireModuleId(tree.fileName)+'::io_'+site.symbol;
}
